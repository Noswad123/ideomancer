//! Frozen view-target packets, strict naming manifests and saved proof membership.
#![cfg(unix)]

mod pipeline;
use pipeline::*;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const SECRET: &str = "synthetic-credential-DO-NOT-COPY-7f943";
const RAW_SOURCE: &str = "synthetic-docstring-not-agent-input-98ab";
const MAX_BYTES: usize = 1024 * 1024;

fn rich_fixture() -> Fixture {
    let f = Fixture::new();
    fs::write(f.root.join("dependencies.py"),
        "class Base: pass\nclass Repository:\n    def execute(self): pass\ndef register(cls): return cls\ndef provide(value): return Repository()\n").unwrap();
    for module in 0..4 {
        let mut source = format!(
            "\"\"\"{RAW_SOURCE}\"\"\"\nfrom dependencies import Base, Repository, register, provide\n"
        );
        for scope in 0..3 {
            source.push_str(&format!(
                "\n@register\nclass Service{scope}(Base):\n    def __init__(self, repo: Repository = provide('{SECRET}')):\n        self.repo = repo\n        self.client = provide('{SECRET}')\n    def run(self) -> Repository:\n        local: Repository = self.repo\n        local.execute()\n        return self.repo.execute()\n"
            ));
        }
        fs::write(f.root.join(format!("service_{module}.py")), source).unwrap();
    }
    f
}

