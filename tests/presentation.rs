//! Portable view export and standalone manifest presentation/security contracts.
#![cfg(unix)]
mod pipeline;
use pipeline::*;
use serde_json::json;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn verified_export_reuses_bytes_and_mtimes_without_agent_or_live_source() {
    let f = Fixture::new();
    let extracted = f.extract();
    let saved = Fixture::saved(&extracted);
    fs::remove_dir_all(&f.root).unwrap();
    let before = artifacts(&saved);
    let report = success(
        &f.export(&saved)
            .env("IDEOMANCER_AGENT", &f.agent)
            .output()
            .unwrap(),
    );
    assert_eq!(report["schemaVersion"], "ideomancer.view-export.v1");
    assert_eq!(report["catalogDirectory"], extracted["catalogDirectory"]);
    assert_eq!(report["viewModel"], extracted["viewModel"]);
    assert_eq!(report["viewReceipt"], extracted["viewReceipt"]);
    assert_eq!(report["snapshotId"], extracted["snapshotId"]);
    assert_eq!(report["reused"], true);
    for field in ["bundle", "receipt", "viewModel", "viewReceipt"] {
        assert!(Path::new(report[field].as_str().unwrap()).is_file());
    }
    let document = read_json(Path::new(report["viewModel"].as_str().unwrap()));
    let receipt = read_json(Path::new(report["viewReceipt"].as_str().unwrap()));
    assert_eq!(
        receipt["modelSha256"],
        hash(&fs::read(report["viewModel"].as_str().unwrap()).unwrap())
    );
    assert_eq!(document["input"]["bundleSha256"], receipt["bundleSha256"]);
    assert_eq!(success(&f.export(&saved).output().unwrap()), report);
    assert_eq!(artifacts(&saved), before);
    assert!(f.calls().is_empty());
}

#[test]
fn overlay_labels_and_groups_change_only_producer_owned_presentation() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    let label = "<script>alert('x')</script> & original label";
    success(
        &f.interpret(&saved)
            .env("PIPELINE_LABEL", label)
            .output()
            .unwrap(),
    );
    let baseline = read_json(&f.out.join("baseline.json"));
    let view = read_json(&f.out.join("view-model.json"));
    let aggregate = f.aggregate();
    let manifests = f.manifests();
    let manifest = &manifests[0];
    assert_eq!(view["bundle"], baseline["bundle"]);
    assert_eq!(view["input"], baseline["input"]);
    assert_eq!(view["interpretation"]["manifest"], aggregate);
    for item in manifest["entityOverrides"].as_array().unwrap() {
        let row = view["presentation"]["entities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["entityId"] == item["entityId"])
            .unwrap();
        assert_eq!(row["label"], label);
        assert_eq!(row["description"], item["description"]);
    }
    assert!(!manifest["groupOverrides"].as_array().unwrap().is_empty());
    for group in manifest["groupOverrides"].as_array().unwrap() {
        let previous = baseline["presentation"]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == group["groupId"])
            .unwrap();
        let row = view["presentation"]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == group["groupId"])
            .unwrap();
        assert_eq!(row["basis"], "interpreted");
        for key in [
            "id",
            "kind",
            "path",
            "scopeLabel",
            "entityIds",
            "evidenceIds",
        ] {
            assert_eq!(row[key], previous[key], "group {key}");
        }
    }
    let before = artifacts(&f.out);
    success(&f.export(&f.out.join("view-model.json")).output().unwrap());
    assert_eq!(artifacts(&f.out), before);
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn corrupt_missing_foreign_and_symlink_view_artifacts_fail_without_repair() {
    for name in ["model.json", "receipt.json", "notes.txt"] {
        let f = Fixture::new();
        let extracted = f.extract();
        let saved = Fixture::saved(&extracted);
        let slot = Path::new(extracted["viewModel"].as_str().unwrap())
            .parent()
            .unwrap();
        fs::write(slot.join(name), "tampered").unwrap();
        let before = artifacts(&saved);
        failure(&f.export(&saved).output().unwrap());
        assert_eq!(artifacts(&saved), before);
        assert!(f.calls().is_empty());
    }
    let f = Fixture::new();
    let extracted = f.extract();
    let saved = Fixture::saved(&extracted);
    let model = Path::new(extracted["viewModel"].as_str().unwrap());
    let outside = f.directory.join("protected.json");
    fs::copy(model, &outside).unwrap();
    fs::remove_file(model).unwrap();
    failure(&f.export(&saved).output().unwrap());
    symlink(&outside, model).unwrap();
    let bytes = fs::read(&outside).unwrap();
    failure(&f.export(&saved).output().unwrap());
    failure(&f.export(model).output().unwrap());
    assert_eq!(fs::read(&outside).unwrap(), bytes);
}

