//! Explicit experimental evidence bridge. No interpreter discovery or fallback.

use super::facts::FactStatus;
use super::native_target::{NativeFailure, NativeScope, NativeTerminal};
use crate::analysis::{self, python_facts, Diagnostic, Evidence, Fact, LanguageMetadata, Scan};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

pub(crate) fn extract(root: &Path) -> Result<Evidence, String> {
    from_scan(analysis::scan_python(root)?)
}

fn terminal_error(error: NativeTerminal) -> String {
    format!(
        "Native Python extraction failed: primary={:?}; cleanup={:?}",
        error.primary, error.cleanup
    )
}

fn from_scan(scan: Scan) -> Result<Evidence, String> {
    let start = Instant::now();
    let mut expired = || start.elapsed() >= analysis::DEADLINE;
    let Scan {
        files,
        sources,
        mut diagnostics,
        complete,
        root_package,
    } = scan;
    if files.len() != sources.len() {
        return Err("Native Python captured inventory length mismatch".into());
    }
    for (file, source) in files.iter().zip(&sources) {
        if expired() {
            return Err("Native Python extraction deadline during inventory validation".into());
        }
        if file.path != source.path || file.sha256 != analysis::hash(&source.bytes) {
            return Err("Native Python captured inventory path/hash mismatch".into());
        }
    }
    let native = super::facts::extract_native_v1_with(
        &sources,
        |_| expired(),
        super::facts::NativeLimits::practical(),
        #[cfg(test)]
        None,
    )
    .map_err(terminal_error)?;
    let report = native.candidate.report;
    if report.files.len() != files.len()
        || native.controls.len() != files.len()
        || native.candidate.outcomes.len() != files.len()
    {
        return Err("Native Python report/control/outcome length mismatch".into());
    }
    for ((file, captured), source) in report.files.iter().zip(&files).zip(&sources) {
        if expired() {
            return Err("Native Python extraction deadline during report validation".into());
        }
        if file.path != captured.path
            || file.sha256 != captured.sha256
            || file.module != source.module
        {
            return Err("Native Python report path/hash/module mismatch".into());
        }
    }
    if native.complete
        != report
            .files
            .iter()
            .all(|file| file.status == FactStatus::AcceptedFacts)
    {
        return Err("Native Python report completeness mismatch".into());
    }
    for (index, (file, control)) in report.files.iter().zip(&native.controls).enumerate() {
        if control.is_some_and(|control| {
            !control.is_file_local_quota()
                || control.scope != (NativeScope::File { index })
                || file.status != FactStatus::ResourceLimit
        }) {
            return Err("Native Python report/control scope mismatch".into());
        }
    }
    let metadata = LanguageMetadata {
        name: "python".into(),
        parser: "ruff".into(),
        parser_version: analysis::NATIVE_PYTHON_PARSER_VERSION.into(),
        parser_sha256: report.identity.sha256,
        runtime: "native".into(),
        runtime_version: env!("CARGO_PKG_VERSION").into(),
        scan_policy: analysis::POLICY_VERSION.into(),
    };
    diagnostics.extend(report.diagnostics.into_iter().map(|warning| Diagnostic {
        code: warning.code.into(),
        path: warning.path,
        message: warning.message,
    }));
    diagnostics.push(Diagnostic {
        code: "python_native_experimental".into(),
        path: String::new(),
        message: "Experimental native Ruff backend: exact CPython compatibility is pending; strict G4 remains OPEN. No Python process or helper fallback is used.".into(),
    });
    for (file, control) in report.files.iter().zip(&native.controls) {
        if file.status != FactStatus::AcceptedFacts {
            #[derive(Serialize)]
            struct Status<'a> {
                status: FactStatus,
                #[serde(skip_serializing_if = "Option::is_none")]
                reason: Option<&'static str>,
                #[serde(skip_serializing_if = "Option::is_none")]
                failure_line: Option<usize>,
                #[serde(skip_serializing_if = "Option::is_none")]
                certificate: Option<&'a super::failures::Failure>,
                #[serde(skip_serializing_if = "Option::is_none")]
                control: Option<&'a NativeFailure>,
            }
            diagnostics.push(Diagnostic {
                code: "python_native_file_status".into(),
                path: file.path.into(),
                message: serde_json::to_string(&Status {
                    status: file.status,
                    reason: file.reason,
                    failure_line: file.failure_line,
                    certificate: file.failure.as_ref(),
                    control: control.as_ref(),
                })
                .map_err(|error| format!("Native Python status serialization: {error}"))?,
            });
        }
    }
    diagnostics.sort_by(|a, b| (&a.path, &a.code, &a.message).cmp(&(&b.path, &b.code, &b.message)));
    diagnostics.dedup_by(|a, b| a.path == b.path && a.code == b.code && a.message == b.message);
    let snapshot_id = snapshot_hash(
        &(
            analysis::POLICY_VERSION,
            analysis::NATIVE_PYTHON_EXTRACTOR_VERSION,
            snapshot_hash(
                &(
                    include_str!("public_native.rs"),
                    include_str!("../../analysis.rs"),
                ),
                &mut expired,
            )?,
            &metadata,
            &root_package,
            &files,
        ),
        &mut expired,
    )?;
    let evidence = Evidence {
        schema_version: "ideomancer.evidence.v2".into(),
        snapshot_id,
        extractor_version: analysis::NATIVE_PYTHON_EXTRACTOR_VERSION.into(),
        python_version: String::new(),
        language: Some(metadata),
        files,
        facts: report
            .facts
            .into_iter()
            .map(|fact| Fact {
                id: fact.id,
                kind: fact.kind,
                path: fact.path,
                line: fact.line,
                end_line: fact.end_line,
                symbol: fact.symbol,
                value: fact.value,
            })
            .collect(),
        diagnostics,
        complete: complete && native.complete,
    };
    python_facts::measure_detailed(&evidence, analysis::MAX_OUTPUT, &mut expired)
        .map_err(|error| format!("Native Python final Evidence serialization: {error:?}"))?;
    Ok(evidence)
}