fn check_packet(f: &Fixture, saved: &Path) -> Value {
    let full = read_json(&saved.join("evidence.json"));
    assert_eq!(full["complete"], true);
    assert!(full["extractorVersion"]
        .as_str()
        .unwrap()
        .contains("native"));
    let baseline = read_json(&f.out.join("baseline.json"));
    let packet = f.packet();
    let state = f.batch_state();
    assert_eq!(baseline["schemaVersion"], "ideomancer.view-model.v1");
    assert!(baseline["interpretation"].is_null());
    assert_eq!(
        packet["schemaVersion"],
        "ideomancer.interpretation-packet.v2"
    );
    assert_eq!(packet["coverage"]["complete"], true);
    assert_eq!(
        packet["baselineSha256"],
        hash(&fs::read(f.out.join("baseline.json")).unwrap())
    );
    assert_eq!(
        read_json(&f.out.join("state.json"))["baselineSha256"],
        packet["baselineSha256"]
    );
    assert_eq!(
        state["packetSha256"],
        hash(&fs::read(f.first_batch().join("packet.json")).unwrap())
    );
    let entities = packet["entities"].as_array().unwrap();
    let groups = packet["groups"].as_array().unwrap();
    assert!(!entities.is_empty() && entities.len() <= 500 && groups.len() <= 128);
    assert_eq!(packet["coverage"]["entityCount"], entities.len());
    assert_eq!(packet["coverage"]["groupCount"], groups.len());
    assert_eq!(
        packet["deliveredEntityIds"],
        json!(entities.iter().map(|e| &e["entityId"]).collect::<Vec<_>>())
    );
    assert_eq!(
        packet["deliveredGroupIds"],
        json!(groups.iter().map(|g| &g["id"]).collect::<Vec<_>>())
    );
    assert_eq!(
        entities.len(),
        baseline["bundle"]["entities"].as_array().unwrap().len()
    );
    for group in groups {
        let original = baseline["presentation"]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == group["id"])
            .unwrap();
        for key in [
            "id",
            "label",
            "kind",
            "path",
            "scopeLabel",
            "entityIds",
            "evidenceIds",
        ] {
            assert_eq!(group[key], original[key], "invented group metadata: {key}");
        }
        assert!(group["context"].is_object());
    }
    for entity in entities {
        let original = baseline["bundle"]["entities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"] == entity["entityId"])
            .unwrap();
        for key in [
            "kind",
            "name",
            "symbol",
            "role",
            "ownerId",
            "httpMethod",
            "routePath",
        ] {
            assert_eq!(
                entity[key], original[key],
                "invented target metadata: {key}"
            );
        }
    }
    let facts: BTreeSet<_> = full["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fact| fact["id"].as_str().unwrap())
        .collect();
    let mut delivered = BTreeSet::new();
    for citation in packet["evidence"].as_array().unwrap() {
        assert_eq!(citation.as_object().unwrap().len(), 2);
        let id = citation["factId"].as_str().unwrap();
        assert!(facts.contains(id) && delivered.insert(id));
        assert!(citation.get("source").is_some());
        if !citation["source"].is_null() {
            assert_eq!(citation["source"]["factId"], id);
            let fact = full["facts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|fact| fact["id"] == id)
                .unwrap();
            assert_eq!(citation["source"]["path"], fact["path"]);
            assert_eq!(citation["source"]["line"], fact["line"]);
        }
    }
    for target in entities.iter().chain(groups) {
        for id in target["evidenceIds"].as_array().unwrap() {
            assert!(delivered.contains(id.as_str().unwrap()));
        }
    }
    assert!(serde_json::to_vec(&packet).unwrap().len() <= MAX_BYTES);
    assert!(
        packet.get("facts").is_none(),
        "whole evidence records were delivered"
    );
    for value in [&full, &baseline, &packet] {
        let text = value.to_string();
        assert!(!text.contains(SECRET) && !text.contains(RAW_SOURCE));
        assert!(!text.contains("private-source-needle"));
    }
    packet
}

#[test]
fn native_extraction_saves_complete_redacted_facts_without_an_agent_or_rewrites() {
    let f = rich_fixture();
    fs::remove_file(&f.agent).unwrap();
    let source = artifacts(&f.root);
    let report = f.extract();
    let saved = Fixture::saved(&report);
    let evidence = read_json(&saved.join("evidence.json"));
    assert_eq!(evidence["complete"], true);
    let facts = evidence["facts"].as_array().unwrap();
    for kind in [
        "base",
        "decorator",
        "parameter_annotation",
        "parameter_default",
        "return_annotation",
        "binding",
        "call",
    ] {
        assert!(
            facts.iter().any(|fact| fact["kind"] == kind),
            "missing {kind}"
        );
    }
    assert!(facts.iter().any(|fact| fact["kind"] == "binding"
        && serde_json::from_str::<Value>(fact["value"].as_str().unwrap()).unwrap()
            == json!({"target":"self.client","source":"provide(<literal>)"})));
    let text = evidence.to_string();
    assert!(!text.contains(SECRET) && !text.contains(RAW_SOURCE));
    let before = artifacts(&saved);
    let repeated = f.extract();
    assert_eq!(repeated["catalogDirectory"], report["catalogDirectory"]);
    assert_eq!(artifacts(&saved), before);
    assert_eq!(artifacts(&f.root), source);
    assert!(f.calls().is_empty() && !f.out.exists());
    f.safe();
}

#[test]
fn naming_manifest_uses_exact_frozen_packet_targets_and_citations_without_rescanning() {
    let f = rich_fixture();
    let saved = Fixture::saved(&f.extract());
    let extraction = artifacts(&saved);
    fs::remove_dir_all(&f.root).unwrap();
    let report = success(&f.interpret(&saved).output().unwrap());
    assert_eq!(report["status"], "draft");
    let packet = check_packet(&f, &saved);
    let calls = f.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["request"]["input"], packet);
    assert!(calls[0]["request"]["instructions"]
        .as_str()
        .unwrap()
        .contains("untrusted"));
    let manifests = f.manifests();
    let manifest = &manifests[0];
    assert_eq!(manifest["schemaVersion"], "ideomancer.interpretation.v1");
    assert_eq!(manifest["baselineSha256"], packet["baselineSha256"]);
    for (overrides, targets, key) in [
        ("entityOverrides", "deliveredEntityIds", "entityId"),
        ("groupOverrides", "deliveredGroupIds", "groupId"),
    ] {
        for item in manifest[overrides].as_array().unwrap() {
            assert!(packet[targets].as_array().unwrap().contains(&item[key]));
            for id in item["evidenceIds"].as_array().unwrap() {
                assert!(packet["evidence"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|e| e["factId"] == *id));
            }
        }
    }
    let baseline = read_json(&f.out.join("baseline.json"));
    let view = read_json(&f.out.join("view-model.json"));
    assert_eq!(
        view["bundle"], baseline["bundle"],
        "naming rewrote structural proofs"
    );
    assert_eq!(view["input"], baseline["input"]);
    assert_eq!(view["interpretation"]["manifest"], f.aggregate());
    for name in ["proposal.json", "architecture.json", "diagram.mmd"] {
        assert!(!f.out.join(name).exists());
    }
    let before = artifacts(&f.out);
    assert_eq!(success(&f.interpret(&saved).output().unwrap()), report);
    assert_eq!(artifacts(&f.out), before);
    assert_eq!(artifacts(&saved), extraction);
    assert_eq!(f.calls().len(), 1);
    f.safe();
}

