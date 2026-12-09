//! Former combined-analysis intents, now explicit extraction/interpretation boundaries.
#![cfg(unix)]
mod pipeline;
use pipeline::*;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn extract_freezes_a_baseline_without_agent_helper_renderer_or_target_execution() {
    let f = Fixture::new();
    let source = artifacts(&f.root);
    let report = success(
        &f.extract_command()
            .env("IDEOMANCER_AGENT", &f.agent)
            .env("IDEOMANCER_MMDC", &f.agent)
            .output()
            .unwrap(),
    );
    let saved = Fixture::saved(&report);
    assert_eq!(report["complete"], true);
    assert!(report["page"].is_object());
    let model = read_json(Path::new(report["viewModel"].as_str().unwrap()));
    assert_eq!(model["schemaVersion"], "ideomancer.view-model.v4");
    assert_eq!(model["relationshipObservations"], serde_json::json!([]));
    assert!(model["interpretation"].is_null());
    assert_eq!(model["input"]["snapshotId"], report["snapshotId"]);
    assert!(Path::new(report["viewReceipt"].as_str().unwrap()).is_file());
    assert!(read_json(&saved.join("evidence.json"))
        .get("pythonVersion")
        .is_none());
    assert_eq!(artifacts(&f.root), source);
    let before = artifacts(&saved);
    assert_eq!(f.extract(), report);
    assert_eq!(artifacts(&saved), before);
    assert!(f.calls().is_empty());
    f.safe();
}

#[test]
fn saved_source_can_change_or_be_deleted_before_interpretation_and_export() {
    let f = Fixture::new();
    let extracted = f.extract();
    let saved = Fixture::saved(&extracted);
    let facts = artifacts(&saved);
    fs::write(
        f.root.join("app.py"),
        "raise RuntimeError('changed live source')\n",
    )
    .unwrap();
    fs::remove_dir_all(&f.root).unwrap();
    let ready = success(&f.interpret(&saved).output().unwrap());
    assert_eq!(ready["directory"], f.out.to_str().unwrap());
    assert_eq!(
        ready["viewModel"],
        f.out.join("view-model.json").to_str().unwrap()
    );
    assert_eq!(ready["status"], "draft");
    assert_eq!(ready["success"], true);
    assert_eq!(ready["complete"], true);
    let baseline = read_json(&f.out.join("baseline.json"));
    let interpreted = read_json(&f.out.join("view-model.json"));
    assert_eq!(baseline["bundle"], interpreted["bundle"]);
    assert_eq!(baseline["input"], interpreted["input"]);
    assert_eq!(interpreted["interpretation"]["status"], "draft");
    assert_eq!(
        read_json(&f.out.join("state.json"))["schemaVersion"],
        "ideomancer.interpretation-run.v2"
    );
    assert!(!f.out.join("architecture.json").exists());
    assert!(!f.out.join("proposal.json").exists());
    let exported = success(&f.export(&f.out.join("view-model.json")).output().unwrap());
    assert_eq!(exported["schemaVersion"], "ideomancer.view-export.v1");
    assert!(exported["catalogDirectory"].is_null());
    assert_eq!(artifacts(&saved), facts);
    let draft = artifacts(&f.out);
    assert_eq!(success(&f.interpret(&saved).output().unwrap()), ready);
    assert_eq!(artifacts(&f.out), draft);
    assert_eq!(f.calls().len(), 1);
    f.safe();
}