#[test]
fn portable_documents_reject_missing_nullable_fields_unknown_keys_and_duplicate_keys() {
    let f = Fixture::new();
    let extracted = f.extract();
    let model = read_json(Path::new(extracted["viewModel"].as_str().unwrap()));
    let portable = f.directory.join("invalid-portable.json");
    for mode in ["missing", "unknown", "bundle", "duplicate"] {
        let mut invalid = model.clone();
        match mode {
            "missing" => {
                invalid.as_object_mut().unwrap().remove("interpretation");
            }
            "unknown" => invalid["surprise"] = json!(true),
            "bundle" => invalid["bundle"]["entities"][0]["name"] = json!("tampered"),
            _ => {}
        }
        let mut text = serde_json::to_string(&invalid).unwrap();
        if mode == "duplicate" {
            text = text.replacen(
                "\"schemaVersion\":",
                "\"schemaVersion\":\"foreign\",\"schemaVersion\":",
                1,
            );
        }
        fs::write(&portable, text).unwrap();
        let before = fs::read(&portable).unwrap();
        let output = f.export(&portable).output().unwrap();
        failure(&output);
        assert!(output.stdout.is_empty());
        failure(&f.interpret(&portable).output().unwrap());
        assert_eq!(fs::read(&portable).unwrap(), before);
        assert!(!f.out.exists());
    }
    assert!(f.calls().is_empty());
}

#[test]
fn standalone_manifest_emit_keeps_untrusted_text_out_of_mermaid_configuration() {
    let f = Fixture::new();
    let manifest = f.directory.join("manual.json");
    let label = "<script>alert('x')</script> & quoted \"label\"\n---\nconfig:\n theme: forest\n---\n%%{init: {'theme': 'dark'}}%%";
    write_json(
        &manifest,
        &json!({"schemaVersion":"0.1.0","id":"manual","name":label,
        "nodes":[{"id":"entry","label":label}],"edges":[]}),
    );
    let output = cli().arg("emit").arg(&manifest).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let mermaid = String::from_utf8(output.stdout).unwrap();
    assert!(mermaid.contains("flowchart"));
    assert!(!mermaid.contains("\nconfig:"));
    assert!(!mermaid.contains("%%{init:"));
    assert!(!mermaid.contains("<script>"));
    assert!(f.calls().is_empty());
}

#[test]
fn saved_static_html_keeps_csp_and_escapes_labels_without_agent() {
    let f = Fixture::new();
    fs::write(f.root.join("unsafe.py"),
        "from fastapi import APIRouter\nrouter = APIRouter()\n@router.get('/<script>alert(1)</script>')\ndef unsafe():\n    pass\n").unwrap();
    let saved = Fixture::saved(&f.extract());
    let report = success(
        &f.command()
            .arg("explore")
            .arg(&saved)
            .args(["--kind", "api", "--no-render"])
            .output()
            .unwrap(),
    );
    let html = fs::read_to_string(report["viewer"].as_str().unwrap()).unwrap();
    assert!(html.contains("default-src 'none'"));
    assert!(html.contains("script-src 'sha256-"));
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(f.calls().is_empty());
    f.safe();
}

#[test]
fn static_renderer_failure_preserves_verified_sources_and_recovers_without_an_agent() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    fs::remove_dir_all(&f.root).unwrap();
    let source = success(
        &f.command()
            .arg("explore")
            .arg(&saved)
            .args(["--kind", "api", "--no-render"])
            .output()
            .unwrap(),
    );
    let directory = Path::new(source["viewDirectory"].as_str().unwrap());
    let before = artifacts(directory);
    let renderer = executable(
        &f.directory,
        "mock renderer ; literal",
        r#"import os, sys
from pathlib import Path
with open(os.environ['RENDER_LOG'], 'a') as log: log.write('call\n')
if os.environ.get('RENDER_FAIL') == '1': sys.exit(9)
args = sys.argv[1:]
assert '-i' in args and '-o' in args
Path(args[args.index('-o')+1]).write_text('<svg xmlns="http://www.w3.org/2000/svg" width="300" height="150"><text>Static view</text></svg>')
"#,
    );
    let render_log = f.directory.join("renderer.log");
    let render = |fail: bool| {
        f.command()
            .arg("explore")
            .arg(&saved)
            .args(["--kind", "api", "--mmdc"])
            .arg(&renderer)
            .env("RENDER_LOG", &render_log)
            .env("RENDER_FAIL", if fail { "1" } else { "0" })
            .output()
            .unwrap()
    };
    failure(&render(true));
    assert_eq!(artifacts(directory), before);
    let rendered = success(&render(false));
    assert!(Path::new(rendered["svg"].as_str().unwrap()).is_file());
    for name in ["diagram.mmd", "legend.json"] {
        assert_eq!(
            fs::read(directory.join(name)).unwrap(),
            before[Path::new(name)].0
        );
    }
    let after = artifacts(directory);
    success(&render(false));
    assert_eq!(artifacts(directory), after);
    assert_eq!(fs::read_to_string(render_log).unwrap().lines().count(), 2);
    assert!(f.calls().is_empty());
    f.safe();
}