#[test]
fn inventory_only_citations_are_not_proof_of_delivery() {
    let f = rich_fixture();
    let saved = Fixture::saved(&f.extract());
    success(&f.interpret(&saved).output().unwrap());
    let packet = check_packet(&f, &saved);
    let full = read_json(&saved.join("evidence.json"));
    let omitted = full["facts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|fact| {
            !packet["evidence"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["factId"] == fact["id"])
        })
        .expect("fixture must have a real inventory-only fact");
    let rejected = f.directory.join("foreign citation run");
    let output = f
        .command()
        .arg("interpret")
        .arg(&saved)
        .arg("--out")
        .arg(&rejected)
        .arg("--agent")
        .arg(&f.agent)
        .args(["--model", "offline-model"])
        .env("PIPELINE_MODE", "inventory_citation")
        .env("PIPELINE_FOREIGN_CITATION", omitted["id"].as_str().unwrap())
        .output()
        .unwrap();
    failure(&output);
    assert_eq!(
        read_json(&rejected.join("manifest.json"))["coverage"]["failedBatchCount"],
        1
    );
    assert!(!rejected.join("view-model.json").exists());
    assert_eq!(f.calls().len(), 2);
    assert_eq!(f.calls()[1]["request"]["input"], packet);
    f.safe();
}

#[test]
fn valid_json_packet_baseline_and_receipt_tampering_never_dispatches_or_repairs() {
    for name in [
        "packet.json",
        "baseline.json",
        "attempt-0001.request.json",
        "manifest.json",
    ] {
        let f = rich_fixture();
        let saved = Fixture::saved(&f.extract());
        success(&f.interpret(&saved).output().unwrap());
        let state = fs::read(f.out.join("state.json")).unwrap();
        let path = if name == "packet.json" || name.starts_with("attempt-") {
            f.first_batch().join(name)
        } else {
            f.out.join(name)
        };
        let mut value = read_json(&path);
        value["tampered"] = json!(true);
        write_json(&path, &value);
        let before = artifacts(&f.out);
        failure(&f.interpret(&saved).arg("--retry").output().unwrap());
        assert_eq!(artifacts(&f.out), before, "repaired {name}");
        assert_eq!(fs::read(f.out.join("state.json")).unwrap(), state);
        assert_eq!(f.calls().len(), 1);
        f.safe();
    }
}

