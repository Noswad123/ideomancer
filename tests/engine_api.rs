//! Offline consumer contracts using only synthetic source and trusted test tools.
#![cfg(unix)]

use ideomancer_core::engine::v1::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn roundtrip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: &T) {
    assert_eq!(
        *value,
        serde_json::from_slice::<T>(&serde_json::to_vec(value).unwrap()).unwrap()
    );
    let schema: Value =
        serde_json::from_str(include_str!("../docs/engine-api.schema.json")).unwrap();
    let name = std::any::type_name::<T>().rsplit("::").next().unwrap();
    assert!(
        matches_schema(
            &schema,
            &schema["$defs"][name],
            &serde_json::to_value(value).unwrap()
        ),
        "schema mismatch for {name}"
    );
}

// Validate the subset of JSON Schema used by the checked-in DTO definitions,
// without adding a runtime/schema-generator dependency to the public crate.
fn matches_schema(root: &Value, schema: &Value, value: &Value) -> bool {
    let Some(definition) = schema.as_object() else {
        return false;
    };
    if let Some(reference) = definition.get("$ref") {
        return matches_schema(
            root,
            root.pointer(reference.as_str().unwrap().strip_prefix('#').unwrap())
                .unwrap(),
            value,
        );
    }
    if let Some(variants) = definition.get("oneOf") {
        return variants
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| matches_schema(root, s, value))
            .count()
            == 1;
    }
    if let Some(variants) = definition.get("anyOf") {
        return variants
            .as_array()
            .unwrap()
            .iter()
            .any(|s| matches_schema(root, s, value));
    }
    if definition
        .get("const")
        .is_some_and(|expected| expected != value)
    {
        return false;
    }
    if definition
        .get("enum")
        .is_some_and(|options| !options.as_array().unwrap().contains(value))
    {
        return false;
    }
    if let Some(kind) = definition.get("type") {
        let kinds = kind
            .as_array()
            .cloned()
            .unwrap_or_else(|| vec![kind.clone()]);
        if !kinds.iter().any(|kind| match kind.as_str().unwrap() {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "integer" => value.as_u64().is_some(),
            "null" => value.is_null(),
            _ => panic!("unsupported schema type"),
        }) {
            return false;
        }
    }
    if let Some(fields) = value.as_object() {
        if definition.get("required").is_some_and(|required| {
            required
                .as_array()
                .unwrap()
                .iter()
                .any(|key| !fields.contains_key(key.as_str().unwrap()))
        }) {
            return false;
        }
        for (key, value) in fields {
            if let Some(property) = schema["properties"].get(key) {
                if !matches_schema(root, property, value) {
                    return false;
                }
            } else if schema["additionalProperties"] == false {
                return false;
            }
        }
    }
    if let Some(values) = value.as_array() {
        if let Some(items) = definition.get("items") {
            if !values
                .iter()
                .all(|value| matches_schema(root, items, value))
            {
                return false;
            }
        }
    }
    if let Some(number) = value.as_u64() {
        if definition
            .get("minimum")
            .is_some_and(|min| number < min.as_u64().unwrap())
            || definition
                .get("maximum")
                .is_some_and(|max| number > max.as_u64().unwrap())
        {
            return false;
        }
    }
    if let Some(text) = value.as_str() {
        if definition
            .get("minLength")
            .is_some_and(|min| text.chars().count() < min.as_u64().unwrap() as usize)
        {
            return false;
        }
    }
    true
}

struct Fixture {
    _temp: tempfile::TempDir,
    request: DiscoverRequest,
    tool: PathBuf,
    marker: PathBuf,
}

fn executable(path: &Path, source: &str) {
    fs::write(path, source).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("synthetic-app");
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("model.py"),
            "raise RuntimeError('target must never run')\nclass Widget: pass\n",
        )
        .unwrap();
        let tool = temp.path().join("trusted-extractor");
        let marker = temp.path().join("unexpected-tool-launch");
        let response = json!({"pythonVersion":"3.12.synthetic","complete":true,"diagnostics":[],"facts":[
            {"id":"class-widget","kind":"class","path":"model.py","symbol":"model.Widget","line":2,"endLine":2,"value":""}
        ]});
        executable(
            &tool,
            &format!("#!/bin/sh\n/bin/cat >/dev/null\nprintf '%s' '{response}'\n"),
        );
        let request = DiscoverRequest {
            source_root: root,
            output_container: temp.path().join("catalogs"),
            toolchain: Toolchain::Python {
                python: tool.clone(),
            },
        };
        Self {
            _temp: temp,
            request,
            tool,
            marker,
        }
    }

    fn disable_tools(&self) {
        executable(
            &self.tool,
            &format!(
                "#!/bin/sh\nprintf launched > '{}'\nexit 91\n",
                self.marker.display()
            ),
        );
    }
}

