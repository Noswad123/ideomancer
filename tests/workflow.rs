//! Frozen interpretation state, retry and strict protocol contracts.
#![cfg(unix)]
mod pipeline;
use pipeline::*;
use serde_json::json;
use std::fs;
use std::time::{Duration, Instant};

#[test]
fn invalid_overlays_and_envelopes_fail_closed_without_retry_or_fact_rewrites() {
    for mode in [
        "bad_hash",
        "bad_schema",
        "old_proposal",
        "unknown_entity",
        "unknown_group",
        "unknown_citation",
        "duplicate_entity",
        "duplicate_group",
        "empty_citations",
        "duplicate_citation",
        "blank_rationale",
        "blank_label",
        "long_label",
        "unsafe_label",
        "unknown_field",
        "unknown_manifest_field",
        "missing_field",
        "wrong_type",
        "bad_request",
        "bad_protocol",
        "bad_status",
        "unknown_envelope",
        "missing_output",
        "fenced",
        "invalid_json",
        "duplicate_key",
    ] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let facts = artifacts(&saved);
        let output = f
            .interpret(&saved)
            .env("PIPELINE_MODE", mode)
            .output()
            .unwrap();
        failure(&output);
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["status"], "failed", "{mode}: {report}");
        assert_eq!(report["success"], false);
        assert_eq!(f.aggregate()["coverage"]["failedBatchCount"], 1, "{mode}");
        assert!(!f.out.join("view-model.json").exists(), "{mode}");
        let before = artifacts(&f.out);
        failure(&f.interpret(&saved).output().unwrap());
        assert_eq!(artifacts(&f.out), before, "{mode}");
        assert_eq!(artifacts(&saved), facts, "{mode}");
        assert_eq!(f.calls().len(), 1, "{mode}");
        f.safe();
    }
}

#[test]
fn empty_partial_overlay_is_an_explicit_draft_not_an_error_fallback() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    let report = success(
        &f.interpret(&saved)
            .env("PIPELINE_MODE", "empty")
            .output()
            .unwrap(),
    );
    assert_eq!(report["status"], "draft");
    let baseline = read_json(&f.out.join("baseline.json"));
    let view = read_json(&f.out.join("view-model.json"));
    assert_eq!(view["presentation"], baseline["presentation"]);
    assert_eq!(view["bundle"], baseline["bundle"]);
    assert_eq!(
        view["interpretation"]["manifest"]["batches"][0]["manifest"]["entityOverrides"],
        json!([])
    );
    assert_eq!(view["interpretation"]["status"], "draft");
}

#[test]
fn explicit_retry_preserves_attempt_receipts_and_changes_request_identity() {
    for (mode, status) in [
        ("nonzero", "failed"),
        ("failure", "failed"),
        ("indeterminate", "indeterminate"),
    ] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let output = f
            .interpret(&saved)
            .env("PIPELINE_MODE", mode)
            .output()
            .unwrap();
        failure(&output);
        assert_eq!(f.batch_state()["status"], status);
        let before = artifacts(&f.out);
        let denied = f.interpret(&saved).output().unwrap();
        failure(&denied);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&denied.stdout).unwrap()["status"],
            status
        );
        assert_eq!(artifacts(&f.out), before);
        assert_eq!(f.calls().len(), 1);
        success(&f.interpret(&saved).arg("--retry").output().unwrap());
        let after = artifacts(&f.out);
        for name in ["baseline.json", "plan.json"] {
            assert_eq!(
                after[std::path::Path::new(name)],
                before[std::path::Path::new(name)]
            );
        }
        let relative = f.first_batch().strip_prefix(&f.out).unwrap().to_path_buf();
        for name in [
            "packet.json",
            "attempt-0001.request.json",
            "attempt-0001.result.json",
        ] {
            assert_eq!(after[&relative.join(name)], before[&relative.join(name)]);
        }
        let calls = f.calls();
        assert_eq!(calls.len(), 2);
        assert_ne!(
            calls[0]["request"]["requestId"],
            calls[1]["request"]["requestId"]
        );
        assert_eq!(calls[0]["request"]["input"], calls[1]["request"]["input"]);
        assert_eq!(f.batch_state()["attempts"], 2);
        let draft = artifacts(&f.out);
        success(&f.interpret(&saved).arg("--retry").output().unwrap());
        assert_eq!(artifacts(&f.out), draft);
        assert_eq!(
            f.calls().len(),
            2,
            "--retry must not repeat a completed draft"
        );
    }
}

