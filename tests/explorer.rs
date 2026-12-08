//! Saved-only explorer storage contracts. No Python, renderer or agent is needed.
#![cfg(unix)]

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::SystemTime;
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    home: PathBuf,
    root: PathBuf,
    catalog: PathBuf,
    marker: PathBuf,
    forbidden: PathBuf,
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn report(output: Output, complete: bool) -> Value {
    assert_eq!(
        output.status.code(),
        Some(if complete { 0 } else { 1 }),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("one valid JSON report even when incomplete")
}

fn artifacts(root: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut saved = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(parent) = pending.pop() {
        for entry in fs::read_dir(parent).unwrap() {
            let path = entry.unwrap().path();
            let meta = fs::symlink_metadata(&path).unwrap();
            assert!(!meta.file_type().is_symlink());
            if meta.is_dir() {
                pending.push(path);
            } else {
                assert!(meta.is_file());
                saved.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    (fs::read(&path).unwrap(), meta.modified().unwrap()),
                );
            }
        }
    }
    saved
}

impl Fixture {
    fn new(incomplete: bool) -> Self {
        // The validation harness sets TMPDIR to its owned disk-backed run.
        let temp = tempfile::tempdir().unwrap();
        let home = fs::canonicalize(temp.path()).unwrap();
        let root = home.join("synthetic-app");
        fs::create_dir(&root).unwrap();
        let marker = home.join("must-not-execute");
        fs::write(
            root.join("app.py"),
            format!(
                "from pathlib import Path\nPath({:?}).write_text('executed')\n{}",
                marker.to_str().unwrap(),
                SOURCE
            ),
        )
        .unwrap();
        if incomplete {
            fs::write(root.join("bad.py"), b"def broken(:\n").unwrap();
        }
        let forbidden = home.join("forbidden-tool");
        fs::write(
            &forbidden,
            format!(
                "#!/bin/sh\nprintf executed > '{}'\nexit 99\n",
                marker.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&forbidden, fs::Permissions::from_mode(0o755)).unwrap();
        let mut fixture = Self {
            _temp: temp,
            home,
            root,
            catalog: PathBuf::new(),
            marker,
            forbidden,
        };
        let discovered = report(
            fixture
                .cli()
                .arg("extract")
                .arg(&fixture.root)
                .args(["--json", "--python-backend", "native", "--out"])
                .arg(fixture.home.join("catalogs"))
                .output()
                .unwrap(),
            !incomplete,
        );
        fixture.catalog = discovered["catalogDirectory"].as_str().unwrap().into();
        assert!(fixture
            .catalog
            .join("views/view-model-v3/model.json")
            .is_file());
        assert!(fixture.slot().join("bundle.json").is_file());
        assert!(!fixture.marker.exists());
        fixture
    }

    fn cli(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ideomancer"));
        command
            .current_dir(&self.home)
            .env("PATH", self.home.join("missing-path"));
        for key in ["IDEOMANCER_PYTHON", "IDEOMANCER_AGENT", "IDEOMANCER_MMDC"] {
            command.env(key, &self.forbidden);
        }
        command.env_remove("IDEOMANCER_MODEL");
        command
    }

    fn export(&self) -> Output {
        self.cli()
            .arg("explore")
            .arg(&self.catalog)
            .arg("--export")
            .output()
            .unwrap()
    }

    fn slot(&self) -> PathBuf {
        self.catalog.join("views/explorer")
    }

    fn reject(&self) {
        let output = self.export();
        assert!(!output.status.success(), "{output:?}");
        assert!(!self.marker.exists());
    }
}

const SOURCE: &str = r#"
from fastapi import FastAPI
app = FastAPI()

class Base:
    pass

class Worker(Base):
    def work(self, value: str) -> str:
        return normalize(value)

@app.get('/items')
def endpoint():
    return Worker().work('sample')
"#;

#[test]
fn saved_only_export_has_grounded_dto_and_reuses_bytes_and_mtimes() {
    let fixture = Fixture::new(false);
    let original = artifacts(&fixture.catalog);
    fs::remove_dir_all(&fixture.root).unwrap();
    let first = report(fixture.export(), true);
    assert_eq!(first["schemaVersion"], "ideomancer.view-export.v1");
    assert_eq!(first["catalogDirectory"], json!(fixture.catalog));
    assert_eq!(first["bundle"], json!(fixture.slot().join("bundle.json")));
    assert_eq!(first["receipt"], json!(fixture.slot().join("receipt.json")));
    assert_eq!(
        first["viewModel"],
        json!(fixture.catalog.join("views/view-model-v3/model.json"))
    );
    assert_eq!(
        first["viewReceipt"],
        json!(fixture.catalog.join("views/view-model-v3/receipt.json"))
    );
    assert_eq!(first["complete"], true);
    assert_eq!(first["reused"], true, "extract already saved the baseline");
    assert!(!first["warnings"].as_array().unwrap().is_empty());
    let slot_files: BTreeSet<_> = fs::read_dir(fixture.slot())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(
        slot_files,
        BTreeSet::from(["bundle.json".into(), "receipt.json".into()])
    );
    let bytes = fs::read(fixture.slot().join("bundle.json")).unwrap();
    assert!(bytes.len() <= 16 * 1024 * 1024);
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(!text.contains("sourceRoot"));
    assert!(!text.contains(fixture.root.to_str().unwrap()));
    let bundle: Value = serde_json::from_slice(&bytes).unwrap();
    let keys: BTreeSet<_> = bundle
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from([
            "schemaVersion",
            "exporterVersion",
            "projectName",
            "snapshotId",
            "extractorVersion",
            "language",
            "complete",
            "warnings",
            "files",
            "entities",
            "calls",
            "relationships",
            "diagrams",
            "diagnostics",
            "coverage",
        ])
    );
    assert_eq!(bundle["schemaVersion"], "ideomancer.explorer.v1");
    assert_eq!(bundle["exporterVersion"], "explorer-1");
    assert_eq!(bundle["snapshotId"], first["snapshotId"]);
    assert_eq!(bundle["projectName"], "synthetic-app");
    assert_eq!(bundle["language"], "python");
    assert_eq!(bundle["complete"], true);
    let model = read_json(Path::new(first["viewModel"].as_str().unwrap()));
    assert_eq!(model["schemaVersion"], "ideomancer.view-model.v3");
    assert_eq!(model["bundle"], bundle);
    assert_eq!(
        model["input"]["bundleSha256"],
        hash(&serde_json::to_vec(&bundle).unwrap())
    );
    let view_receipt = read_json(Path::new(first["viewReceipt"].as_str().unwrap()));
    assert_eq!(view_receipt["schemaVersion"], "ideomancer.view-receipt.v1");
    assert_eq!(view_receipt["snapshotId"], first["snapshotId"]);
    assert_eq!(
        view_receipt["modelSha256"],
        hash(&fs::read(first["viewModel"].as_str().unwrap()).unwrap())
    );
    let evidence = read_json(&fixture.catalog.join("evidence.json"));
    let catalog = read_json(&fixture.catalog.join("catalog.json"));
    assert_eq!(bundle["extractorVersion"], evidence["extractorVersion"]);
    assert_eq!(bundle["files"], evidence["files"]);
    assert_eq!(bundle["coverage"]["classes"], 2);
    assert_eq!(bundle["coverage"]["apis"], 1);
    assert_eq!(bundle["coverage"]["callables"], 2);
    assert_eq!(bundle["coverage"]["modules"], 1);
    let entities = bundle["entities"].as_array().unwrap();
    let ids: BTreeSet<_> = entities.iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), entities.len());
    let check_source = |source: &Value| {
        let fact = evidence["facts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == source["factId"])
            .unwrap();
        for key in ["path", "line", "endLine"] {
            assert_eq!(source[key], fact[key]);
        }
        assert!(!Path::new(source["path"].as_str().unwrap()).is_absolute());
    };
    for entity in entities {
        check_source(&entity["source"]);
        if let Some(owner) = entity["ownerId"].as_str() {
            assert!(ids.contains(owner));
        }
        if let Some(id) = entity["catalogId"].as_str() {
            assert!(catalog["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["id"] == id));
        }
        for member in entity["members"].as_array().unwrap() {
            if !member["source"].is_null() {
                check_source(&member["source"]);
            }
        }
        for diagram_id in entity["diagramIds"].as_array().unwrap() {
            assert!(bundle["diagrams"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["id"] == *diagram_id
                    && d["entityIds"].as_array().unwrap().contains(&entity["id"])));
        }
    }
    assert!(entities.iter().any(|e| e["kind"] == "class"
        && e["members"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["kind"] == "method" && m["name"] == "work")));
    assert!(entities
        .iter()
        .any(|e| e["kind"] == "api" && e["httpMethod"] == "GET" && e["routePath"] == "/items"));
    for (key, coverage) in [
        ("calls", "calls"),
        ("relationships", "relationships"),
        ("diagrams", "diagrams"),
    ] {
        let items = bundle[key].as_array().unwrap();
        assert!(!items.is_empty(), "{key}");
        assert_eq!(bundle["coverage"][coverage], json!(items.len()));
    }
    for call in bundle["calls"].as_array().unwrap() {
        check_source(&call["source"]);
        if let Some(owner) = call["ownerId"].as_str() {
            assert!(ids.contains(owner));
        }
    }
    for relation in bundle["relationships"].as_array().unwrap() {
        assert!(ids.contains(relation["sourceId"].as_str().unwrap()));
        if let Some(target) = relation["targetId"].as_str() {
            assert!(ids.contains(target));
        }
        for source in relation["sources"].as_array().unwrap() {
            check_source(source);
        }
    }
    for diagram in bundle["diagrams"].as_array().unwrap() {
        assert!(!diagram["mermaid"].as_str().unwrap().is_empty());
        for id in diagram["entityIds"].as_array().unwrap() {
            assert!(ids.contains(id.as_str().unwrap()));
        }
    }
    let receipt = read_json(&fixture.slot().join("receipt.json"));
    assert_eq!(receipt["schemaVersion"], "ideomancer.explorer-receipt.v1");
    assert_eq!(receipt["exporterVersion"], "explorer-1");
    assert_eq!(receipt["snapshotId"], first["snapshotId"]);
    for (field, path) in [
        ("catalogSha256", fixture.catalog.join("catalog.json")),
        ("evidenceSha256", fixture.catalog.join("evidence.json")),
        ("bundleSha256", fixture.slot().join("bundle.json")),
    ] {
        assert_eq!(receipt[field], hash(&fs::read(path).unwrap()));
    }
    let saved = artifacts(&fixture.catalog);
    for (path, artifact) in original {
        assert_eq!(saved[&path], artifact);
    }
    let second = report(fixture.export(), true);
    assert_eq!(second["reused"], true);
    assert_eq!(saved, artifacts(&fixture.catalog));
    let index = fs::read_to_string(fixture.catalog.join("views/index.html")).unwrap();
    assert!(index.contains("href=\"explorer/bundle.json\">Explorer data (open in Svelte app)"));
    assert!(!index.contains("explorer/index.html"));
    report(
        fixture
            .cli()
            .arg("explore")
            .arg("--list")
            .arg(&fixture.catalog)
            .arg("--json")
            .output()
            .unwrap(),
        true,
    );
    report(
        fixture
            .cli()
            .arg("explore")
            .arg(&fixture.catalog)
            .args(["--kind", "class", "--no-render"])
            .output()
            .unwrap(),
        true,
    );
    assert!(fixture.catalog.join("views/class/index.html").is_file());
    let with_class_view = artifacts(&fixture.catalog);
    assert_eq!(report(fixture.export(), true)["reused"], true);
    assert_eq!(with_class_view, artifacts(&fixture.catalog));
    assert!(!fixture.marker.exists());
}

#[test]
fn incomplete_saved_evidence_exports_valid_report_with_exit_one() {
    let fixture = Fixture::new(true);
    fs::rename(&fixture.root, fixture.home.join("removed-source")).unwrap();
    let exported = report(fixture.export(), false);
    assert_eq!(exported["complete"], false);
    let bundle = read_json(&fixture.slot().join("bundle.json"));
    assert_eq!(bundle["complete"], false);
    assert!(!bundle["diagnostics"].as_array().unwrap().is_empty());
    assert!(bundle["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w.as_str().unwrap().contains("INCOMPLETE")));
    assert_eq!(report(fixture.export(), false)["reused"], true);
    assert!(!fixture.marker.exists());
}

#[test]
fn foreign_files_and_special_artifacts_are_never_overwritten() {
    let fixture = Fixture::new(false);
    fs::create_dir_all(fixture.slot()).unwrap();
    let foreign = fixture.slot().join("notes.txt");
    fs::write(&foreign, "user-owned").unwrap();
    let saved = artifacts(&fixture.catalog);
    fixture.reject();
    assert_eq!(saved, artifacts(&fixture.catalog));
    fs::remove_file(foreign).unwrap();
    report(fixture.export(), true);
    let saved = artifacts(&fixture.catalog);
    let fifo = fixture.slot().join("pipe");
    assert!(std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    fixture.reject();
    fs::remove_file(fifo).unwrap();
    assert_eq!(saved, artifacts(&fixture.catalog));
    let foreign = fixture.catalog.join("views/user-notes.txt");
    fs::write(&foreign, "preserve").unwrap();
    let saved = artifacts(&fixture.catalog);
    fixture.reject();
    assert_eq!(saved, artifacts(&fixture.catalog));
}

#[test]
fn symlink_tampering_fails_without_touching_targets_or_other_artifacts() {
    for name in ["bundle.json", "receipt.json"] {
        let fixture = Fixture::new(false);
        report(fixture.export(), true);
        let path = fixture.slot().join(name);
        let external = fixture.home.join("external");
        fs::rename(&path, &external).unwrap();
        let original = fs::read(&external).unwrap();
        symlink(&external, &path).unwrap();
        fixture.reject();
        assert!(fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(original, fs::read(&external).unwrap());
    }
    for relative in ["views", "views/explorer"] {
        let fixture = Fixture::new(false);
        let external = fixture.home.join("external-directory");
        fs::create_dir(&external).unwrap();
        fs::remove_dir_all(fixture.catalog.join(relative)).unwrap();
        symlink(&external, fixture.catalog.join(relative)).unwrap();
        fixture.reject();
        assert_eq!(fs::read_dir(external).unwrap().count(), 0);
    }
}

#[test]
fn strict_receipt_and_rehashed_bundle_tampering_fail_closed() {
    for mutation in ["unknown", "duplicate", "policy", "hash", "rehashed-bundle"] {
        let fixture = Fixture::new(false);
        report(fixture.export(), true);
        let receipt_path = fixture.slot().join("receipt.json");
        let mut receipt = read_json(&receipt_path);
        match mutation {
            "unknown" => receipt["extra"] = json!(true),
            "policy" => receipt["exporterVersion"] = json!("foreign"),
            "hash" => receipt["bundleSha256"] = json!("0".repeat(64)),
            "rehashed-bundle" => {
                let path = fixture.slot().join("bundle.json");
                let mut bundle = read_json(&path);
                bundle["coverage"]["classes"] = json!(999);
                let bytes = serde_json::to_vec(&bundle).unwrap();
                receipt["bundleSha256"] = json!(hash(&bytes));
                fs::write(path, bytes).unwrap();
            }
            "duplicate" => {}
            _ => unreachable!(),
        }
        let bytes = if mutation == "duplicate" {
            let encoded = serde_json::to_string(&receipt).unwrap();
            format!("{{\"exporterVersion\":\"explorer-1\",{}", &encoded[1..]).into_bytes()
        } else {
            serde_json::to_vec(&receipt).unwrap()
        };
        fs::write(receipt_path, bytes).unwrap();
        let saved = artifacts(&fixture.catalog);
        fixture.reject();
        assert_eq!(saved, artifacts(&fixture.catalog));
        assert!(!fixture
            .cli()
            .arg("explore")
            .arg("--list")
            .arg(&fixture.catalog)
            .output()
            .unwrap()
            .status
            .success());
    }
}

#[test]
fn original_catalog_and_evidence_bytes_are_bound_not_just_snapshot_id() {
    for (name, field) in [
        ("catalog.json", "catalogSha256"),
        ("evidence.json", "evidenceSha256"),
    ] {
        let fixture = Fixture::new(false);
        report(fixture.export(), true);
        // Keep identical parsed data and snapshot, but validly re-receipt the
        // original artifact. The existing explorer slot must now be rejected.
        let path = fixture.catalog.join(name);
        let mut bytes = fs::read(&path).unwrap();
        bytes.push(b'\n');
        fs::write(&path, &bytes).unwrap();
        let receipt_path = fixture.catalog.join("receipt.json");
        let mut receipt = read_json(&receipt_path);
        receipt[field] = json!(hash(&bytes));
        fs::write(receipt_path, serde_json::to_vec(&receipt).unwrap()).unwrap();
        let saved = artifacts(&fixture.catalog);
        fixture.reject();
        assert_eq!(saved, artifacts(&fixture.catalog));
    }
}

#[test]
fn catalog_lock_blocks_export_without_replacing_any_artifacts() {
    let fixture = Fixture::new(false);
    report(fixture.export(), true);
    let saved = artifacts(&fixture.catalog);
    let name = fixture.catalog.file_name().unwrap().to_str().unwrap();
    let lock = fixture
        .catalog
        .parent()
        .unwrap()
        .join(format!(".{name}.lock"));
    fs::write(&lock, "external writer").unwrap();
    fixture.reject();
    assert_eq!(fs::read_to_string(&lock).unwrap(), "external writer");
    assert_eq!(saved, artifacts(&fixture.catalog));
    fs::remove_file(lock).unwrap();
}