fn artifacts(root: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.insert(
                    path.clone(),
                    (
                        fs::read(&path).unwrap(),
                        fs::metadata(path).unwrap().modified().unwrap(),
                    ),
                );
            }
        }
    }
    files
}

#[test]
fn requests_reject_capability_smuggling_and_invalid_tool_combinations() {
    let fixture = Fixture::new();
    roundtrip(&fixture.request);
    for field in [
        "agent",
        "model",
        "args",
        "profile",
        "openapi",
        "retry",
        "configuration",
    ] {
        let mut value = serde_json::to_value(&fixture.request).unwrap();
        value[field] = json!("untrusted");
        assert!(
            serde_json::from_value::<DiscoverRequest>(value).is_err(),
            "{field}"
        );
    }
    for value in [
        json!({"language":"python","python":"/trusted/python","node":"/untrusted/node"}),
        json!({"language":"javascript_typescript","node":"/trusted/node","python":"/untrusted/python"}),
        json!({"language":"javascript_typescript","node":"/trusted/node"}),
    ] {
        assert!(serde_json::from_value::<Toolchain>(value).is_err());
    }
    assert!(serde_json::from_value::<BrowseOptions>(json!({"agent":"bad"})).is_err());
    assert!(serde_json::from_value::<ClassSelection>(json!({"kind":"all","args":[]})).is_err());
    assert!(
        serde_json::from_value::<RenderMode>(json!({"kind":"source_only","mmdc":"bad"})).is_err()
    );
    assert!(serde_json::from_value::<RenderMode>(
        json!({"kind":"svg","mmdc":"tool","install":true})
    )
    .is_err());
    assert_eq!(
        serde_json::from_value::<BrowseOptions>(json!({}))
            .unwrap()
            .limit,
        20
    );
    assert_eq!(RenderMode::default(), RenderMode::SourceOnly);
    let native = Toolchain::NativeJavaScriptTypeScript {};
    roundtrip(&native);
    assert_eq!(
        serde_json::to_value(native).unwrap(),
        json!({"language":"javascript_typescript_native"})
    );
    for field in ["node", "typescript", "python", "args", "runtime"] {
        let mut value = json!({"language":"javascript_typescript_native"});
        value[field] = json!("untrusted");
        assert!(
            serde_json::from_value::<Toolchain>(value).is_err(),
            "{field}"
        );
    }
    let native_python = Toolchain::NativePython {};
    roundtrip(&native_python);
    assert_eq!(
        serde_json::to_value(native_python).unwrap(),
        json!({"language":"python_native"})
    );
    for field in [
        "python",
        "node",
        "typescript",
        "args",
        "runtime",
        "fallback",
    ] {
        let mut value = json!({"language":"python_native"});
        value[field] = json!("untrusted");
        assert!(
            serde_json::from_value::<Toolchain>(value).is_err(),
            "{field}"
        );
    }
    let js = Toolchain::JavaScriptTypeScript {
        node: "/trusted/node".into(),
        typescript: "/trusted/typescript.js".into(),
    };
    roundtrip(&js);
    assert_eq!(
        serde_json::to_value(js).unwrap()["language"],
        "javascript_typescript"
    );
    let caps = capabilities();
    roundtrip(&caps);
    assert_eq!(caps.schema_version, API_VERSION);
    assert_eq!(
        caps.languages,
        vec![Language::Python, Language::JavaScriptTypeScript]
    );
    let mut target_tool = fixture.request.clone();
    let target_path = fixture.request.source_root.join("untrusted-python");
    executable(&target_path, "#!/bin/sh\nexit 97\n");
    target_tool.toolchain = Toolchain::Python {
        python: target_path,
    };
    assert_eq!(
        discover(&target_tool).unwrap_err().code,
        ErrorCode::InvalidRequest
    );
}