#[test]
fn invocation_changes_cannot_reuse_or_replace_drafts_or_failed_work() {
    for failed in [false, true] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let output = f
            .interpret(&saved)
            .env("PIPELINE_MODE", if failed { "nonzero" } else { "valid" })
            .output()
            .unwrap();
        if failed {
            failure(&output);
        } else {
            success(&output);
        }
        let before = artifacts(&f.out);
        let other_agent = executable(
            &f.directory,
            "different agent",
            "raise RuntimeError('must not run')\n",
        );
        for (flag, value) in [
            ("--model", "different-model".to_owned()),
            ("--agent", other_agent.to_str().unwrap().to_owned()),
            ("--timeout-seconds", "600".to_owned()),
        ] {
            // Build from scratch: duplicate Clap arguments are usage errors, not binding tests.
            let mut command = f.command();
            command
                .arg("interpret")
                .arg(&saved)
                .arg("--out")
                .arg(&f.out)
                .arg("--agent")
                .arg(if flag == "--agent" {
                    &other_agent
                } else {
                    &f.agent
                })
                .args([
                    "--model",
                    if flag == "--model" {
                        &value
                    } else {
                        "offline-model"
                    },
                ]);
            if flag == "--timeout-seconds" {
                command.args([flag, &value]);
            }
            let denied = command.arg("--retry").output().unwrap();
            failure(&denied);
            assert!(denied.stdout.is_empty());
            assert_eq!(artifacts(&f.out), before);
        }
        assert_eq!(f.calls().len(), 1);
    }
}

#[test]
fn timeout_and_output_overflow_are_bounded_and_never_implicitly_repeated() {
    for mode in ["timeout", "noisy_timeout"] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let start = Instant::now();
        let output = f
            .interpret(&saved)
            .args(["--timeout-seconds", "3"])
            .env("PIPELINE_MODE", mode)
            .output()
            .unwrap();
        failure(&output);
        assert!(start.elapsed() < Duration::from_secs(15));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            report["status"],
            if mode == "timeout" {
                "indeterminate"
            } else {
                "failed"
            }
        );
        let request = f.request();
        assert_eq!(request["timeoutMs"], 2700);
        let before = artifacts(&f.out);
        failure(
            &f.interpret(&saved)
                .args(["--timeout-seconds", "3"])
                .output()
                .unwrap(),
        );
        assert_eq!(artifacts(&f.out), before);
        assert!(f.calls().len() <= 1);
    }
}

#[test]
fn artifact_tampering_and_foreign_files_are_not_repaired_by_reuse_or_retry() {
    for name in [
        "baseline.json",
        "plan.json",
        "packet.json",
        "manifest.json",
        "view-model.json",
        "state.json",
        "attempt-0001.request.json",
        "attempt-0001.result.json",
        "attempt-0002.request.json",
        "notes.txt",
    ] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        success(&f.interpret(&saved).output().unwrap());
        let parent = if name.starts_with("attempt-") || name == "packet.json" {
            f.first_batch()
        } else {
            f.out.clone()
        };
        fs::write(parent.join(name), "{}").unwrap();
        let before = artifacts(&f.out);
        failure(&f.interpret(&saved).arg("--retry").output().unwrap());
        assert_eq!(artifacts(&f.out), before, "{name}");
        assert_eq!(f.calls().len(), 1);
    }
}

#[test]
fn saved_input_tampering_before_or_during_execution_cannot_publish_a_draft() {
    for during in [false, true] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let evidence = saved.join("evidence.json");
        if !during {
            fs::write(&evidence, "{}").unwrap();
        }
        let output = f
            .interpret(&saved)
            .env(
                "PIPELINE_MODE",
                if during { "change_input" } else { "valid" },
            )
            .env("PIPELINE_MUTATE", &evidence)
            .output()
            .unwrap();
        failure(&output);
        if f.out.exists() {
            assert_eq!(f.aggregate()["coverage"]["succeededBatchCount"], 0);
        }
        assert!(!f.out.join("view-model.json").exists());
        assert_eq!(f.calls().len(), usize::from(during));
    }
}