#[test]
fn portable_baseline_is_valid_input_but_interpreted_input_is_not_a_new_baseline() {
    let f = Fixture::new();
    let report = f.extract();
    let portable = f.directory.join("portable.json");
    fs::copy(report["viewModel"].as_str().unwrap(), &portable).unwrap();
    fs::remove_dir_all(Fixture::saved(&report)).unwrap();
    fs::remove_dir_all(&f.root).unwrap();
    success(&f.interpret(&portable).output().unwrap());
    let before = artifacts(&f.out);
    let denied = f
        .command()
        .arg("interpret")
        .arg(f.out.join("view-model.json"))
        .arg("--out")
        .arg(f.directory.join("another run"))
        .arg("--agent")
        .arg(&f.agent)
        .output()
        .unwrap();
    failure(&denied);
    assert!(denied.stdout.is_empty());
    assert_eq!(artifacts(&f.out), before);
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn incomplete_saved_input_preserves_source_failure_but_admits_available_targets() {
    for syntax_error in [false, true] {
        let f = Fixture::new();
        if syntax_error {
            fs::write(f.root.join("broken.py"), "def broken(:\n").unwrap();
        } else {
            symlink(f.root.join("app.py"), f.root.join("linked.py")).unwrap();
        }
        let output = f.extract_command().output().unwrap();
        failure(&output);
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["complete"], false);
        let saved = Fixture::saved(&report);
        assert_eq!(read_json(&saved.join("evidence.json"))["complete"], false);
        fs::remove_dir_all(&f.root).unwrap();
        let before = artifacts(&saved);
        let interpreted = success(&f.interpret(&saved).output().unwrap());
        assert_eq!(interpreted["complete"], false);
        assert_eq!(interpreted["coverage"]["sourceComplete"], false);
        assert_eq!(interpreted["coverage"]["complete"], true);
        let baseline = read_json(&f.out.join("baseline.json"));
        let view = read_json(&f.out.join("view-model.json"));
        assert_eq!(view["bundle"], baseline["bundle"]);
        assert_eq!(view["bundle"]["complete"], false);
        assert_eq!(f.packet()["coverage"]["sourceComplete"], false);
        assert!(!f.manifests()[0]["entityOverrides"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(artifacts(&saved), before);
        assert_eq!(f.calls().len(), 1);
        f.safe();
    }
}

#[test]
fn output_collisions_and_symlink_ancestors_preserve_operator_files() {
    for mode in ["foreign", "symlink", "nested"] {
        let f = Fixture::new();
        let saved = Fixture::saved(&f.extract());
        let protected = f.directory.join("operator");
        fs::create_dir(&protected).unwrap();
        fs::write(protected.join("notes.txt"), "retain me").unwrap();
        let out = match mode {
            "foreign" => protected.clone(),
            "symlink" => {
                symlink(&protected, &f.out).unwrap();
                f.out.join("child")
            }
            _ => saved.join("nested interpretation"),
        };
        let before = artifacts(&protected);
        let output = f
            .command()
            .arg("interpret")
            .arg(&saved)
            .arg("--out")
            .arg(out)
            .arg("--agent")
            .arg(&f.agent)
            .output()
            .unwrap();
        failure(&output);
        assert_eq!(artifacts(&protected), before);
        assert!(f.calls().is_empty());
    }
}

#[test]
fn extraction_helper_failure_does_not_fall_back_to_native() {
    let f = Fixture::new();
    let output = f
        .command()
        .arg("extract")
        .arg(&f.root)
        .arg("--out")
        .arg(f.directory.join("helper extraction"))
        .arg("--python")
        .arg(f.directory.join("missing helper"))
        .arg("--json")
        .output()
        .unwrap();
    failure(&output);
    assert!(output.stdout.is_empty());
    assert!(f.calls().is_empty());
    f.safe();
}

#[test]
fn native_extraction_ignores_executable_helper_configuration_not_just_missing_paths() {
    let f = Fixture::new();
    let helper_marker = f.directory.join("HELPER_MUST_NOT_EXECUTE");
    let helper = executable(
        &f.directory,
        "dynamic helper",
        &format!(
            "from pathlib import Path\nPath({}).touch()\nraise RuntimeError('forbidden helper')\n",
            serde_json::to_string(&helper_marker).unwrap(),
        ),
    );
    let report = success(
        &f.command()
            .arg("extract")
            .arg(&f.root)
            .arg("--out")
            .arg(f.directory.join("native output"))
            .args(["--python-backend", "native", "--python"])
            .arg(helper)
            .arg("--json")
            .output()
            .unwrap(),
    );
    assert_eq!(report["complete"], true);
    assert!(!helper_marker.exists());
    assert!(f.calls().is_empty());
    f.safe();
}

#[test]
fn extraction_never_overwrites_foreign_notes_when_live_source_changes() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    fs::write(
        saved.join("notes.txt"),
        "operator notes, not managed evidence",
    )
    .unwrap();
    fs::write(f.root.join("added.py"), "class Added:\n    pass\n").unwrap();
    let before = artifacts(&saved);
    failure(&f.extract_command().output().unwrap());
    assert_eq!(artifacts(&saved), before);
    assert!(f.calls().is_empty());
    f.safe();
}