#[test]
fn native_python_public_discovery_saved_browse_and_class_diagrams_need_no_python() {
    let mut fixture = Fixture::new();
    fixture.disable_tools();
    fixture.request.toolchain = Toolchain::NativePython {};
    let first = discover(&fixture.request).unwrap();
    roundtrip(&first);
    assert!(first.complete);
    let evidence: Value =
        serde_json::from_slice(&fs::read(first.catalog_directory.join("evidence.json")).unwrap())
            .unwrap();
    assert_eq!(evidence["schemaVersion"], "ideomancer.evidence.v2");
    assert_eq!(evidence["language"]["name"], "python");
    assert_eq!(evidence["language"]["parser"], "ruff");
    assert_eq!(evidence["language"]["runtime"], "native");
    assert!(evidence.get("pythonVersion").is_none());
    assert!(evidence["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["code"] == "python_native_experimental"));
    let second = discover(&fixture.request).unwrap();
    assert_eq!(first.snapshot_id, second.snapshot_id);
    let handle = open_catalog(&first.catalog_directory).unwrap();
    let page = browse(
        &handle,
        &BrowseOptions {
            kind: Some(ItemKind::Class),
            ..BrowseOptions::default()
        },
    )
    .unwrap();
    roundtrip(&page);
    assert!(page.items.iter().any(|item| item.symbol == "model.Widget"));
    fs::remove_dir_all(&fixture.request.source_root).unwrap();
    let diagrams = class_diagrams(&handle, &ClassSelection::All, &RenderMode::SourceOnly).unwrap();
    roundtrip(&diagrams);
    assert!(diagrams.coverage.all_selected_classes_represented);
    assert_eq!(diagrams.coverage.catalog_classes, 1);
    assert!(diagrams
        .diagrams
        .iter()
        .all(|diagram| diagram.svg.is_none()));
    assert!(!fixture.marker.exists());
}

#[test]
fn native_python_incomplete_files_are_visible_and_hard_limits_do_not_publish() {
    let mut fixture = Fixture::new();
    fixture.disable_tools();
    fixture.request.toolchain = Toolchain::NativePython {};
    fs::write(
        fixture.request.source_root.join("broken.py"),
        "def broken(:\n",
    )
    .unwrap();
    fs::write(
        fixture.request.source_root.join("unsupported.py"),
        b"# coding: unknown-experimental-codec\nvalue=1\n",
    )
    .unwrap();
    let report = discover(&fixture.request).unwrap();
    assert!(!report.complete);
    let handle = open_catalog(&report.catalog_directory).unwrap();
    assert!(!browse(&handle, &BrowseOptions::default()).unwrap().complete);
    let evidence: Value =
        serde_json::from_slice(&fs::read(report.catalog_directory.join("evidence.json")).unwrap())
            .unwrap();
    for path in ["broken.py", "unsupported.py"] {
        assert!(evidence["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["path"] == path && d["code"] == "python_native_file_status"));
        let facts: Vec<_> = evidence["facts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["path"] == path)
            .collect();
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0]["kind"], "module");
    }
    let before = artifacts(&report.catalog_directory);
    fs::write(
        fixture.request.source_root.join("oversized.py"),
        vec![b' '; 1024 * 1024 + 1],
    )
    .unwrap();
    let error = discover(&fixture.request).unwrap_err();
    assert_eq!(error.code, ErrorCode::DiscoveryFailed);
    assert!(error.message.contains("1 MiB"));
    assert_eq!(artifacts(&report.catalog_directory), before);
    assert!(!fixture.marker.exists());
}

#[test]
fn retired_javascript_toolchain_is_wire_compatible_but_rejected_before_root_access() {
    let temp = tempfile::tempdir().unwrap();
    let toolchain: Toolchain = serde_json::from_value(json!({
        "language":"javascript_typescript", "node":"missing-node", "typescript":"missing-typescript"
    }))
    .unwrap();
    roundtrip(&toolchain);
    let error = discover(&DiscoverRequest {
        source_root: temp.path().join("missing-source"),
        output_container: temp.path().join("must-not-create"),
        toolchain,
    })
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidRequest);
    assert!(error.message.contains("native"), "{error}");
    assert!(
        error.message.contains("NativeJavaScriptTypeScript")
            || error.message.contains("javascript_typescript_native"),
        "{error}"
    );
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
}

#[test]
fn legacy_saved_javascript_remains_readable_and_native_rediscovery_invalidates_old_claims() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("source");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("app.ts"), "export class Widget { run() {} }").unwrap();
    let request = DiscoverRequest {
        source_root: root,
        output_container: temp.path().join("catalogs"),
        toolchain: Toolchain::NativeJavaScriptTypeScript {},
    };
    let native = discover(&request).unwrap();
    let directory = &native.catalog_directory;
    let mut evidence: Value =
        serde_json::from_slice(&fs::read(directory.join("evidence.json")).unwrap()).unwrap();
    let mut catalog: Value =
        serde_json::from_slice(&fs::read(directory.join("catalog.json")).unwrap()).unwrap();
    let mut receipt: Value =
        serde_json::from_slice(&fs::read(directory.join("receipt.json")).unwrap()).unwrap();
    let legacy_snapshot = "synthetic-static-6-snapshot";
    for value in [&mut evidence, &mut catalog] {
        value["extractorVersion"] = json!("javascript-typescript-static-6-generic-facts");
        value["snapshotId"] = json!(legacy_snapshot);
    }
    evidence["language"]["parser"] = json!("typescript");
    evidence["language"]["runtime"] = json!("node");
    evidence["language"]["parserVersion"] = json!("synthetic-legacy-typescript");
    evidence["language"]["runtimeVersion"] = json!("synthetic-legacy-node");
    for (name, key, value) in [
        ("evidence.json", "evidenceSha256", &evidence),
        ("catalog.json", "catalogSha256", &catalog),
    ] {
        let bytes = serde_json::to_vec(value).unwrap();
        receipt[key] = json!(format!("{:x}", Sha256::digest(&bytes)));
        fs::write(directory.join(name), bytes).unwrap();
    }
    fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec(&receipt).unwrap(),
    )
    .unwrap();
    let legacy = open_catalog(directory).unwrap();
    assert_eq!(
        browse(&legacy, &BrowseOptions::default())
            .unwrap()
            .counts
            .classes,
        1
    );
    class_diagrams(&legacy, &ClassSelection::All, &RenderMode::SourceOnly).unwrap();
    let refreshed = discover(&request).unwrap();
    assert_ne!(refreshed.snapshot_id, legacy.snapshot_id());
    let current = open_catalog(&refreshed.catalog_directory).unwrap();
    assert_eq!(
        browse(&current, &BrowseOptions::default())
            .unwrap()
            .counts
            .classes,
        1
    );
    let before = artifacts(current.directory());
    assert_eq!(
        browse(&legacy, &BrowseOptions::default()).unwrap_err().code,
        ErrorCode::CatalogUnavailable
    );
    let error = class_diagrams(&legacy, &ClassSelection::All, &RenderMode::SourceOnly).unwrap_err();
    assert!(error.message.contains("stale"), "{error}");
    assert_eq!(before, artifacts(current.directory()));
}