fn snapshot_hash(
    value: &impl Serialize,
    check: &mut impl FnMut() -> bool,
) -> Result<String, String> {
    // Count and hash directly into a bounded writer; never materialize snapshot JSON.
    struct HashWriter<'a, C> {
        hash: Sha256,
        count: python_facts::CountWriter,
        check: &'a mut C,
    }
    impl<C: FnMut() -> bool> Write for HashWriter<'_, C> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.count.write_all(bytes)?;
            for chunk in bytes.chunks(256) {
                if (self.check)() {
                    return Err(io::Error::other("native snapshot deadline"));
                }
                self.hash.update(chunk);
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    if check() {
        return Err("Native Python snapshot deadline".into());
    }
    let mut writer = HashWriter {
        hash: Sha256::new(),
        count: python_facts::CountWriter::new(analysis::MAX_OUTPUT),
        check,
    };
    serde_json::to_writer(&mut writer, value)
        .map_err(|error| format!("Native Python bounded snapshot serialization: {error}"))?;
    if (writer.check)() {
        return Err("Native Python snapshot deadline".into());
    }
    Ok(format!("{:x}", writer.hash.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Source, SourceFile};

    fn scan(inputs: &[(&str, &[u8])], package: &str) -> Scan {
        Scan {
            files: inputs
                .iter()
                .map(|(path, bytes)| SourceFile {
                    path: (*path).into(),
                    sha256: analysis::hash(bytes),
                })
                .collect(),
            sources: inputs
                .iter()
                .map(|(path, bytes)| Source {
                    path: (*path).into(),
                    module: if package.is_empty() {
                        path.trim_end_matches(".py").replace('/', ".")
                    } else {
                        format!(
                            "{package}.{}",
                            path.trim_end_matches(".py").replace('/', ".")
                        )
                    },
                    hex: String::new(),
                    bytes: bytes.to_vec(),
                })
                .collect(),
            diagnostics: Vec::new(),
            complete: true,
            root_package: package.into(),
        }
    }

    #[test]
    fn native_facts_metadata_and_deterministic_snapshot() {
        let inputs = [("app.py", b"import os\nfrom pkg import item\nclass Service(Base):\n    dep: Dependency\n    def run(self, value: Input) -> Output:\n        return build(value)\n".as_slice())];
        let first = from_scan(scan(&inputs, "pkg")).unwrap();
        let second = from_scan(scan(&inputs, "pkg")).unwrap();
        assert!(first.complete);
        assert_eq!(
            serde_json::to_string(&first).unwrap(),
            serde_json::to_string(&second).unwrap()
        );
        for kind in [
            "module",
            "import",
            "from_import",
            "class",
            "attribute_annotation",
            "function",
            "parameter_annotation",
            "return_annotation",
            "call",
        ] {
            assert!(first.facts.iter().any(|fact| fact.kind == kind), "{kind}");
        }
        let native_scan = scan(&inputs, "pkg");
        let native = super::super::facts::extract_native_v1_with(
            &native_scan.sources,
            |_| false,
            super::super::facts::NativeLimits::practical(),
            None,
        )
        .unwrap();
        assert_eq!(
            native.candidate.report.identity.policy,
            "python-native-practical-controls-2"
        );
        assert_eq!(
            first.facts.iter().map(|fact| &fact.id).collect::<Vec<_>>(),
            native
                .candidate
                .report
                .facts
                .iter()
                .map(|fact| &fact.id)
                .collect::<Vec<_>>()
        );
        let metadata = first.language.as_ref().unwrap();
        assert_eq!(first.schema_version, "ideomancer.evidence.v2");
        assert_eq!(
            first.extractor_version,
            analysis::NATIVE_PYTHON_EXTRACTOR_VERSION
        );
        assert!(first.python_version.is_empty());
        assert_eq!(metadata.name, "python");
        assert_eq!(metadata.parser, "ruff");
        assert_eq!(
            metadata.parser_version,
            analysis::NATIVE_PYTHON_PARSER_VERSION
        );
        assert_eq!(
            metadata.parser_sha256,
            native.candidate.report.identity.sha256
        );
        assert_eq!(metadata.runtime, "native");
        assert_eq!(metadata.runtime_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(metadata.scan_policy, analysis::POLICY_VERSION);
        for warning in &native.candidate.report.diagnostics {
            assert!(first.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == warning.code
                    && diagnostic.path == warning.path
                    && diagnostic.message == warning.message
            }));
        }
        assert_eq!(
            first
                .diagnostics
                .iter()
                .filter(|d| d.code == "python_native_experimental")
                .count(),
            1
        );
        let mut renamed = scan(&inputs, "pkg");
        renamed.root_package = "different".into();
        assert_ne!(first.snapshot_id, from_scan(renamed).unwrap().snapshot_id);
        let mut incomplete = scan(&inputs, "pkg");
        incomplete.complete = false;
        assert!(!from_scan(incomplete).unwrap().complete);
    }

    #[test]
    fn invalid_and_unsupported_bytes_keep_baselines_and_siblings() {
        let evidence = from_scan(scan(
            &[
                ("invalid.py", b"def broken(:\n"),
                ("nul.py", b"x=\0\n"),
                ("unsupported.py", b"# coding: unknown-native-codec\nx=1\n"),
                ("valid.py", b"def good(): return call()\n"),
            ],
            "",
        ))
        .unwrap();
        assert!(!evidence.complete);
        assert_eq!(evidence.files.len(), 4);
        assert!(evidence
            .facts
            .iter()
            .any(|fact| fact.path == "valid.py" && fact.kind == "call"));
        for path in ["invalid.py", "nul.py", "unsupported.py"] {
            let facts: Vec<_> = evidence
                .facts
                .iter()
                .filter(|fact| fact.path == path)
                .collect();
            assert_eq!(facts.len(), 1, "{path}");
            assert_eq!(facts[0].kind, "module");
            assert!(evidence
                .diagnostics
                .iter()
                .any(|d| d.path == path && d.code == "python_native_file_status"));
        }
        let status = |path| -> serde_json::Value {
            serde_json::from_str(
                &evidence
                    .diagnostics
                    .iter()
                    .find(|d| d.path == path && d.code == "python_native_file_status")
                    .unwrap()
                    .message,
            )
            .unwrap()
        };
        assert_eq!(status("nul.py")["failure_line"], 0);
        assert_eq!(status("nul.py")["certificate"]["line"], 0);
        assert!(status("unsupported.py").get("certificate").is_none());
    }

    #[test]
    fn public_native_selects_practical_checkpoint_policy() {
        let source = "value is None\n".repeat(2048);
        let inputs = [("ordinary.py", source.as_bytes())];
        let evidence = from_scan(scan(&inputs, "")).unwrap();
        assert!(evidence.complete);
        assert!(!evidence
            .diagnostics
            .iter()
            .any(|item| item.code == "python_native_file_status"));
        let strict_scan = scan(&inputs, "");
        let strict = super::super::extract_native_v1_fact_candidates(&strict_scan.sources).unwrap();
        assert!(!strict.complete);
        assert_eq!(
            strict.candidate.report.identity.policy,
            "python-native-target-312-v1-private-controls-5"
        );
    }

    #[test]
    fn public_native_recovers_nested_compounds_generics_and_sibling_methods() {
        let source = super::super::byte_construction_tests::nested_compound_source();
        let inputs = [("compositions.py", source.as_bytes())];
        let evidence = from_scan(scan(&inputs, "synthetic")).unwrap();
        assert!(evidence.complete);
        assert!(!evidence
            .diagnostics
            .iter()
            .any(|item| item.code == "python_native_file_status"));
        for (kind, name) in [
            ("class", "Container"),
            ("function", "run"),
            ("class", "Sibling"),
            ("function", "ping"),
        ] {
            assert!(
                evidence
                    .facts
                    .iter()
                    .any(|fact| fact.kind == kind && fact.value == name),
                "{kind}/{name}"
            );
        }
        assert!(evidence
            .facts
            .iter()
            .any(|fact| fact.kind == "call" && fact.value.contains("recover")));
    }

    #[cfg(unix)]
    #[test]
    fn filesystem_extraction_never_executes_fixture() {
        let root = tempfile::tempdir().unwrap();
        let marker = root.path().join("executed");
        std::fs::write(
            root.path().join("app.py"),
            format!(
                "from pathlib import Path\nPath({:?}).write_text('executed')\nclass App: pass\n",
                marker.to_str().unwrap()
            ),
        )
        .unwrap();
        let evidence = extract(root.path()).unwrap();
        assert!(evidence.complete);
        assert!(evidence.facts.iter().any(|fact| fact.kind == "class"));
        assert!(!marker.exists());
    }

    #[test]
    fn evidence_backend_metadata_cannot_impersonate_a_helper_or_javascript() {
        let evidence = from_scan(scan(&[("app.py", b"class App: pass\n")], "")).unwrap();
        assert_eq!(evidence.validate_language(), Ok(analysis::Language::Python));
        assert_eq!(
            analysis::PythonBackend::from_evidence(&evidence),
            Ok(analysis::PythonBackend::Native)
        );
        let encoded = serde_json::to_value(&evidence).unwrap();
        for (field, invalid) in [
            ("parser", "typescript"),
            ("runtime", "python"),
            ("name", "javascript-typescript"),
            ("parserVersion", "unknown"),
            ("parserSha256", "not-a-hash"),
            ("runtimeVersion", ""),
            ("scanPolicy", "unknown"),
        ] {
            let mut changed = encoded.clone();
            changed["language"][field] = serde_json::json!(invalid);
            let changed: Evidence = serde_json::from_value(changed).unwrap();
            assert!(changed.validate_language().is_err(), "{field}");
        }
        let mut changed = encoded;
        changed["schemaVersion"] = serde_json::json!("ideomancer.evidence.v1");
        changed["pythonVersion"] = serde_json::json!("3.12.11");
        changed.as_object_mut().unwrap().remove("language");
        let changed: Evidence = serde_json::from_value(changed).unwrap();
        assert!(
            changed.validate_language().is_err(),
            "native extractor may not masquerade as helper v1"
        );
        let legacy = Evidence {
            schema_version: "ideomancer.evidence.v1".into(),
            extractor_version: analysis::EXTRACTOR_VERSION.into(),
            python_version: "3.12.11".into(),
            ..Evidence::default()
        };
        assert_eq!(
            analysis::PythonBackend::from_evidence(&legacy),
            Ok(analysis::PythonBackend::Helper)
        );
    }

    #[test]
    fn inventory_mismatches_fail_closed() {
        let inputs = [("app.py", b"x=1\n".as_slice())];
        let mut bad = scan(&inputs, "");
        bad.files[0].sha256 = "0".repeat(64);
        assert!(from_scan(bad).unwrap_err().contains("path/hash"));
        let mut bad = scan(&inputs, "");
        bad.files.clear();
        assert!(from_scan(bad).unwrap_err().contains("length mismatch"));
        let mut bad = scan(&inputs, "");
        bad.files[0].path = "other.py".into();
        assert!(from_scan(bad).unwrap_err().contains("path/hash"));
    }

    #[test]
    fn final_evidence_measurement_includes_envelope_and_escaping() {
        let mut evidence = Evidence::default();
        evidence.diagnostics.push(Diagnostic {
            code: "warning".into(),
            path: "app.py".into(),
            message: "\"\\\n".repeat(100),
        });
        let size = serde_json::to_vec(&evidence).unwrap().len();
        assert_eq!(
            python_facts::measure_detailed(&evidence, size, &mut || false).unwrap(),
            size
        );
        assert!(python_facts::measure_detailed(&evidence, size - 1, &mut || false).is_err());
        assert!(
            python_facts::measure_detailed(&evidence, analysis::MAX_OUTPUT, &mut || true).is_err()
        );
        let value = (analysis::POLICY_VERSION, &evidence.files);
        assert_eq!(
            snapshot_hash(&value, &mut || false).unwrap(),
            analysis::hash(&serde_json::to_vec(&value).unwrap())
        );
        assert!(snapshot_hash(&value, &mut || true).is_err());
    }

    #[test]
    fn terminal_boundary_retains_primary_and_cleanup() {
        use super::super::native_target::{InvariantSite, NativeCause, NativePhase};
        let primary = NativeFailure::cancelled(NativePhase::Final, Some(0));
        let cleanup = NativeFailure::invocation(
            NativeCause::InternalInvariant {
                site: InvariantSite::AccountingUnderflow,
            },
            NativePhase::PostDrop,
            Some(0),
        );
        let message = terminal_error(NativeTerminal {
            primary,
            cleanup: Some(cleanup),
        });
        for detail in [
            "primary=",
            "Cancelled",
            "cleanup=Some",
            "AccountingUnderflow",
            "PostDrop",
        ] {
            assert!(message.contains(detail), "{message}");
        }
    }
}
