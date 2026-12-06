//! Executable bridge contract, using a Python mock instead of Djinn/provider/network.
#![cfg(unix)]
mod pipeline;
use pipeline::*;
use serde_json::json;
use std::fs;

#[test]
fn executable_bridge_delivers_exact_normalized_packet_and_strict_response_schema() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    success(&f.interpret(&saved).output().unwrap());
    let calls = f.calls();
    assert_eq!(calls.len(), 1);
    let request = &calls[0]["request"];
    let packet = f.packet();
    let baseline = fs::read(f.out.join("baseline.json")).unwrap();
    assert_eq!(request["protocolVersion"], "agent-execution.v1");
    assert_eq!(request["model"], "offline-model");
    assert_eq!(request["timeoutMs"], 270000);
    assert_eq!(request["input"], packet);
    assert_eq!(packet["baselineSha256"], hash(&baseline));
    assert_eq!(request["responseSchema"]["additionalProperties"], false);
    assert_eq!(
        request["responseSchema"]["properties"]["schemaVersion"]["const"],
        "ideomancer.interpretation.v1"
    );
    assert_eq!(
        request["responseSchema"]["properties"]["baselineSha256"]["const"],
        packet["baselineSha256"]
    );
    assert_eq!(packet["coverage"]["complete"], true);
    assert_eq!(
        packet["coverage"]["entityCount"],
        packet["entities"].as_array().unwrap().len()
    );
    assert_eq!(
        packet["coverage"]["groupCount"],
        packet["groups"].as_array().unwrap().len()
    );
    assert!(packet.get("facts").is_none());
    assert!(packet.get("files").is_none());
    let text = serde_json::to_string(request).unwrap();
    assert!(!text.contains("private-source-needle"));
    assert!(!text.contains("Path("));
    for citation in packet["evidence"].as_array().unwrap() {
        assert_eq!(citation.as_object().unwrap().len(), 2);
        assert!(citation["factId"].is_string());
        assert!(citation["source"].is_null() || citation["source"].is_object());
    }
    let state = read_json(&f.out.join("state.json"));
    let child = f.batch_state();
    assert_eq!(
        child["packetSha256"],
        hash(&fs::read(f.first_batch().join("packet.json")).unwrap())
    );
    assert_eq!(state["baselineSha256"], hash(&baseline));
    assert_eq!(state["schemaVersion"], "ideomancer.interpretation-run.v2");
    assert_eq!(
        state["planSha256"],
        hash(&fs::read(f.out.join("plan.json")).unwrap())
    );
    let invocation = json!({"schemaVersion":"ideomancer.interpretation-run.v2", "baselineSha256":state["baselineSha256"],
        "inputSha256":state["inputSha256"], "planSha256":state["planSha256"],
        "policyVersion":f.plan()["policyVersion"],
        "agent":fs::canonicalize(&f.agent).unwrap(), "model":"offline-model",
        "skillSha256":hash(request["instructions"].as_str().unwrap().as_bytes()), "timeoutSeconds":300});
    let invocation_sha = hash(&serde_json::to_vec(&invocation).unwrap());
    assert_eq!(state["invocationSha256"], invocation_sha);
    assert_eq!(
        request["requestId"],
        hash(&serde_json::to_vec(&json!([invocation_sha, child["batchId"], 1])).unwrap())
    );
    for name in [
        "attempt-0001.request.json",
        "attempt-0001.result.json",
        "manifest.json",
    ] {
        assert_eq!(
            child["artifacts"][name],
            hash(&fs::read(f.first_batch().join(name)).unwrap())
        );
    }
    for name in ["manifest.json", "view-model.json"] {
        assert_eq!(
            state["publications"][name],
            json!([hash(&fs::read(f.out.join(name)).unwrap())])
        );
    }
    let document = read_json(&f.out.join("view-model.json"));
    let aggregate = f.aggregate();
    assert_eq!(
        document["interpretation"]["requestSha256"],
        hash(
            &serde_json::to_vec(&json!([{"batchId":child["batchId"],
            "requestSha256":child["artifacts"]["attempt-0001.request.json"]}]))
            .unwrap()
        )
    );
    assert_eq!(
        document["interpretation"]["packetSha256"],
        hash(
            &serde_json::to_vec(&json!([{"batchId":child["batchId"],
            "packetSha256":child["packetSha256"]}]))
            .unwrap()
        )
    );
    assert_eq!(document["interpretation"]["manifest"], aggregate);
    f.safe();
}

#[test]
fn explicit_model_overrides_environment_and_cli_default_is_explicit_in_request() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    success(
        &f.interpret(&saved)
            .env("IDEOMANCER_MODEL", "environment-model")
            .output()
            .unwrap(),
    );
    assert_eq!(f.calls()[0]["request"]["model"], "offline-model");
    let default_out = f.directory.join("default model run");
    success(
        &f.command()
            .arg("interpret")
            .arg(&saved)
            .arg("--out")
            .arg(default_out)
            .arg("--agent")
            .arg(&f.agent)
            .output()
            .unwrap(),
    );
    assert_eq!(f.calls()[1]["request"]["model"], "openai/gpt-6.1-sol");
    let env_out = f.directory.join("environment model run");
    success(
        &f.command()
            .arg("interpret")
            .arg(&saved)
            .arg("--out")
            .arg(env_out)
            .arg("--agent")
            .arg(&f.agent)
            .env("IDEOMANCER_MODEL", "environment-model")
            .output()
            .unwrap(),
    );
    assert_eq!(f.calls()[2]["request"]["model"], "environment-model");
}

#[test]
fn occupied_orphaned_attempts_fail_closed_without_skipping_or_reusing_slots() {
    let f = Fixture::new();
    let saved = Fixture::saved(&f.extract());
    failure(
        &f.interpret(&saved)
            .env("PIPELINE_MODE", "nonzero")
            .output()
            .unwrap(),
    );
    fs::write(
        f.first_batch().join("attempt-0002.request.json"),
        "orphaned request; preserve for reconciliation",
    )
    .unwrap();
    let before = artifacts(&f.out);
    failure(&f.interpret(&saved).output().unwrap());
    assert_eq!(artifacts(&f.out), before);
    assert_eq!(f.calls().len(), 1);
    failure(&f.interpret(&saved).arg("--retry").output().unwrap());
    assert_eq!(artifacts(&f.out), before);
    assert_eq!(f.batch_state()["attempts"], 1);
    assert!(!f.first_batch().join("attempt-0003.request.json").exists());
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn cli_usage_errors_are_distinct_from_preflight_errors_and_saved_agent_failures() {
    let f = Fixture::new();
    let usage = f
        .command()
        .args(["interpret", "missing", "--timeout-seconds", "0"])
        .output()
        .unwrap();
    assert_eq!(usage.status.code(), Some(2));
    assert!(usage.stdout.is_empty());
    let preflight = f
        .interpret(&f.directory.join("missing input"))
        .output()
        .unwrap();
    failure(&preflight);
    assert!(preflight.stdout.is_empty());
    assert!(!preflight.stderr.is_empty());
    assert!(!f.out.exists());
    assert!(f.calls().is_empty());
    let saved = Fixture::saved(&f.extract());
    let attempted = f
        .interpret(&saved)
        .env("PIPELINE_MODE", "failure")
        .output()
        .unwrap();
    failure(&attempted);
    let report: serde_json::Value = serde_json::from_slice(&attempted.stdout).unwrap();
    assert_eq!(report["status"], "failed");
    assert_eq!(report["success"], false);
    assert_eq!(f.batch_state()["attempts"], 1);
    assert_eq!(f.calls().len(), 1);
}