#[test]
fn saved_catalog_operations_need_no_source_extractor_renderer_or_agent() {
    let fixture = Fixture::new();
    let discovered = discover(&fixture.request).unwrap();
    roundtrip(&discovered);
    assert_eq!(discovered.schema_version, API_VERSION);
    let handle = open_catalog(&discovered.catalog_directory).unwrap();
    assert_eq!(handle.source_root(), discovered.source_root);
    assert_eq!(handle.snapshot_id(), discovered.snapshot_id);
    assert_eq!(handle.is_complete(), discovered.complete);
    fs::remove_dir_all(&fixture.request.source_root).unwrap();
    fixture.disable_tools();
    let page = browse(&handle, &BrowseOptions::default()).unwrap();
    roundtrip(&page);
    assert_eq!(page.schema_version, API_VERSION);
    assert_eq!(page.counts.classes, 1);
    assert_eq!(page.items[0].kind, ItemKind::Class);
    let workflows = browse(
        &handle,
        &BrowseOptions {
            kind: Some(ItemKind::Workflow),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(workflows.items.is_empty());
    for selection in [
        ClassSelection::All,
        ClassSelection::Entry {
            id: page.items[0].id.clone(),
        },
        ClassSelection::Page {
            query: None,
            path: None,
            limit: 30,
            offset: 0,
        },
    ] {
        roundtrip(&selection);
        let report = class_diagrams(&handle, &selection, &RenderMode::default()).unwrap();
        roundtrip(&report);
        assert_eq!(report.schema_version, API_VERSION);
        assert_eq!(report.selection, selection);
        assert_eq!(report.coverage.home_classes, 1);
        assert!(report
            .diagrams
            .iter()
            .all(|diagram| diagram.svg.is_none() && diagram.mermaid.is_file()));
        let legend: Value = serde_json::from_slice(&fs::read(&report.legend).unwrap()).unwrap();
        assert_eq!(legend["schemaVersion"], "ideomancer.class-uml.v1");
        assert_eq!(
            serde_json::to_value(&report.coverage).unwrap(),
            legend["coverage"]
        );
        let before = artifacts(handle.directory());
        assert!(
            class_diagrams(&handle, &selection, &RenderMode::default())
                .unwrap()
                .reused
        );
        assert_eq!(before, artifacts(handle.directory()));
    }
    assert!(!fixture.marker.exists());
    let before = artifacts(handle.directory());
    let invalid_renderer = RenderMode::Svg {
        mmdc: fixture.tool.with_file_name("missing-renderer"),
    };
    assert!(class_diagrams(&handle, &ClassSelection::All, &invalid_renderer).is_err());
    assert_eq!(before, artifacts(handle.directory()));
    for limit in [0, 101] {
        assert_eq!(
            browse(
                &handle,
                &BrowseOptions {
                    limit,
                    ..Default::default()
                }
            )
            .unwrap_err()
            .code,
            ErrorCode::InvalidRequest
        );
    }
    for limit in [0, 31] {
        let selection = ClassSelection::Page {
            query: None,
            path: None,
            limit,
            offset: 0,
        };
        assert_eq!(
            class_diagrams(&handle, &selection, &RenderMode::default())
                .unwrap_err()
                .code,
            ErrorCode::InvalidRequest
        );
    }
    assert!(class_diagrams(
        &handle,
        &ClassSelection::Entry {
            id: "model.Widget".into()
        },
        &RenderMode::default()
    )
    .is_err());
    assert_eq!(before, artifacts(handle.directory()));
}

#[test]
fn source_only_ignores_cli_tool_environment() {
    let fixture = Fixture::new();
    fixture.disable_tools();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "saved_catalog_operations_need_no_source_extractor_renderer_or_agent",
            "--nocapture",
        ])
        .env("IDEOMANCER_AGENT", &fixture.tool)
        .env("IDEOMANCER_MMDC", &fixture.tool)
        .env("IDEOMANCER_PYTHON", &fixture.tool)
        .env("IDEOMANCER_NODE", &fixture.tool)
        .env("IDEOMANCER_TYPESCRIPT", &fixture.tool)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!fixture.marker.exists());
}

