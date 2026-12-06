//! Retired agent-focus intents now belong to bounded saved static views and packet limits.
#![cfg(unix)]
mod pipeline;
use pipeline::*;
use std::fs;
use std::path::Path;

#[test]
fn network_and_services_are_saved_only_bounded_views_not_agent_focus_modes() {
    let f = Fixture::new();
    fs::write(f.root.join("service.py"),
        "import requests\ndef entry():\n    helper()\n    requests.get('https://invalid.example/items')\n    unknown_client.send()\ndef helper():\n    return 42\n").unwrap();
    let saved = Fixture::saved(&f.extract());
    let evidence = fs::read(saved.join("evidence.json")).unwrap();
    let catalog = fs::read(saved.join("catalog.json")).unwrap();
    fs::remove_dir_all(&f.root).unwrap();
    for view in ["network", "services"] {
        let run = || {
            f.command()
                .arg("explore")
                .arg(&saved)
                .args([
                    "--entry",
                    "service.entry",
                    "--view",
                    view,
                    "--context-facts",
                    "40",
                    "--no-render",
                ])
                .env("IDEOMANCER_AGENT", &f.agent)
                .env("IDEOMANCER_PYTHON", f.directory.join("missing helper"))
                .output()
                .unwrap()
        };
        let report = success(&run());
        let legend = read_json(Path::new(report["legend"].as_str().unwrap()));
        assert!(legend["retainedFactCount"].as_u64().unwrap() <= 40);
        assert!(legend["boundaries"].is_array());
        assert!(legend["calls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|call| call["classification"] == "UNKNOWN unresolved destination"));
        let mermaid = fs::read_to_string(report["mermaid"].as_str().unwrap()).unwrap();
        assert!(mermaid.contains("requests"));
        if view == "network" {
            assert!(!mermaid.contains("unknown_client"));
        }
        let directory = Path::new(report["viewDirectory"].as_str().unwrap());
        let before = artifacts(directory);
        assert_eq!(success(&run()), report);
        assert_eq!(artifacts(directory), before);
    }
    assert_eq!(fs::read(saved.join("evidence.json")).unwrap(), evidence);
    assert_eq!(fs::read(saved.join("catalog.json")).unwrap(), catalog);
    assert!(f.calls().is_empty());
    f.safe();
}

#[test]
fn interpretation_batches_oversized_inventory_instead_of_silently_selecting_focus() {
    let f = Fixture::new();
    let mut source = String::new();
    for n in 0..501 {
        source.push_str(&format!("def function_{n}():\n    return {n}\n"));
    }
    fs::write(f.root.join("bulk.py"), source).unwrap();
    let saved = Fixture::saved(&f.extract());
    let before = artifacts(&saved);
    let report = success(&f.interpret(&saved).output().unwrap());
    assert_eq!(report["coverage"]["complete"], true);
    assert!(report["coverage"]["totalEntityCount"].as_u64().unwrap() > 500);
    assert!(f.batch_dirs().len() > 1);
    assert_eq!(artifacts(&saved), before);
    assert_eq!(f.calls().len(), f.batch_dirs().len());
}

#[test]
fn interpretation_reports_member_omissions_instead_of_silently_truncating_context() {
    let f = Fixture::new();
    let mut source = String::from("class Large:\n");
    for n in 0..129 {
        source.push_str(&format!("    def member_{n}(self):\n        return {n}\n"));
    }
    fs::write(f.root.join("large.py"), source).unwrap();
    let saved = Fixture::saved(&f.extract());
    success(&f.interpret(&saved).output().unwrap());
    let packet = f.packet();
    let entity = packet["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entity| entity["name"] == "Large")
        .unwrap();
    assert_eq!(entity["context"]["totalMemberCount"], 129);
    assert_eq!(entity["context"]["deliveredMemberCount"], 127);
    assert_eq!(entity["context"]["omittedMemberCount"], 2);
    assert_eq!(packet["coverage"]["complete"], false);
    f.safe();
}

#[test]
fn focus_and_combined_orchestration_flags_are_usage_errors_on_new_boundaries() {
    let f = Fixture::new();
    for (verb, flags) in [
        ("extract", vec!["--focus", "app.endpoint"]),
        ("extract", vec!["--extract-only"]),
        ("extract", vec!["--agent", "forbidden"]),
        ("interpret", vec!["--focus-hops", "2"]),
        ("interpret", vec!["--focus-facts", "80"]),
        ("interpret", vec!["--python-backend", "native"]),
        ("explore", vec!["--agent", "forbidden"]),
        ("explore", vec!["--retry"]),
        ("explore", vec!["--extract-only"]),
    ] {
        let output = f
            .command()
            .arg(verb)
            .arg(&f.root)
            .args(&flags)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{verb} {flags:?}: {output:?}"
        );
        assert!(output.stdout.is_empty());
    }
    assert!(f.calls().is_empty());
    assert!(!f.out.exists());
}

#[test]
fn ambiguous_or_missing_saved_entries_fail_locally_without_agent_or_rescan() {
    let f = Fixture::new();
    fs::write(f.root.join("other.py"), "def endpoint():\n    pass\n").unwrap();
    let saved = Fixture::saved(&f.extract());
    fs::remove_dir_all(&f.root).unwrap();
    let before = artifacts(&saved);
    for entry in ["missing", "endpoint"] {
        let output = f
            .command()
            .arg("explore")
            .arg(&saved)
            .args(["--entry", entry, "--view", "services", "--no-render"])
            .output()
            .unwrap();
        failure(&output);
        assert!(output.stdout.is_empty());
    }
    assert_eq!(artifacts(&saved), before);
    assert!(f.calls().is_empty());
}

#[test]
fn legacy_skill_is_a_review_utility_not_the_new_interpretation_protocol() {
    let output = cli().arg("skill").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        include_bytes!("../skills/architecture-interpretation/SKILL.md")
    );
    let focused = cli().args(["skill", "--focus"]).output().unwrap();
    assert!(focused.status.success());
    assert!(String::from_utf8(focused.stdout)
        .unwrap()
        .contains(include_str!(
            "../skills/architecture-interpretation/SKILL.md"
        )));
}