#[test]
fn aggregate_target_and_byte_inventory_is_partitioned_without_mutating_saved_facts() {
    for byte_limit in [false, true] {
        let f = Fixture::new();
        let mut source = String::new();
        for index in 0..if byte_limit { 180 } else { 501 } {
            let padding = if byte_limit {
                "x".repeat(3000)
            } else {
                String::new()
            };
            let declaration = format!("class Dto{index:04}{padding}: pass\n");
            if byte_limit {
                // Keep each parsed file small: this case targets the delivered
                // packet byte cap, not the native per-file lexer work quota.
                fs::write(f.root.join(format!("oversized_{index:04}.py")), declaration).unwrap();
            } else {
                source.push_str(&declaration);
            }
        }
        if !byte_limit {
            fs::write(f.root.join("oversized.py"), source).unwrap();
        }
        let saved = Fixture::saved(&f.extract());
        let evidence = read_json(&saved.join("evidence.json"));
        assert_eq!(evidence["complete"], true);
        assert_eq!(
            evidence["facts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|fact| fact["kind"] == "class"
                    && fact["path"]
                        .as_str()
                        .is_some_and(|path| path.starts_with("oversized")))
                .count(),
            if byte_limit { 180 } else { 501 }
        );
        let before = artifacts(&saved);
        let report = success(
            &f.interpret(&saved)
                .args(["--max-batches", "256"])
                .output()
                .unwrap(),
        );
        assert_eq!(report["coverage"]["complete"], true);
        assert!(f.batch_dirs().len() > 1);
        for dir in f.batch_dirs() {
            let bytes = fs::read(dir.join("packet.json")).unwrap();
            assert!(bytes.len() <= MAX_BYTES);
            let packet: Value = serde_json::from_slice(&bytes).unwrap();
            assert!(packet["entities"].as_array().unwrap().len() <= 500);
            assert!(packet["groups"].as_array().unwrap().len() <= 128);
        }
        assert_eq!(artifacts(&saved), before);
        f.safe();
    }
}

#[test]
fn existing_operator_output_is_never_overwritten_by_packet_preparation() {
    let f = rich_fixture();
    let saved = Fixture::saved(&f.extract());
    fs::create_dir(&f.out).unwrap();
    fs::write(f.out.join("notes.txt"), "human-owned output\n").unwrap();
    let before = artifacts(&f.out);
    failure(&f.interpret(&saved).output().unwrap());
    assert_eq!(artifacts(&f.out), before);
    assert!(f.calls().is_empty());
    f.safe();
}

#[test]
fn excessive_groups_are_batched_and_member_context_is_explicitly_abbreviated() {
    for groups in [false, true] {
        let f = Fixture::new();
        if groups {
            for index in 0..180 {
                fs::write(f.root.join(format!("route_{index:03}.py")),
                    "from fastapi import APIRouter\nrouter = APIRouter()\n@router.get('/synthetic')\ndef handler(): pass\n").unwrap();
            }
        } else {
            let mut source = String::from("class ManyMembers:\n");
            for index in 0..128 {
                source.push_str(&format!("    def method_{index:03}(self): pass\n"));
            }
            fs::write(f.root.join("members.py"), source).unwrap();
        }
        let saved = Fixture::saved(&f.extract());
        let before = artifacts(&saved);
        let report = success(
            &f.interpret(&saved)
                .args(["--max-batches", "256"])
                .output()
                .unwrap(),
        );
        assert_eq!(report["coverage"]["complete"], true);
        if groups {
            assert!(report["coverage"]["totalGroupCount"].as_u64().unwrap() > 128);
        } else {
            let packets: Vec<_> = f
                .batch_dirs()
                .iter()
                .map(|dir| read_json(&dir.join("packet.json")))
                .collect();
            let entity = packets
                .iter()
                .flat_map(|packet| packet["entities"].as_array().unwrap())
                .find(|entity| entity["name"] == "ManyMembers")
                .unwrap();
            assert_eq!(entity["context"]["totalMemberCount"], 128);
            assert_eq!(entity["context"]["deliveredMemberCount"], 127);
            assert_eq!(entity["context"]["omittedMemberCount"], 1);
            assert_eq!(entity["context"]["membersComplete"], false);
        }
        assert_eq!(artifacts(&saved), before);
        f.safe();
    }
}