#[test]
fn executable_path_checks_python_and_renderer_but_native_javascript_needs_no_runtime() {
    const CHILD: &str = "IDEOMANCER_TEST_EXECUTABLE_PATH_FIXTURE";
    if let Some(base) = std::env::var_os(CHILD) {
        let base = PathBuf::from(base);
        let mut request = DiscoverRequest {
            source_root: base.join("synthetic-app"),
            output_container: base.join("catalogs"),
            toolchain: Toolchain::Python {
                python: "python3.12".into(),
            },
        };
        let python = discover(&request).unwrap();
        let catalog = open_catalog(python.catalog_directory).unwrap();
        assert_eq!(
            browse(&catalog, &BrowseOptions::default())
                .unwrap()
                .counts
                .classes,
            1
        );
        let render = RenderMode::Svg {
            mmdc: "mmdc".into(),
        };
        let report = class_diagrams(&catalog, &ClassSelection::All, &render).unwrap();
        assert!(report
            .diagrams
            .iter()
            .all(|diagram| diagram.svg.as_ref().is_some_and(|path| path.is_file())));

        request.toolchain = Toolchain::NativeJavaScriptTypeScript {};
        request.output_container = base.join("js-catalogs");
        assert!(discover(&request).unwrap().complete);

        {
            request.toolchain = Toolchain::Python {
                python: base.join("A/python3.12"),
            };
            let error = discover(&request).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest);
            assert!(
                error.message.contains("python3.12") && error.message.contains("executable"),
                "{error}"
            );
        }
        let before = artifacts(catalog.directory());
        for path in [base.join("A/mmdc"), base.join("A")] {
            let error = class_diagrams(
                &catalog,
                &ClassSelection::All,
                &RenderMode::Svg { mmdc: path },
            )
            .unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidRequest);
            assert!(error.message.contains("executable"), "{error}");
        }
        assert_eq!(before, artifacts(catalog.directory()));
        assert!(!base.join("source-executed").exists());
        return;
    }

    let fixture = Fixture::new();
    let base = fixture._temp.path();
    let first = base.join("A");
    let second = base.join("B");
    fs::create_dir(&first).unwrap();
    fs::create_dir(&second).unwrap();
    for name in ["python3.12", "mmdc"] {
        let path = first.join(name);
        fs::write(&path, "not executable\n").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
    }
    std::os::unix::fs::symlink(&fixture.tool, second.join("python3.12")).unwrap();
    fs::write(
        fixture.request.source_root.join("model.py"),
        format!(
            "open({:?}, 'w').write('executed')\nclass Widget: pass\n",
            base.join("source-executed")
        ),
    )
    .unwrap();
    fs::write(
        fixture.request.source_root.join("model.js"),
        "throw new Error('source must not execute');\n",
    )
    .unwrap();
    executable(
        &second.join("mmdc"),
        "#!/bin/sh\nprintf '<svg width=\"10\" height=\"10\"></svg>' > \"$4\"\n",
    );
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "executable_path_checks_python_and_renderer_but_native_javascript_needs_no_runtime",
            "--nocapture",
        ])
        .env(CHILD, base)
        .env("PATH", std::env::join_paths([first, second]).unwrap())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!base.join("source-executed").exists());
}