#[test]
fn storage_changed_during_execution_preserves_running_state_and_operator_notes() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    let output = f
        .interpret(&saved)
        .env("PIPELINE_MODE", "change_output")
        .output()
        .unwrap();
    failure(&output);
    assert!(output.stdout.is_empty());
    assert_eq!(f.batch_state()["status"], "running");
    assert_eq!(
        fs::read_to_string(f.first_batch().join("notes.txt")).unwrap(),
        "operator notes"
    );
    let before = artifacts(&f.out);
    failure(&f.interpret(&saved).output().unwrap());
    assert_eq!(artifacts(&f.out), before);
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn provider_error_bodies_never_enter_reports_or_persisted_artifacts() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    let output = f
        .interpret(&saved)
        .env("PIPELINE_MODE", "indeterminate")
        .output()
        .unwrap();
    failure(&output);
    for bytes in [&output.stdout, &output.stderr] {
        assert!(!String::from_utf8_lossy(bytes).contains("private-provider-needle"));
    }
    for (bytes, _) in artifacts(&f.out).values() {
        assert!(!String::from_utf8_lossy(bytes).contains("private-provider-needle"));
    }
}

#[test]
fn refreshed_saved_facts_cannot_rebind_an_existing_draft() {
    let f = Fixture::new();
    let original = f.extract();
    let saved = Fixture::saved(&original);
    success(&f.interpret(&saved).output().unwrap());
    let draft = artifacts(&f.out);
    fs::write(
        f.root.join("added.py"),
        "def new_declaration():\n    return 99\n",
    )
    .unwrap();
    let changed = f.extract();
    assert_ne!(changed["snapshotId"], original["snapshotId"]);
    failure(
        &f.interpret(&Fixture::saved(&changed))
            .arg("--retry")
            .output()
            .unwrap(),
    );
    assert_eq!(artifacts(&f.out), draft);
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn citations_present_only_in_full_saved_facts_are_not_delivered_authority() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    success(&f.interpret(&saved).output().unwrap());
    let packet = f.packet();
    let evidence = read_json(&saved.join("evidence.json"));
    let foreign = evidence["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fact| fact["id"].as_str().unwrap())
        .find(|id| {
            !packet["evidence"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["factId"] == *id)
        })
        .expect("synthetic literals/imports must leave some facts outside normalized citations");
    let other = f.directory.join("undelivered citation run");
    let output = f
        .command()
        .arg("interpret")
        .arg(&saved)
        .arg("--out")
        .arg(&other)
        .arg("--agent")
        .arg(&f.agent)
        .args(["--model", "offline-model"])
        .env("PIPELINE_MODE", "inventory_citation")
        .env("PIPELINE_FOREIGN_CITATION", foreign)
        .output()
        .unwrap();
    failure(&output);
    assert_eq!(
        read_json(&other.join("manifest.json"))["coverage"]["failedBatchCount"],
        1
    );
    assert!(!other.join("view-model.json").exists());
    assert_eq!(f.calls().len(), 2);
}

#[test]
fn input_and_output_locks_prevent_agent_calls_and_preserve_lock_owners() {
    for input_lock in [false, true] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let locked = if input_lock { &saved } else { &f.out };
        let lock = locked.with_file_name(format!(
            ".{}.lock",
            locked.file_name().unwrap().to_str().unwrap()
        ));
        fs::write(&lock, "operator-owned lock").unwrap();
        let before = artifacts(&saved);
        let output = f.interpret(&saved).output().unwrap();
        failure(&output);
        assert!(String::from_utf8_lossy(&output.stderr).contains("locked"));
        assert_eq!(fs::read_to_string(lock).unwrap(), "operator-owned lock");
        assert_eq!(artifacts(&saved), before);
        assert!(!f.out.exists());
        assert!(f.calls().is_empty());
    }
}