#[test]
fn stale_snapshot_and_source_identity_reject_without_publication() {
    let fixture = Fixture::new();
    let discovered = discover(&fixture.request).unwrap();
    let stale = open_catalog(&discovered.catalog_directory).unwrap();
    class_diagrams(&stale, &ClassSelection::All, &RenderMode::default()).unwrap();
    fs::write(
        fixture.request.source_root.join("extra.py"),
        "# changed snapshot\n",
    )
    .unwrap();
    let updated = discover(&fixture.request).unwrap();
    assert_ne!(stale.snapshot_id(), updated.snapshot_id);
    let current = open_catalog(&updated.catalog_directory).unwrap();
    class_diagrams(&current, &ClassSelection::All, &RenderMode::default()).unwrap();
    let before = artifacts(current.directory());
    let err = class_diagrams(&stale, &ClassSelection::All, &RenderMode::default()).unwrap_err();
    assert_eq!(err.code, ErrorCode::ClassDiagramFailed);
    assert!(err.message.contains("stale"));
    roundtrip(&err);
    assert_eq!(
        browse(&stale, &BrowseOptions::default()).unwrap_err().code,
        ErrorCode::CatalogUnavailable
    );
    assert_eq!(before, artifacts(current.directory()));

    // Keep snapshot/evidence intact but change the verified catalog root. This
    // independently exercises the source identity guard, not only snapshot IDs.
    fs::remove_dir_all(current.directory().join("views")).unwrap();
    let catalog_path = current.directory().join("catalog.json");
    let receipt_path = current.directory().join("receipt.json");
    let mut catalog: Value = serde_json::from_slice(&fs::read(&catalog_path).unwrap()).unwrap();
    catalog["sourceRoot"] = json!(fixture.request.source_root.with_file_name("other-source"));
    let mut bytes = serde_json::to_vec_pretty(&catalog).unwrap();
    bytes.push(b'\n');
    fs::write(catalog_path, &bytes).unwrap();
    let mut receipt: Value = serde_json::from_slice(&fs::read(&receipt_path).unwrap()).unwrap();
    receipt["catalogSha256"] = json!(format!("{:x}", Sha256::digest(bytes)));
    fs::write(receipt_path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    let replacement = open_catalog(current.directory()).unwrap();
    assert_eq!(replacement.snapshot_id(), current.snapshot_id());
    assert_ne!(replacement.source_root(), current.source_root());
    let before = artifacts(current.directory());
    assert!(
        class_diagrams(&current, &ClassSelection::All, &RenderMode::default())
            .unwrap_err()
            .message
            .contains("stale")
    );
    assert!(browse(&current, &BrowseOptions::default())
        .unwrap_err()
        .message
        .contains("stale"));
    assert_eq!(before, artifacts(current.directory()));
}

#[test]
fn schema_declares_the_consumer_contract() {
    let schema: Value =
        serde_json::from_str(include_str!("../docs/engine-api.schema.json")).unwrap();
    assert_eq!(schema["$defs"]["ApiVersion"]["const"], API_VERSION);
    for name in [
        "Capabilities",
        "DiscoverRequest",
        "DiscoveryReport",
        "BrowseOptions",
        "BrowseReport",
        "ClassSelection",
        "RenderMode",
        "ClassDiagramReport",
        "EngineError",
    ] {
        assert!(schema["$defs"][name].is_object(), "missing {name}");
    }
    assert_eq!(
        schema["$defs"]["DiscoverRequest"]["additionalProperties"],
        false
    );
    assert_eq!(
        schema["$defs"]["ClassCoverage"]["properties"]["relationsRepresentedAsFieldsVisible"]
            ["$ref"],
        "#/$defs/Count"
    );
}
