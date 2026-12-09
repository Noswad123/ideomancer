use super::*;
use crate::analysis::{Evidence, Fact, SourceFile};

fn source(id: &str, line: usize) -> Value {
    json!({"factId":id,"path":"app/routes.py","line":line,"endLine":line})
}

fn entity(id: &str, kind: &str, name: &str, owner: Option<&str>, line: usize) -> Value {
    json!({"id":id,"kind":kind,"name":name,"symbol":format!("app.routes.{name}"),
        "source":source(id,line),"role":null,"ownerId":owner,"catalogId":null,"diagramIds":[],
        "members":[],"httpMethod":null,"routePath":null})
}

fn bundle(mut entities: Vec<Value>, relationships: Vec<Value>) -> Value {
    entities.sort_by(|a, b| text(a, "id").cmp(text(b, "id")));
    json!({"schemaVersion":"ideomancer.explorer.v1","exporterVersion":"explorer-1",
        "projectName":"Example","snapshotId":"snapshot","extractorVersion":"synthetic",
        "language":"python","complete":true,"warnings":[],
        "files":[{"path":"app/routes.py","sha256":"a".repeat(64)}],
        "coverage":{"classes":entities.iter().filter(|e|e["kind"]=="class").count(),
            "callables":entities.iter().filter(|e|e["kind"]=="callable").count(),
            "apis":entities.iter().filter(|e|e["kind"]=="api").count(),
            "modules":entities.iter().filter(|e|e["kind"]=="module").count(),"calls":0,
            "relationships":relationships.len(),"diagrams":0},
        "entities":entities,"relationships":relationships,"calls":[],"diagrams":[],"diagnostics":[]})
}

fn document(bundle: Value, receivers: presentation::Receivers) -> Value {
    json!({"schemaVersion":LEGACY_VERSION,"producerVersion":LEGACY_POLICY,
        "input":{"snapshotId":bundle["snapshotId"],"extractorVersion":bundle["extractorVersion"],
            "catalogSha256":"b".repeat(64),"evidenceSha256":"c".repeat(64),"bundleSha256":hash(&encoded(&bundle).unwrap())},
        "presentation":presentation::build(&bundle,&receivers).unwrap(),"bundle":bundle,"interpretation":null})
}

fn endpoint(id: &str, handler: &Value, route: Value) -> Value {
    let mut api = entity(id, "api", text(handler, "name"), None, 1);
    api["source"] = handler["source"].clone();
    api["symbol"] = handler["symbol"].clone();
    api["httpMethod"] = json!("GET");
    api["routePath"] = route;
    api
}

#[test]
fn multibyte_source_paths_keep_the_view_readers_utf8_byte_limit() {
    for extra in [0, 1] {
        let path = format!(
            "{}{}.py",
            format!("{}/", "é".repeat(100)).repeat(20),
            "x".repeat(73 + extra)
        );
        assert_eq!(path.len(), 4096 + extra);
        assert!(path.encode_utf16().count() < 4096);
        let mut data = bundle(vec![entity("C", "class", "C", None, 1)], vec![]);
        data["files"][0]["path"] = json!(path);
        data["entities"][0]["source"]["path"] = data["files"][0]["path"].clone();
        let model = document(data, BTreeMap::new());
        assert_eq!(validate_document(&model).is_ok(), extra == 0);
    }
}

#[test]
fn embedded_metadata_and_identity_limits_count_utf16_units() {
    let at_limit = "\u{1f9ed}".repeat(2048);
    let over_limit = format!("{at_limit}x");
    let mut class = entity(&at_limit, "class", "Example", None, 1);
    class["catalogId"] = json!(at_limit);
    class["diagramIds"] = json!([at_limit]);
    let mut value = bundle(
        vec![class],
        vec![json!({
            "id":at_limit,"sourceId":at_limit,"targetId":at_limit,"kind":"extends","label":"",
            "sources":[source(&at_limit, 1)]
        })],
    );
    value["calls"] =
        json!([{"id":at_limit,"ownerId":at_limit,"expression":"","source":source("call", 2)}]);
    value["diagrams"] =
        json!([{"id":at_limit,"title":"","kind":"class","entityIds":[at_limit],"mermaid":""}]);
    value["coverage"]["calls"] = json!(1);
    value["coverage"]["diagrams"] = json!(1);
    for key in ["projectName", "snapshotId", "extractorVersion"] {
        value[key] = json!(at_limit);
    }
    validation::bundle(&value).unwrap();
    for key in ["projectName", "snapshotId", "extractorVersion"] {
        let mut changed = value.clone();
        changed[key] = json!(over_limit);
        assert!(
            validation::bundle(&changed)
                .unwrap_err()
                .contains("4096 UTF-16 units"),
            "{key}"
        );
        changed[key] = json!("");
        assert!(validation::bundle(&changed).is_err(), "empty {key}");
    }
    for key in ["entities", "calls", "relationships", "diagrams"] {
        let mut changed = value.clone();
        changed[key][0]["id"] = json!(over_limit);
        assert!(
            validation::bundle(&changed)
                .unwrap_err()
                .contains("4096 UTF-16 units"),
            "{key} ID"
        );
    }
    for key in ["catalogId", "ownerId"] {
        let mut changed = value.clone();
        changed["entities"][0][key] = json!(over_limit);
        assert!(
            validation::bundle(&changed)
                .unwrap_err()
                .contains("4096 UTF-16 units"),
            "{key}"
        );
    }
    for key in ["sourceId", "targetId"] {
        let mut changed = value.clone();
        changed["relationships"][0][key] = json!(over_limit);
        assert!(
            validation::bundle(&changed)
                .unwrap_err()
                .contains("4096 UTF-16 units"),
            "{key}"
        );
    }
    let mut changed = value.clone();
    changed["entities"][0]["source"]["factId"] = json!(over_limit);
    assert!(validation::bundle(&changed)
        .unwrap_err()
        .contains("4096 UTF-16 units"));
    let mut changed = value.clone();
    changed["entities"][0]["diagramIds"] = json!([over_limit]);
    assert!(validation::bundle(&changed)
        .unwrap_err()
        .contains("4096 UTF-16 units"));
    let mut changed = value;
    changed["diagrams"][0]["entityIds"] = json!([over_limit]);
    assert!(validation::bundle(&changed)
        .unwrap_err()
        .contains("4096 UTF-16 units"));
    let mut oversized = bundle(vec![entity("fn", "callable", "run", None, 1)], vec![]);
    oversized["projectName"] = json!(over_limit);
    let portable = document(oversized, BTreeMap::new());
    assert!(validate_document(&portable)
        .unwrap_err()
        .contains("4096 UTF-16 units"));
}

#[test]
fn embedded_array_limits_match_the_browser_reader() {
    let mut value = bundle(vec![], vec![]);
    value["warnings"] = json!(vec![""; 100_000]);
    validation::bundle(&value).unwrap();
    value["warnings"].as_array_mut().unwrap().push(json!(""));
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("100000 items"));
    value["warnings"] = json!([]);
    for key in [
        "files",
        "entities",
        "calls",
        "relationships",
        "diagnostics",
        "diagrams",
    ] {
        let max = if key == "diagrams" { 128 } else { 100_000 };
        value[key] = json!(vec![Value::Null; max + 1]);
        let expected = format!("{max} items");
        assert!(
            validation::bundle(&value)
                .unwrap_err()
                .contains(expected.as_str()),
            "{key}"
        );
        value[key] = json!([]);
    }
}

#[test]
fn embedded_member_limits_apply_per_entity_and_in_aggregate() {
    let mut value = bundle(
        vec![
            entity("a", "class", "A", None, 1),
            entity("b", "class", "B", None, 2),
        ],
        vec![],
    );
    let member = json!({"name":"","kind":"field","signature":"","source":null});
    for class in value["entities"].as_array_mut().unwrap() {
        class["members"] = json!(vec![member.clone(); 50_000]);
    }
    validation::bundle(&value).unwrap();
    value["entities"][1]["members"]
        .as_array_mut()
        .unwrap()
        .push(member.clone());
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("total members exceed 100000"));
    value["entities"][1]["members"] = json!([]);
    value["entities"][0]["members"] = json!(vec![member.clone(); 100_000]);
    validation::bundle(&value).unwrap();
    value["entities"][0]["members"]
        .as_array_mut()
        .unwrap()
        .push(member);
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("100000 items"));
}

#[test]
fn embedded_nested_references_codes_and_source_ranges_are_bounded() {
    let mut value = bundle(vec![entity("class", "class", "Example", None, 1)], vec![]);
    let diagram =
        |id: String| json!({"id":id,"title":"","kind":"class","entityIds":["class"],"mermaid":""});
    value["diagrams"] = json!((0..128)
        .map(|i| diagram(format!("diagram-{i}")))
        .collect::<Vec<_>>());
    value["entities"][0]["diagramIds"] =
        json!((0..128).map(|i| format!("diagram-{i}")).collect::<Vec<_>>());
    value["coverage"]["diagrams"] = json!(128);
    validation::bundle(&value).unwrap();
    value["entities"][0]["diagramIds"]
        .as_array_mut()
        .unwrap()
        .push(json!("extra"));
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("128 items"));
    value["entities"][0]["diagramIds"] = json!([]);
    value["diagrams"][0]["entityIds"] = json!(vec!["class"; 45]);
    assert!(validation::bundle(&value).unwrap_err().contains("44 items"));
    value["diagrams"] = json!([]);
    value["coverage"]["diagrams"] = json!(0);
    let code = "\u{1f9ed}".repeat(128);
    value["diagnostics"] = json!([{"code":code,"path":"","message":""}]);
    value["relationships"] = json!([{"id":"relation","sourceId":"class","targetId":null,
        "kind":code,"label":"","sources":vec![source("class",1);100_000]}]);
    value["coverage"]["relationships"] = json!(1);
    validation::bundle(&value).unwrap();
    value["relationships"][0]["sources"]
        .as_array_mut()
        .unwrap()
        .push(source("class", 1));
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("100000 items"));
    value["relationships"][0]["sources"] = json!([]);
    value["relationships"][0]["kind"] = json!(format!("{code}x"));
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("256 UTF-16 units"));
    value["relationships"][0]["kind"] = json!(code);
    value["diagnostics"][0]["code"] = json!(format!("{code}x"));
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("256 UTF-16 units"));
    value["diagnostics"] = json!([]);
    value["entities"][0]["source"]["line"] = json!(2_147_483_647u64);
    value["entities"][0]["source"]["endLine"] = json!(2_147_483_647u64);
    validation::bundle(&value).unwrap();
    for (line, end) in [
        (0, 1),
        (2, 1),
        (1, 2_147_483_648u64),
        (2_147_483_648u64, 2_147_483_648u64),
    ] {
        value["entities"][0]["source"]["line"] = json!(line);
        value["entities"][0]["source"]["endLine"] = json!(end);
        assert!(validation::bundle(&value).is_err());
    }
}

#[test]
fn embedded_serialized_limit_is_preserved_and_presentation_ids_are_separate() {
    let mut value = bundle(vec![], vec![]);
    value["warnings"] = json!([""]);
    let overhead = encoded(&value).unwrap().len();
    value["warnings"][0] = json!("x".repeat(16 * 1024 * 1024 - overhead));
    validation::bundle(&value).unwrap();
    let warning = value["warnings"][0].as_str().unwrap();
    value["warnings"][0] = json!(format!("{warning}x"));
    assert!(validation::bundle(&value)
        .unwrap_err()
        .contains("unchanged 16 MiB limit"));
    let path = format!("{}.py", "a".repeat(4090));
    let mut handler = entity("handler", "callable", "handle", None, 1);
    handler["source"]["path"] = json!(path);
    let api = endpoint("api", &handler, json!("/x"));
    let mut value = bundle(vec![handler, api], vec![]);
    value["files"][0]["path"] = json!(path);
    let document = document(value, BTreeMap::new());
    assert!(text(&document["presentation"]["groups"][0], "id").len() > 4096);
    validate_document(&document).unwrap();
    let mut oversized = document;
    oversized["presentation"]["groups"][0]["description"] = json!("x".repeat(MAX_BYTES));
    assert!(validate_document(&oversized)
        .unwrap_err()
        .contains("32 MiB"));
}

#[test]
fn underscore_function_and_method_labels_roundtrip_without_becoming_empty() {
    let class = entity("class", "class", "Container", None, 1);
    let function = entity("function", "callable", "_", None, 2);
    let method = entity("method", "callable", "___", Some("class"), 3);
    let value = document(
        bundle(vec![class, function, method], vec![]),
        BTreeMap::new(),
    );
    let roundtrip: Value = serde_json::from_slice(&encoded(&value).unwrap()).unwrap();
    validate_document(&roundtrip).unwrap();
    let labels = index(
        rows(&roundtrip["presentation"], "entities").unwrap(),
        "entityId",
    )
    .unwrap();
    assert_eq!(labels["function"]["label"], "_");
    assert_eq!(labels["method"]["label"], "___");
    let nodes = index(
        rows(&roundtrip["presentation"]["navigation"], "nodes").unwrap(),
        "id",
    )
    .unwrap();
    assert_eq!(nodes["entity:function"]["label"], "_");
    assert_eq!(nodes["entity:method"]["label"], "___");
    for key in ["entities", "groups", "navigation"] {
        let handler = entity("handler", "callable", "_", None, 2);
        let mut forged = document(
            bundle(
                vec![handler.clone(), endpoint("api", &handler, json!("/x"))],
                vec![],
            ),
            BTreeMap::new(),
        );
        if key == "navigation" {
            forged["presentation"][key]["nodes"][0]["label"] = json!("");
        } else {
            forged["presentation"][key][0]["label"] = json!("");
        }
        assert_eq!(validate_document(&forged).unwrap_err(), "Invalid view text");
    }
}

fn saved_catalog() -> (tempfile::TempDir, std::path::PathBuf) {
    saved_catalog_with_evidence(evidence())
}

fn saved_catalog_with_evidence(evidence: Evidence) -> (tempfile::TempDir, std::path::PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("catalog");
    std::fs::create_dir(&path).unwrap();
    let catalog = crate::catalog::build(&evidence, "/synthetic/project").unwrap();
    let catalog_bytes = serde_json::to_vec_pretty(&catalog).unwrap();
    let evidence_bytes = serde_json::to_vec_pretty(&evidence).unwrap();
    std::fs::write(path.join("catalog.json"), &catalog_bytes).unwrap();
    std::fs::write(path.join("evidence.json"), &evidence_bytes).unwrap();
    std::fs::write(
        path.join("receipt.json"),
        serde_json::to_vec(&json!({
            "schemaVersion":crate::catalog::VERSION, "catalogSha256":hash(&catalog_bytes),
            "evidenceSha256":hash(&evidence_bytes)
        }))
        .unwrap(),
    )
    .unwrap();
    (temp, path)
}

#[test]
fn capture_binds_the_parsed_raw_bytes_including_whitespace() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("model.json");
    let value = document(
        bundle(vec![entity("fn", "callable", "_", None, 2)], vec![]),
        BTreeMap::new(),
    );
    let mut raw = serde_json::to_vec_pretty(&value).unwrap();
    raw.extend_from_slice(b"\n \t\n");
    std::fs::write(&path, &raw).unwrap();
    let (captured, digest) = read_view_capture(&path).unwrap();
    assert_eq!(captured, value);
    assert_eq!(digest, hash(&raw));
    assert_ne!(digest, hash(&encoded(&captured).unwrap()));
    assert_eq!(read_view(&path).unwrap(), value);
    #[cfg(unix)]
    {
        let link = temp.path().join("link.json");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(read_view_capture(&link).is_err());
    }
    let (_catalog_temp, catalog_path) = saved_catalog();
    let (baseline, digest) = read_view_capture(&catalog_path).unwrap();
    assert_eq!(digest, hash(&encoded(&baseline).unwrap()));
}

#[test]
fn store_cache_reuses_grounded_structure_and_still_rejects_rehashed_forgery() {
    let (_temp, path) = saved_catalog();
    for reused in [false, true] {
        crate::explorer::model::STRUCTURAL_BUILDS.with(|count| count.set(0));
        let report = serde_json::to_value(export(&path).unwrap()).unwrap();
        assert_eq!(report["reused"], reused);
        crate::explorer::model::STRUCTURAL_BUILDS
            .with(|count| assert_eq!(count.get(), 2, "one structural build per lock/Store"));
        assert_eq!(
            report["viewModelSha256"],
            hash(&std::fs::read(path.join("views/view-model-v4/model.json")).unwrap())
        );
    }
    crate::explorer::model::STRUCTURAL_BUILDS.with(|count| count.set(0));
    let store = crate::discovery::load(&path).unwrap();
    assert!(store.view_model.is_some());
    crate::explorer::model::STRUCTURAL_BUILDS.with(|count| assert_eq!(count.get(), 1));
    let catalog_sha = hash(&std::fs::read(path.join("catalog.json")).unwrap());
    let evidence_sha = hash(&std::fs::read(path.join("evidence.json")).unwrap());
    for _ in 0..3 {
        let baseline = baseline_for_store(&store, &catalog_sha, &evidence_sha).unwrap();
        assert_eq!(baseline["input"]["catalogSha256"], catalog_sha);
    }
    assert!(baseline_for_store(&store, &"0".repeat(64), &evidence_sha).is_err());
    crate::explorer::model::STRUCTURAL_BUILDS.with(|count| assert_eq!(count.get(), 1));
    let model_path = path.join("views/view-model-v4/model.json");
    let receipt_path = path.join("views/view-model-v4/receipt.json");
    let mut forged: Value = serde_json::from_slice(&std::fs::read(&model_path).unwrap()).unwrap();
    forged["presentation"]["entities"][0]["label"] = json!("Forged label");
    let bytes = encoded(&forged).unwrap();
    let mut receipt: Value =
        serde_json::from_slice(&std::fs::read(&receipt_path).unwrap()).unwrap();
    receipt["modelSha256"] = json!(hash(&bytes));
    std::fs::write(&model_path, bytes).unwrap();
    std::fs::write(&receipt_path, serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(crate::discovery::load(&path).is_err());
}

#[test]
fn labels_handlers_empty_and_unknown_paths_are_explicit() {
    let handler = entity("handler", "callable", "getHTTP_items2", None, 10);
    let value = document(
        bundle(
            vec![
                handler.clone(),
                endpoint("empty", &handler, json!("")),
                endpoint("unknown", &handler, Value::Null),
            ],
            vec![],
        ),
        BTreeMap::new(),
    );
    validate_document(&value).unwrap();
    let labels = index(
        rows(&value["presentation"], "entities").unwrap(),
        "entityId",
    )
    .unwrap();
    assert_eq!(labels["handler"]["label"], "Get HTTP items2");
    assert_eq!(labels["empty"]["label"], "GET \"\" (empty fragment)");
    assert_eq!(labels["unknown"]["label"], "GET Unknown path");
    assert_ne!(
        labels["empty"]["pathExplanation"],
        labels["unknown"]["pathExplanation"]
    );
    assert_eq!(labels["empty"]["handlerId"], "handler");
    assert_eq!(labels["empty"]["callOwnerIds"], json!(["empty", "handler"]));
    assert_eq!(value["presentation"]["groups"].as_array().unwrap().len(), 1);
    assert_eq!(value["presentation"]["groups"][0]["kind"], "file");
}

#[test]
fn receiver_groups_use_nearest_valid_enclosing_scope_not_receiver_name() {
    let class = entity("class", "class", "Orders", None, 1);
    let handler = entity("handler", "callable", "list_items", Some("class"), 10);
    let api = endpoint("api", &handler, json!("/items"));
    let receivers = BTreeMap::from([(
        "api".into(),
        ("self.router".into(), vec!["route-proof".into()]),
    )]);
    let value = document(bundle(vec![class, handler, api], vec![]), receivers);
    validate_document(&value).unwrap();
    assert_eq!(value["presentation"]["groups"][0]["label"], "Orders");
    assert_eq!(
        value["presentation"]["groups"][0]["scopeLabel"],
        "Orders / self.router"
    );
    let mut forged = value.clone();
    forged["presentation"]["groups"][0]["entityIds"] = json!(["class"]);
    assert!(validate_document(&forged).is_err());
}

#[test]
fn owner_cycles_and_module_folding_are_bounded_and_explicit() {
    let module = entity("module", "module", "routes", None, 1);
    let good = entity("good", "callable", "good", Some("module"), 2);
    let a = entity("a", "class", "A", Some("b"), 3);
    let b = entity("b", "class", "B", Some("a"), 4);
    let value = document(bundle(vec![module, good, a, b], vec![]), BTreeMap::new());
    validate_document(&value).unwrap();
    let nodes = index(
        rows(&value["presentation"]["navigation"], "nodes").unwrap(),
        "id",
    )
    .unwrap();
    assert!(!nodes.contains_key("entity:module"));
    assert_eq!(nodes["entity:good"]["parentId"], "file:app/routes.py");
    assert_eq!(nodes["entity:a"]["parentId"], "file:app/routes.py");
    assert!(nodes["entity:a"]["ownerCaveat"].is_string());
    let mut forged = value.clone();
    let node = forged["presentation"]["navigation"]["nodes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["id"] == "entity:a")
        .unwrap();
    node["parentId"] = json!("entity:a");
    assert!(validate_document(&forged).is_err());
}

#[test]
fn direct_class_adjacency_and_exact_member_citations() {
    let mut a = entity("a", "class", "A", None, 1);
    a["members"] = json!([{"name":"value","kind":"field","signature":"value: B","source":source("binding",8)}]);
    let b = entity("b", "class", "B", None, 20);
    let c = entity("c", "class", "C", None, 30);
    let relationship = |id, from, to, kind, citation| json!({"id":id,"sourceId":from,"targetId":to,"kind":kind,"label":"B","sources":[source(citation,8)]});
    let value = document(
        bundle(
            vec![a, b, c],
            vec![
                relationship("ab", "a", "b", "extends", "base"),
                relationship("bc", "b", "c", "extends", "base2"),
                relationship("stored", "a", "b", "stores_parameter", "binding"),
                relationship("other", "a", "b", "creates", "different"),
            ],
        ),
        BTreeMap::new(),
    );
    validate_document(&value).unwrap();
    let classes = index(rows(&value["presentation"], "classes").unwrap(), "entityId").unwrap();
    assert_eq!(classes["a"]["baseIds"], json!(["b"]));
    assert_eq!(
        value["presentation"]["members"][0]["relationshipIds"],
        json!(["stored"])
    );
    let mut forged = value.clone();
    forged["presentation"]["members"][0]["relationshipIds"] = json!(["other"]);
    assert!(validate_document(&forged).is_err());
}

#[test]
fn overlay_is_bound_and_preserves_structural_facts_and_indices() {
    let value = document(
        bundle(vec![entity("fn", "callable", "do_work", None, 2)], vec![]),
        BTreeMap::new(),
    );
    let manifest = json!({"schemaVersion":"ideomancer.interpretation.v1","baselineSha256":hash(&encoded(&value).unwrap()),
        "entityOverrides":[{"entityId":"fn","label":"Perform work","secondaryLabel":"Worker","description":"A draft name.","evidenceIds":["fn"],"rationale":"Declaration"}],
        "groupOverrides":[],"uncertainties":[]});
    let interpreted = compose(&value, &manifest, &"d".repeat(64), &"e".repeat(64)).unwrap();
    assert_eq!(interpreted["bundle"], value["bundle"]);
    assert_eq!(interpreted["input"], value["input"]);
    let nodes = rows(&interpreted["presentation"]["navigation"], "nodes").unwrap();
    let renamed = nodes.iter().find(|n| n["entityId"] == "fn").unwrap();
    assert_eq!(renamed["label"], "Perform work");
    assert_eq!(renamed["parentId"], "file:app/routes.py");
    let mut forged = interpreted.clone();
    forged["presentation"]["entities"][0]["handlerId"] = json!("fn");
    assert!(validate_document(&forged).is_err());
    let mut bad_manifest = manifest.clone();
    bad_manifest["entityOverrides"][0]["evidenceIds"] = json!(["not-delivered-or-baseline"]);
    assert!(compose(&value, &bad_manifest, &"d".repeat(64), &"e".repeat(64)).is_err());
}

fn batch_manifest(baseline: &Value, ids: &[&str]) -> Value {
    json!({"schemaVersion":"ideomancer.interpretation.v1",
        "baselineSha256":hash(&encoded(baseline).unwrap()),
        "entityOverrides":ids.iter().map(|id| json!({"entityId":id,"label":format!("Draft {id}"),
            "secondaryLabel":"","description":"","rationale":"Declaration","evidenceIds":[batch_fact_id(baseline,id)]})).collect::<Vec<_>>(),
        "groupOverrides":[],"uncertainties":["Draft naming only"]})
}

fn batch_fact_id(baseline: &Value, id: &str) -> String {
    rows(&baseline["bundle"], "entities")
        .unwrap()
        .iter()
        .find(|entity| entity["id"] == id)
        .and_then(|entity| entity["source"]["factId"].as_str())
        .unwrap_or(id)
        .to_string()
}

fn batch_row(
    baseline: &Value,
    id: &str,
    status: &str,
    entities: &[&str],
    groups: &[&str],
) -> Value {
    json!({"batchId":id,"status":status,"entityIds":entities,"groupIds":groups,
        "evidenceIds":entities.iter().map(|id| batch_fact_id(baseline,id)).collect::<BTreeSet<_>>(),
        "requestSha256":if matches!(status,"draft"|"failed"|"indeterminate") {json!("d".repeat(64))} else {Value::Null},
        "packetSha256":if status=="blocked" {Value::Null} else {json!("e".repeat(64))},
        "manifest":if status=="draft" {batch_manifest(baseline,entities)} else {Value::Null},
        "error":if matches!(status,"blocked"|"failed"|"indeterminate") {json!("Fixed controller reason")} else {Value::Null}})
}

fn aggregate_manifest(baseline: &Value, batches: Vec<Value>) -> Value {
    let mut coverage = json!({"sourceComplete":baseline["bundle"]["complete"],
        "complete":batches.iter().all(|b| b["status"]=="draft"),
        "totalEntityCount":rows(&baseline["presentation"],"entities").unwrap().len(),
        "totalGroupCount":rows(&baseline["presentation"],"groups").unwrap().len(),
        "succeededEntityCount":0,"succeededGroupCount":0,"totalBatchCount":batches.len(),
        "succeededBatchCount":0,"pendingBatchCount":0,"runningBatchCount":0,
        "failedBatchCount":0,"indeterminateBatchCount":0,"blockedBatchCount":0});
    for row in &batches {
        let key = if row["status"] == "draft" {
            "succeededBatchCount".into()
        } else {
            format!("{}BatchCount", text(row, "status"))
        };
        coverage[&key] = json!(coverage[&key].as_u64().unwrap() + 1);
        if row["status"] == "draft" {
            for (count, ids) in [
                ("succeededEntityCount", "entityIds"),
                ("succeededGroupCount", "groupIds"),
            ] {
                coverage[count] =
                    json!(coverage[count].as_u64().unwrap() + rows(row, ids).unwrap().len() as u64);
            }
        }
    }
    json!({"schemaVersion":"ideomancer.interpretation-batches.v1",
        "baselineSha256":hash(&encoded(baseline).unwrap()),"planSha256":"f".repeat(64),
        "coverage":coverage,"batches":batches})
}

#[test]
fn batched_overlays_share_original_baseline_and_bind_ordered_receipts() {
    let baseline = document(
        bundle(
            vec![
                entity("a", "class", "A", None, 1),
                entity("b", "class", "B", None, 2),
            ],
            vec![],
        ),
        BTreeMap::new(),
    );
    let mut aggregate = aggregate_manifest(
        &baseline,
        vec![
            batch_row(&baseline, "first", "draft", &["a"], &[]),
            batch_row(&baseline, "second", "draft", &["b"], &[]),
        ],
    );
    for row in aggregate["batches"].as_array_mut().unwrap() {
        row["manifest"]["uncertainties"] = json!(vec!["Draft naming only"; 128]);
    }
    validate_batched(&aggregate, &baseline).unwrap();
    let view = compose_batched(&baseline, &aggregate).unwrap();
    validate_document(&view).unwrap();
    assert_eq!(view["bundle"], baseline["bundle"]);
    assert_eq!(view["input"], baseline["input"]);
    for row in rows(&view["presentation"], "entities").unwrap() {
        assert_eq!(row["label"], format!("Draft {}", text(row, "entityId")));
        assert_eq!(text(row, "searchText").matches("draft").count(), 1);
    }
    let expected_request = hash(
        &encoded(&json!([
        {"batchId":"first","requestSha256":"d".repeat(64)},
        {"batchId":"second","requestSha256":"d".repeat(64)}]))
        .unwrap(),
    );
    assert_eq!(view["interpretation"]["requestSha256"], expected_request);
    let mut reordered = aggregate.clone();
    reordered["batches"].as_array_mut().unwrap().reverse();
    assert_ne!(
        aggregate_hashes(&aggregate).unwrap(),
        aggregate_hashes(&reordered).unwrap()
    );
    assert!(compose(&baseline, &aggregate, &"a".repeat(64), &"b".repeat(64)).is_err());
    for key in ["requestSha256", "packetSha256"] {
        let mut forged = view.clone();
        forged["interpretation"][key] = json!("0".repeat(64));
        assert!(validate_document(&forged).is_err());
    }
    let mut forged = view;
    forged["presentation"]["entities"][0]["label"] = json!("Forged");
    assert!(validate_document(&forged).is_err());
}

#[test]
fn batched_coverage_distinguishes_source_processing_and_annotations() {
    let handler = entity("handler", "callable", "handle", None, 1);
    let mut data = bundle(
        vec![handler.clone(), endpoint("api", &handler, json!("/x"))],
        vec![],
    );
    data["complete"] = json!(false);
    data["warnings"] = json!(["Partial extraction"]);
    let baseline = document(data, BTreeMap::new());
    let group = text(&baseline["presentation"]["groups"][0], "id");
    for status in [
        "draft",
        "pending",
        "running",
        "failed",
        "indeterminate",
        "blocked",
    ] {
        let mut success = batch_row(&baseline, "success", "draft", &["handler"], &[]);
        success["manifest"]["entityOverrides"] = json!([]);
        let aggregate = aggregate_manifest(
            &baseline,
            vec![
                success,
                batch_row(&baseline, "other", status, &["api"], &[group]),
            ],
        );
        let view = compose_batched(&baseline, &aggregate).unwrap();
        let coverage = &view["interpretation"]["manifest"]["coverage"];
        assert_eq!(coverage["sourceComplete"], false);
        assert_eq!(coverage["complete"], status == "draft");
        assert_eq!(
            coverage["succeededEntityCount"],
            if status == "draft" { 2 } else { 1 }
        );
        assert_eq!(
            coverage["succeededGroupCount"],
            if status == "draft" { 1 } else { 0 }
        );
        assert_eq!(view["bundle"], baseline["bundle"]);
        let labels = index(rows(&view["presentation"], "entities").unwrap(), "entityId").unwrap();
        assert_eq!(labels["handler"]["label"], "Handle");
        let mut forged = view.clone();
        forged["interpretation"]["manifest"]["coverage"]["sourceComplete"] = json!(true);
        assert!(validate_document(&forged).is_err());
        let mut forged = aggregate.clone();
        forged["coverage"]["succeededEntityCount"] = json!(99);
        assert!(compose_batched(&baseline, &forged).is_err());
    }
    let empty = document(bundle(vec![], vec![]), BTreeMap::new());
    let plan = aggregate_manifest(&empty, vec![]);
    assert_eq!(
        compose_batched(&empty, &plan).unwrap()["interpretation"]["manifest"]["coverage"]
            ["complete"],
        true
    );
}

#[test]
fn batch_membership_is_local_even_for_known_baseline_citations() {
    let baseline = document(
        bundle(
            vec![
                entity("a", "class", "A", None, 1),
                entity("b", "class", "B", None, 2),
            ],
            vec![],
        ),
        BTreeMap::new(),
    );
    let aggregate = aggregate_manifest(
        &baseline,
        vec![
            batch_row(&baseline, "a", "draft", &["a"], &[]),
            batch_row(&baseline, "b", "draft", &["b"], &[]),
        ],
    );
    for (key, value) in [("evidenceIds", json!(["b"])), ("entityId", json!("b"))] {
        let mut bad = aggregate.clone();
        bad["batches"][0]["manifest"]["entityOverrides"][0][key] = value;
        assert!(compose_batched(&baseline, &bad).is_err());
    }
    for (key, value) in [
        ("entityIds", json!(["a", "a"])),
        ("entityIds", json!(["a", "b"])),
        ("entityIds", json!([])),
        ("entityIds", json!(["unknown"])),
        ("evidenceIds", json!(["a", "a"])),
        ("evidenceIds", json!(["unknown"])),
        ("packetSha256", Value::Null),
        ("requestSha256", Value::Null),
        ("error", json!("unexpected")),
        ("status", json!("complete")),
        ("batchId", json!("")),
        ("batchId", json!("b")),
        ("manifest", Value::Null),
    ] {
        let mut bad = aggregate.clone();
        bad["batches"][0][key] = value;
        assert!(compose_batched(&baseline, &bad).is_err(), "{key}");
    }
    for status in ["pending", "running", "failed", "indeterminate", "blocked"] {
        let mut row = batch_row(&baseline, "b", status, &["b"], &[]);
        row["manifest"] = batch_manifest(&baseline, &[]);
        let bad = aggregate_manifest(
            &baseline,
            vec![batch_row(&baseline, "a", "draft", &["a"], &[]), row],
        );
        assert!(compose_batched(&baseline, &bad).is_err());
    }
}

#[test]
fn aggregate_override_capacity_is_per_draft_not_global() {
    let ids: Vec<_> = (0..501).map(|i| format!("entity-{i:03}")).collect();
    let baseline = document(
        bundle(
            ids.iter()
                .enumerate()
                .map(|(i, id)| entity(id, "class", id, None, i + 1))
                .collect(),
            vec![],
        ),
        BTreeMap::new(),
    );
    let names: Vec<_> = ids.iter().map(String::as_str).collect();
    let aggregate = aggregate_manifest(
        &baseline,
        vec![
            batch_row(&baseline, "a", "draft", &names[..500], &[]),
            batch_row(&baseline, "b", "draft", &names[500..], &[]),
        ],
    );
    let view = compose_batched(&baseline, &aggregate).unwrap();
    validate_document(&view).unwrap();
    assert_eq!(
        view["interpretation"]["manifest"]["coverage"]["succeededEntityCount"],
        501
    );
    let oversized = aggregate_manifest(
        &baseline,
        vec![batch_row(&baseline, "a", "draft", &names, &[])],
    );
    assert!(compose_batched(&baseline, &oversized)
        .unwrap_err()
        .contains("count exceeded"));
    assert!(compose(
        &baseline,
        &batch_manifest(&baseline, &names),
        &"d".repeat(64),
        &"e".repeat(64)
    )
    .is_err());
    for (field, value) in [
        ("uncertainties", json!(vec!["uncertain"; 129])),
        ("groupOverrides", json!(vec![Value::Null; 129])),
    ] {
        let mut oversized = aggregate.clone();
        oversized["batches"][0]["manifest"][field] = value;
        assert!(compose_batched(&baseline, &oversized).is_err());
    }
    let mut oversized = aggregate.clone();
    oversized["batches"][0]["manifest"]["entityOverrides"][0]["description"] =
        json!("x".repeat(4097));
    assert!(compose_batched(&baseline, &oversized).is_err());
    let mut oversized = aggregate.clone();
    oversized["batches"][0]["manifest"]["entityOverrides"][0]["evidenceIds"] = json!(&names[..129]);
    assert!(compose_batched(&baseline, &oversized).is_err());
    let mut oversized = aggregate;
    for item in oversized["batches"][0]["manifest"]["entityOverrides"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .take(65)
    {
        item["evidenceIds"] = json!(&names[..128]);
    }
    assert!(compose_batched(&baseline, &oversized).is_err());
}

#[test]
fn group_overrides_are_limited_to_their_assigned_batch() {
    let a = entity("a", "api", "first", None, 1);
    let b = entity("b", "api", "second", None, 2);
    let baseline = document(
        bundle(vec![a, b], vec![]),
        BTreeMap::from([
            ("a".into(), ("first_router".into(), vec!["route-a".into()])),
            ("b".into(), ("second_router".into(), vec!["route-b".into()])),
        ]),
    );
    let groups = rows(&baseline["presentation"], "groups").unwrap();
    let ga = groups
        .iter()
        .find(|g| g["entityIds"] == json!(["a"]))
        .unwrap();
    let gb = groups
        .iter()
        .find(|g| g["entityIds"] == json!(["b"]))
        .unwrap();
    let mut aggregate = aggregate_manifest(
        &baseline,
        vec![
            batch_row(&baseline, "a", "draft", &["a"], &[text(ga, "id")]),
            batch_row(&baseline, "b", "draft", &["b"], &[text(gb, "id")]),
        ],
    );
    aggregate["batches"][0]["manifest"]["groupOverrides"] = json!([{
        "groupId":ga["id"],"label":"Draft group","description":"",
        "rationale":"Declaration","evidenceIds":["a"]}]);
    let view = compose_batched(&baseline, &aggregate).unwrap();
    validate_document(&view).unwrap();
    assert!(rows(&view["presentation"], "groups")
        .unwrap()
        .iter()
        .any(|g| g["label"] == "Draft group"));
    aggregate["batches"][0]["manifest"]["groupOverrides"][0]["groupId"] = gb["id"].clone();
    assert!(compose_batched(&baseline, &aggregate).is_err());
}

#[test]
fn batch_receipts_follow_status_and_omit_null_hashes_from_outer_lists() {
    let baseline = document(
        bundle(vec![entity("a", "class", "A", None, 1)], vec![]),
        BTreeMap::new(),
    );
    for status in ["pending", "running", "failed", "indeterminate", "blocked"] {
        let row = batch_row(&baseline, "only", status, &["a"], &[]);
        let aggregate = aggregate_manifest(&baseline, vec![row.clone()]);
        let view = compose_batched(&baseline, &aggregate).unwrap();
        assert_eq!(view["presentation"], baseline["presentation"]);
        for key in ["requestSha256", "packetSha256"] {
            let mut entry = json!({"batchId":"only"});
            entry[key] = row[key].clone();
            let entries = if row[key].is_null() {
                json!([])
            } else {
                json!([entry])
            };
            assert_eq!(
                view["interpretation"][key],
                hash(&encoded(&entries).unwrap())
            );
            let mut bad = aggregate.clone();
            bad["batches"][0][key] = json!("invalid");
            assert!(compose_batched(&baseline, &bad).is_err());
        }
        let mut bad = aggregate.clone();
        bad["batches"][0]["error"] = if matches!(status, "blocked" | "failed" | "indeterminate") {
            json!("")
        } else {
            json!("Unexpected reason")
        };
        assert!(compose_batched(&baseline, &bad).is_err());
        let mut bad = aggregate.clone();
        bad["planSha256"] = json!("invalid");
        assert!(compose_batched(&baseline, &bad).is_err());
        if status == "running" {
            let mut with_request = aggregate;
            with_request["batches"][0]["requestSha256"] = json!("a".repeat(64));
            compose_batched(&baseline, &with_request).unwrap();
        }
    }
}

#[test]
fn exhaustive_indices_and_exact_bundle_hash_are_required() {
    let value = document(
        bundle(vec![entity("fn", "callable", "run", None, 2)], vec![]),
        BTreeMap::new(),
    );
    let mut missing = value.clone();
    missing["presentation"]["entities"] = json!([]);
    assert!(validate_document(&missing).is_err());
    let mut changed = value.clone();
    changed["bundle"]["entities"][0]["name"] = json!("changed");
    assert!(validate_document(&changed).is_err());
    let mut extra = value.clone();
    extra["sourceRoot"] = json!("/private/root");
    assert!(validate_document(&extra).is_err());
    let mut oversized = value;
    oversized["presentation"]["entities"][0]["description"] = json!("x".repeat(MAX_BYTES));
    assert!(validate_document(&oversized).is_err());
}

#[test]
fn numeric_unicode_sort_has_deterministic_ties() {
    assert!(presentation::natural("Item2", "item10").is_lt());
    assert!(presentation::natural("\u{e9}2", "\u{e9}11").is_lt());
    assert_eq!(
        presentation::natural("ITEM02", "item2"),
        std::cmp::Ordering::Equal
    );
}

fn evidence() -> Evidence {
    let fact = |id: &str, kind: &str, symbol: &str, line, end_line, value: &str| Fact {
        id: id.into(),
        kind: kind.into(),
        path: "app/routes.py".into(),
        symbol: symbol.into(),
        line,
        end_line,
        value: value.into(),
    };
    Evidence {
        schema_version: "ideomancer.evidence.v1".into(),
        snapshot_id: "snapshot".into(),
        extractor_version: "synthetic".into(),
        python_version: "3.12.synthetic".into(),
        language: None,
        files: vec![SourceFile {
            path: "app/routes.py".into(),
            sha256: "a".repeat(64),
        }],
        facts: vec![
            fact("module", "module", "app.routes", 1, 1, ""),
            fact("handler", "function", "app.routes.handle", 10, 20, ""),
            fact(
                "route",
                "api_route",
                "app.routes.handle",
                8,
                8,
                r#"{"methods":["GET"],"path":"/x","receiver":"router","pathIsFragment":true}"#,
            ),
        ],
        diagnostics: vec![],
        complete: true,
    }
}

#[test]
fn saved_evidence_build_and_ambiguous_receiver_abstention() {
    let mut evidence = evidence();
    let catalog = crate::catalog::build(&evidence, "/synthetic/project").unwrap();
    let value = build(&catalog, &evidence, &"b".repeat(64), &"c".repeat(64)).unwrap();
    assert_eq!(value["presentation"]["groups"][0]["kind"], "receiver");
    assert!(!encoded(&value)
        .unwrap()
        .windows(b"/synthetic/project".len())
        .any(|w| w == b"/synthetic/project"));
    let original = evidence.facts.last().unwrap();
    let conflicting = Fact {
        id: "route-conflict".into(),
        kind: original.kind.clone(),
        path: original.path.clone(),
        symbol: original.symbol.clone(),
        line: 9,
        end_line: 9,
        value: original.value.replace("router", "other"),
    };
    evidence.facts.push(conflicting);
    let mut catalog = crate::catalog::build(&evidence, "/synthetic/project").unwrap();
    for item in catalog
        .items
        .iter_mut()
        .filter(|i| i.kind == crate::catalog::Kind::Api)
    {
        item.evidence_ids
            .extend(["route".into(), "route-conflict".into()]);
        item.evidence_ids.sort();
        item.evidence_ids.dedup();
    }
    assert!(presentation::receivers(&catalog, &evidence)
        .unwrap()
        .is_empty());
    evidence.facts.pop();
    evidence.facts.last_mut().unwrap().value = evidence
        .facts
        .last()
        .unwrap()
        .value
        .replace("router", "router()");
    let catalog = crate::catalog::build(&evidence, "/synthetic/project").unwrap();
    let value = build(&catalog, &evidence, &"b".repeat(64), &"c".repeat(64)).unwrap();
    assert_eq!(value["presentation"]["groups"][0]["kind"], "file");
}

fn observation(kind: &str, target: Option<&str>, member: Option<&str>) -> Value {
    let citation = if matches!(kind, "parameter_type" | "return_type") {
        source("method-annotation", 9)
    } else {
        source("annotation", 8)
    };
    let mut row = json!({"sourceId":"a","targetId":target,"kind":kind,"label":"B",
        "sources":[citation],"expression":"B","targetSymbol":"app.routes.B",
        "memberName":member,"unresolvedReason":if target.is_some() {Value::Null} else {json!("target_not_declared")}});
    row["id"] = json!(python_references::identity(&row).unwrap());
    row
}

fn reproject_v2(model: &mut Value) {
    let effective: Vec<_> = rows(&model["bundle"], "relationships")
        .unwrap()
        .iter()
        .chain(rows(model, "relationshipObservations").unwrap())
        .cloned()
        .collect();
    model["input"]["bundleSha256"] = json!(hash(&encoded(&model["bundle"]).unwrap()));
    model["presentation"] =
        presentation::build_with_relationships(&model["bundle"], &BTreeMap::new(), &effective)
            .unwrap();
}

fn observations_document() -> Value {
    let mut a = entity("a", "class", "A", None, 1);
    a["members"] = json!([
        {"name":"value","kind":"field","signature":"value: B","source":source("field", 7)},
        {"name":"run","kind":"method","signature":"run(value: B) -> B","source":source("method", 9)}
    ]);
    let mut model = document(
        bundle(
            vec![
                a,
                entity("b", "class", "B", None, 20),
                entity("fn", "callable", "run", None, 30),
            ],
            vec![],
        ),
        BTreeMap::new(),
    );
    model["schemaVersion"] = json!(V2_VERSION);
    model["producerVersion"] = json!(V2_POLICY);
    model["relationshipObservations"] = json!([
        observation("attribute_type", Some("b"), Some("value")),
        observation("parameter_type", Some("b"), Some("value")),
        observation("return_type", None, None)
    ]);
    reproject_v2(&mut model);
    model
}

fn reproject_v3(model: &mut Value) {
    let effective: Vec<_> = rows(&model["bundle"], "relationships")
        .unwrap()
        .iter()
        .chain(rows(model, "relationshipObservations").unwrap())
        .cloned()
        .collect();
    model["input"]["bundleSha256"] = json!(hash(&encoded(&model["bundle"]).unwrap()));
    model["presentation"] =
        presentation::build_v3(&model["bundle"], &BTreeMap::new(), &effective).unwrap();
}

fn callee_document() -> Value {
    let mut model = observations_document();
    model["schemaVersion"] = json!(V3_VERSION);
    model["producerVersion"] = json!(V3_POLICY);
    model["bundle"]["entities"][0]["members"][0]["signature"] = json!("value");
    model["relationshipObservations"] =
        json!([observation("class_callee", Some("b"), Some("value"))]);
    reproject_v3(&mut model);
    model
}

fn reproject_v4(model: &mut Value) {
    reproject_v3(model);
    let mut projected = model["presentation"].take();
    property_types::present(
        &model["bundle"],
        rows(model, "propertyTypeEvidence").unwrap(),
        &mut projected,
    )
    .unwrap();
    model["presentation"] = projected;
}

fn property_document() -> Value {
    let mut model = callee_document();
    model["schemaVersion"] = json!(VERSION);
    model["producerVersion"] = json!(POLICY);
    model["bundle"]["entities"][0]["source"]["endLine"] = json!(18);
    model["bundle"]["entities"][0]["members"][0]["signature"] = json!("value: UNKNOWN");
    model["propertyTypeEvidence"] = json!([{
        "entityId":"a","memberIndex":0,"memberName":"value",
        "declarations":[{"annotationFactId":"annotation","expression":"str","status":"saved_shape",
            "sources":[model["bundle"]["entities"][0]["source"], source("annotation", 8)]}],
        "candidateRelationshipIds":[model["relationshipObservations"][0]["id"]]
    }]);
    reproject_v4(&mut model);
    model
}

fn property_evidence() -> Evidence {
    let mut evidence = evidence();
    evidence.facts.clear();
    for (id, kind, symbol, line, end_line, value) in [
        ("module", "module", "app.routes", 1, 1, "app.routes"),
        ("owner", "class", "app.routes.A", 2, 50, "A"),
        (
            "annotation-first",
            "attribute_annotation",
            "app.routes.A.first",
            10,
            10,
            "str",
        ),
        (
            "annotation-second",
            "attribute_annotation",
            "app.routes.A.second",
            20,
            20,
            "list[str]",
        ),
    ] {
        evidence.facts.push(Fact {
            id: id.into(),
            kind: kind.into(),
            path: "app/routes.py".into(),
            symbol: symbol.into(),
            line,
            end_line,
            value: value.into(),
        });
    }
    evidence
}

#[test]
fn v4_property_labels_keep_declarations_candidates_and_structural_unknown_separate() {
    for (declarations, candidates, basis, label) in [
        (true, true, "declared", "value: str [declared]"),
        (true, false, "declared", "value: str [declared]"),
        (
            false,
            true,
            "candidate",
            "value: UNKNOWN [class-callee candidate]",
        ),
        (false, false, "unknown", "value: UNKNOWN"),
    ] {
        let mut model = property_document();
        if !declarations {
            model["propertyTypeEvidence"][0]["declarations"] = json!([]);
        }
        if !candidates {
            model["relationshipObservations"] = json!([]);
            model["propertyTypeEvidence"][0]["candidateRelationshipIds"] = json!([]);
        }
        let original_bundle = model["bundle"].clone();
        reproject_v4(&mut model);
        validate_document(&model).unwrap();
        assert!(baseline_version(&model).unwrap() == BaselineVersion::V4);
        assert_eq!(model["bundle"], original_bundle);
        assert_eq!(
            model["bundle"]["entities"][0]["members"][0]["signature"],
            "value: UNKNOWN"
        );
        let property = &model["presentation"]["properties"][0];
        assert_eq!(property.as_object().unwrap().len(), 9);
        assert_eq!(property["evidenceIndex"], 0);
        assert_eq!(property["basis"], basis);
        assert_eq!(property["label"], label);
        assert_eq!(
            property["typeLabel"],
            if declarations { "str" } else { "UNKNOWN" }
        );
        assert!(!text(property, "explanation").is_empty());
        assert!(!text(property, "candidateLabel").is_empty());
        assert_eq!(model["presentation"]["members"][0]["label"], label);
        assert_eq!(
            model["presentation"]["members"][0]
                .as_object()
                .unwrap()
                .len(),
            5
        );
        assert_eq!(
            model["propertyTypeEvidence"][0].as_object().unwrap().len(),
            5
        );
        assert_eq!(
            rows(&model["propertyTypeEvidence"][0], "declarations")
                .unwrap()
                .len(),
            usize::from(declarations)
        );
        assert_eq!(
            rows(
                &model["propertyTypeEvidence"][0],
                "candidateRelationshipIds"
            )
            .unwrap()
            .len(),
            usize::from(candidates)
        );
    }
}

#[test]
fn v4_opaque_and_multiple_annotations_never_select_a_candidate_as_the_type() {
    for (expression, status, basis, label) in [
        (
            "<literal>",
            "opaque_or_clipped",
            "opaque",
            "value: UNKNOWN [annotation unavailable]",
        ),
        (
            "int",
            "saved_shape",
            "multiple",
            "value: MULTIPLE [declared annotations]",
        ),
    ] {
        let mut model = property_document();
        let mut declaration = model["propertyTypeEvidence"][0]["declarations"][0].clone();
        declaration["expression"] = json!(expression);
        declaration["status"] = json!(status);
        if basis == "multiple" {
            declaration["annotationFactId"] = json!("annotation-second");
            declaration["sources"][1] = source("annotation-second", 9);
            model["propertyTypeEvidence"][0]["declarations"]
                .as_array_mut()
                .unwrap()
                .push(declaration);
        } else {
            model["propertyTypeEvidence"][0]["declarations"][0] = declaration;
        }
        reproject_v4(&mut model);
        validate_document(&model).unwrap();
        assert_eq!(model["presentation"]["properties"][0]["basis"], basis);
        assert_eq!(model["presentation"]["members"][0]["label"], label);
        assert_eq!(
            rows(
                &model["propertyTypeEvidence"][0],
                "candidateRelationshipIds"
            )
            .unwrap()
            .len(),
            1
        );
        assert_eq!(
            model["bundle"]["entities"][0]["members"][0]["signature"],
            "value: UNKNOWN"
        );
    }
}

#[test]
fn v4_declared_primitive_and_generic_inventory_needs_no_extracted_target_or_synthetic_member() {
    let evidence = property_evidence();
    let catalog = crate::catalog::build(&evidence, "/synthetic/project").unwrap();
    let model = build(&catalog, &evidence, &"b".repeat(64), &"c".repeat(64)).unwrap();
    validate_document(&model).unwrap();
    let classes: Vec<_> = rows(&model["bundle"], "entities")
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "class")
        .collect();
    assert_eq!(classes.len(), 1);
    let class = classes[0];
    assert_eq!(class["members"], json!([]));
    let properties = rows(&model, "propertyTypeEvidence").unwrap();
    assert_eq!(properties.len(), 2);
    let mut reordered: Evidence =
        serde_json::from_value(serde_json::to_value(&evidence).unwrap()).unwrap();
    reordered.facts.reverse();
    assert_eq!(
        property_types::derive(
            &reordered,
            &model["bundle"],
            rows(&model, "relationshipObservations").unwrap(),
        )
        .unwrap(),
        properties
    );
    for (i, (name, expression)) in [("first", "str"), ("second", "list[str]")]
        .into_iter()
        .enumerate()
    {
        assert_eq!(properties[i]["entityId"], class["id"]);
        assert_eq!(properties[i]["memberName"], name);
        assert!(properties[i]["memberIndex"].is_null());
        assert_eq!(properties[i]["declarations"][0]["expression"], expression);
        assert_eq!(properties[i]["declarations"][0]["status"], "saved_shape");
        assert_eq!(
            properties[i]["declarations"][0].as_object().unwrap().len(),
            4
        );
        assert_eq!(properties[i]["candidateRelationshipIds"], json!([]));
        assert_eq!(
            model["presentation"]["properties"][i]["label"],
            format!("{name}: {expression} [declared]")
        );
        assert_eq!(model["presentation"]["properties"][i]["basis"], "declared");
    }
    for version in [
        BaselineVersion::V1,
        BaselineVersion::V2,
        BaselineVersion::V3,
        BaselineVersion::V4,
    ] {
        let historical = build_version(
            &catalog,
            &evidence,
            &"b".repeat(64),
            &"c".repeat(64),
            version,
        )
        .unwrap();
        assert_eq!(historical["bundle"], model["bundle"]);
        assert_eq!(historical["input"], model["input"]);
        if version != BaselineVersion::V4 {
            assert!(historical.get("propertyTypeEvidence").is_none());
            assert!(historical["presentation"].get("properties").is_none());
        }
        if version == BaselineVersion::V3 {
            assert_eq!(
                historical["relationshipObservations"],
                model["relationshipObservations"]
            );
        }
    }
}

#[test]
fn v4_candidates_require_exact_field_links_not_matching_names_signatures_or_sources() {
    for member in [Value::Null, json!("other"), json!("run")] {
        let mut model = property_document();
        let row = &mut model["relationshipObservations"][0];
        row["memberName"] = member;
        row["id"] = json!(python_references::identity(row).unwrap());
        model["propertyTypeEvidence"][0]["declarations"] = json!([]);
        model["propertyTypeEvidence"][0]["candidateRelationshipIds"] = json!([]);
        reproject_v4(&mut model);
        validate_document(&model).unwrap();
        assert_eq!(model["propertyTypeEvidence"].as_array().unwrap().len(), 1);
        assert_eq!(model["presentation"]["properties"][0]["basis"], "unknown");
        assert_eq!(
            model["presentation"]["members"][0]["label"],
            "value: UNKNOWN"
        );
    }
}

#[test]
fn v4_field_method_name_collision_keeps_index_null_and_does_not_relabel_members() {
    let evidence = property_evidence();
    let mut owner = entity("owner", "class", "A", None, 2);
    owner["source"]["endLine"] = json!(50);
    owner["members"] = json!([
        {"name":"first","kind":"field","signature":"first: UNKNOWN","source":null},
        {"name":"first","kind":"method","signature":"first()","source":null}
    ]);
    let raw = bundle(vec![owner], vec![]);
    let properties = property_types::derive(&evidence, &raw, &[]).unwrap();
    let first = properties
        .iter()
        .find(|p| p["memberName"] == "first")
        .unwrap();
    assert!(first["memberIndex"].is_null());
    assert_eq!(first["candidateRelationshipIds"], json!([]));
    let mut model = document(raw, BTreeMap::new());
    model["schemaVersion"] = json!(VERSION);
    model["producerVersion"] = json!(POLICY);
    model["relationshipObservations"] = json!([]);
    model["propertyTypeEvidence"] = json!(properties);
    reproject_v4(&mut model);
    validate_document(&model).unwrap();
    assert_eq!(
        model["presentation"]["members"][0]["label"],
        "first: UNKNOWN"
    );
    assert_eq!(model["presentation"]["members"][1]["label"], "first()");

    model["bundle"]["entities"][0]["members"]
        .as_array_mut()
        .unwrap()
        .pop();
    model["propertyTypeEvidence"] =
        json!(property_types::derive(&evidence, &model["bundle"], &[]).unwrap());
    reproject_v4(&mut model);
    validate_document(&model).unwrap();
    assert_eq!(model["propertyTypeEvidence"][0]["memberIndex"], 0);
    assert_eq!(
        model["presentation"]["members"][0]["label"],
        "first: str [declared]"
    );
    assert_eq!(
        model["bundle"]["entities"][0]["members"][0]["signature"],
        "first: UNKNOWN"
    );
}

#[test]
fn v4_single_and_batched_interpretations_cannot_change_property_types_or_rebase_v3() {
    let baseline = property_document();
    let manifest = batch_manifest(&baseline, &["a"]);
    let aggregate = aggregate_manifest(
        &baseline,
        vec![batch_row(&baseline, "all", "draft", &["a", "b", "fn"], &[])],
    );
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("interpreted.json");
    for interpreted in [
        compose(&baseline, &manifest, &"d".repeat(64), &"e".repeat(64)).unwrap(),
        compose_batched(&baseline, &aggregate).unwrap(),
    ] {
        validate_document(&interpreted).unwrap();
        assert_eq!(
            interpreted["propertyTypeEvidence"],
            baseline["propertyTypeEvidence"]
        );
        assert_eq!(
            interpreted["presentation"]["properties"],
            baseline["presentation"]["properties"]
        );
        assert_eq!(
            interpreted["presentation"]["members"],
            baseline["presentation"]["members"]
        );
        let bytes = serde_json::to_vec_pretty(&interpreted).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        assert_eq!(
            read_view_capture(&path).unwrap(),
            (interpreted.clone(), hash(&bytes))
        );
        for mutation in ["declaration", "property-label", "member-label"] {
            let mut forged = interpreted.clone();
            match mutation {
                "declaration" => {
                    forged["propertyTypeEvidence"][0]["declarations"][0]["expression"] =
                        json!("bytes");
                    reproject_v4(&mut forged);
                }
                "property-label" => {
                    forged["presentation"]["properties"][0]["label"] = json!("value: bytes");
                }
                _ => forged["presentation"]["members"][0]["label"] = json!("value: bytes"),
            }
            assert!(validate_document(&forged).is_err(), "{mutation}");
        }
    }
    let historical = callee_document();
    let historical_manifest = batch_manifest(&historical, &["a"]);
    assert!(compose(
        &baseline,
        &historical_manifest,
        &"d".repeat(64),
        &"e".repeat(64)
    )
    .is_err());
}

#[test]
fn v4_javascript_keeps_property_evidence_and_presentation_empty() {
    let mut model = property_document();
    model["bundle"]["language"] = json!("javascript-typescript");
    model["relationshipObservations"] = json!([]);
    model["propertyTypeEvidence"] = json!([]);
    reproject_v4(&mut model);
    validate_document(&model).unwrap();
    assert_eq!(model["presentation"]["properties"], json!([]));
    assert_eq!(
        model["presentation"]["members"][0]["label"],
        "value: UNKNOWN"
    );
    let mut invalid = model;
    invalid["propertyTypeEvidence"] = property_document()["propertyTypeEvidence"].clone();
    assert!(validate_document(&invalid).is_err());
}

#[test]
fn v4_property_contract_requires_exact_closed_shapes_and_producer_labels() {
    for mutation in [
        "policy",
        "missing-evidence",
        "missing-properties",
        "extra-root",
        "extra-evidence",
        "extra-declaration",
        "extra-property",
        "extra-member",
        "wrong-index",
        "wrong-owner",
        "duplicate",
        "omitted-field",
        "candidate",
        "status",
        "sources",
        "global-citation",
        "label",
        "type-label",
        "basis",
        "evidence-index",
        "explanation",
        "candidate-label",
        "source-count",
        "property-count",
    ] {
        let mut forged = property_document();
        match mutation {
            "policy" => forged["producerVersion"] = json!(V3_POLICY),
            "missing-evidence" => {
                forged
                    .as_object_mut()
                    .unwrap()
                    .remove("propertyTypeEvidence");
            }
            "missing-properties" => {
                forged["presentation"]
                    .as_object_mut()
                    .unwrap()
                    .remove("properties");
            }
            "extra-root" => forged["extra"] = Value::Null,
            "extra-evidence" => forged["propertyTypeEvidence"][0]["extra"] = Value::Null,
            "extra-declaration" => {
                forged["propertyTypeEvidence"][0]["declarations"][0]["extra"] = Value::Null
            }
            "extra-property" => forged["presentation"]["properties"][0]["extra"] = Value::Null,
            "extra-member" => forged["presentation"]["members"][0]["typeDisplay"] = Value::Null,
            "wrong-index" => forged["propertyTypeEvidence"][0]["memberIndex"] = json!(1),
            "wrong-owner" => forged["propertyTypeEvidence"][0]["entityId"] = json!("b"),
            "duplicate" => {
                let row = forged["propertyTypeEvidence"][0].clone();
                forged["propertyTypeEvidence"]
                    .as_array_mut()
                    .unwrap()
                    .push(row);
            }
            "omitted-field" => forged["propertyTypeEvidence"] = json!([]),
            "candidate" => {
                forged["propertyTypeEvidence"][0]["candidateRelationshipIds"] = json!([])
            }
            "status" => {
                forged["propertyTypeEvidence"][0]["declarations"][0]["status"] = json!("resolved")
            }
            "sources" => {
                forged["propertyTypeEvidence"][0]["declarations"][0]["sources"] = json!([])
            }
            "global-citation" => {
                forged["propertyTypeEvidence"][0]["declarations"][0]["sources"][1]["endLine"] =
                    json!(9)
            }
            "label" => forged["presentation"]["members"][0]["label"] = json!("value: B"),
            "type-label" => forged["presentation"]["properties"][0]["typeLabel"] = json!("B"),
            "basis" => forged["presentation"]["properties"][0]["basis"] = json!("candidate"),
            "evidence-index" => forged["presentation"]["properties"][0]["evidenceIndex"] = json!(1),
            "explanation" => {
                forged["presentation"]["properties"][0]["explanation"] =
                    json!("Runtime type verified")
            }
            "source-count" => {
                forged["propertyTypeEvidence"][0]["declarations"][0]["sources"] =
                    json!(vec![source("annotation", 8); 33])
            }
            "property-count" => forged["propertyTypeEvidence"] = json!(vec![Value::Null; 65_537]),
            _ => forged["presentation"]["properties"][0]["candidateLabel"] = json!("Resolved type"),
        }
        assert!(validate_document(&forged).is_err(), "{mutation}");
    }
    for old in [
        document(bundle(vec![], vec![]), BTreeMap::new()),
        observations_document(),
        callee_document(),
    ] {
        for evidence in [true, false] {
            let mut forged = old.clone();
            if evidence {
                forged["propertyTypeEvidence"] = json!([]);
            } else {
                forged["presentation"]["properties"] = json!([]);
            }
            assert!(validate_document(&forged).is_err());
        }
    }
}

#[test]
fn v4_saved_property_claims_are_regrounded_after_reprojection_and_receipt_rehashing() {
    let (_temp, path) = saved_catalog_with_evidence(property_evidence());
    let report = serde_json::to_value(export(&path).unwrap()).unwrap();
    let model_path = std::path::Path::new(report["viewModel"].as_str().unwrap());
    let receipt_path = std::path::Path::new(report["viewReceipt"].as_str().unwrap());
    let original_model = std::fs::read(model_path).unwrap();
    let original_receipt = std::fs::read(receipt_path).unwrap();
    let baseline = read_view(model_path).unwrap();
    assert_eq!(
        baseline["propertyTypeEvidence"].as_array().unwrap().len(),
        2
    );
    for mutation in ["expression", "member-association", "proof-id"] {
        let mut forged = baseline.clone();
        match mutation {
            "expression" => {
                forged["propertyTypeEvidence"][0]["declarations"][0]["expression"] = json!("bytes");
            }
            "member-association" => {
                let first = forged["propertyTypeEvidence"][0]["declarations"].clone();
                forged["propertyTypeEvidence"][0]["declarations"] =
                    forged["propertyTypeEvidence"][1]["declarations"].clone();
                forged["propertyTypeEvidence"][1]["declarations"] = first;
            }
            _ => {
                let declaration = &mut forged["propertyTypeEvidence"][0]["declarations"][0];
                let id = declaration["annotationFactId"]
                    .as_str()
                    .unwrap()
                    .to_string();
                declaration["annotationFactId"] = json!("invented-proof");
                for source in declaration["sources"].as_array_mut().unwrap() {
                    if source["factId"] == id {
                        source["factId"] = json!("invented-proof");
                    }
                }
            }
        }
        reproject_v4(&mut forged);
        // Portable consistency cannot authenticate the saved annotation.
        validate_document(&forged).unwrap();
        let bytes = encoded(&forged).unwrap();
        let receipt = storage::receipt(&forged, &bytes).unwrap();
        std::fs::write(model_path, &bytes).unwrap();
        std::fs::write(receipt_path, &receipt).unwrap();
        assert!(crate::discovery::load(&path).is_err(), "{mutation}");
        assert!(export(&path).is_err(), "{mutation}");
        assert_eq!(std::fs::read(model_path).unwrap(), bytes);
        assert_eq!(std::fs::read(receipt_path).unwrap(), receipt);
        std::fs::write(model_path, &original_model).unwrap();
        std::fs::write(receipt_path, &original_receipt).unwrap();
        crate::discovery::load(&path).unwrap();
    }
}

#[test]
fn v3_class_callee_roundtrips_without_changing_the_embedded_bundle_or_inferring_a_type() {
    let model = callee_document();
    validate_document(&model).unwrap();
    assert!(baseline_version(&model).unwrap() == BaselineVersion::V3);
    assert_eq!(model["bundle"]["relationships"], json!([]));
    assert_eq!(model["bundle"]["coverage"]["relationships"], 0);
    assert_eq!(
        model["bundle"]["entities"][0]["members"][0]["signature"],
        "value"
    );
    let row = &model["relationshipObservations"][0];
    assert_eq!(row.as_object().unwrap().len(), 10);
    assert_eq!(row["id"], python_references::identity(row).unwrap());
    assert_eq!(
        model["presentation"]["relationships"][0]["arrow"],
        "dependency"
    );
    assert_eq!(
        model["presentation"]["relationships"][0]["label"],
        "static class-callee reference"
    );
    assert_eq!(
        model["presentation"]["members"][0]["relationshipIds"],
        json!([row["id"]])
    );
    let classes = index(rows(&model["presentation"], "classes").unwrap(), "entityId").unwrap();
    for id in ["a", "b"] {
        assert_eq!(classes[id]["relationshipIds"], json!([row["id"]]));
        assert_eq!(classes[id]["inheritanceIds"], json!([]));
        assert_eq!(classes[id]["baseIds"], json!([]));
    }
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("model.json");
    let manifest = batch_manifest(&model, &["a"]);
    let interpreted = compose(&model, &manifest, &"d".repeat(64), &"e".repeat(64)).unwrap();
    assert_eq!(interpreted["bundle"], model["bundle"]);
    assert_eq!(
        interpreted["relationshipObservations"],
        model["relationshipObservations"]
    );
    for document in [model, interpreted] {
        let bytes = serde_json::to_vec_pretty(&document).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        assert_eq!(read_view_capture(&path).unwrap(), (document, hash(&bytes)));
    }
}

#[test]
fn class_callee_is_v3_only_resolved_and_links_only_an_explicit_matching_field() {
    for member in [Value::Null, json!("value"), json!("other"), json!("run")] {
        let mut model = callee_document();
        let row = &mut model["relationshipObservations"][0];
        row["memberName"] = member.clone();
        row["id"] = json!(python_references::identity(row).unwrap());
        let id = row["id"].clone();
        reproject_v3(&mut model);
        validate_document(&model).unwrap();
        assert_eq!(
            model["presentation"]["members"][0]["relationshipIds"],
            if member == "value" {
                json!([id])
            } else {
                json!([])
            }
        );
        assert_eq!(
            model["presentation"]["members"][1]["relationshipIds"],
            json!([])
        );
    }
    for (version, policy) in [(LEGACY_VERSION, LEGACY_POLICY), (V2_VERSION, V2_POLICY)] {
        let mut old = callee_document();
        old["schemaVersion"] = json!(version);
        old["producerVersion"] = json!(policy);
        reproject_v2(&mut old);
        assert!(validate_document(&old).is_err(), "{version}");
    }
    for (key, value) in [
        ("kind", json!("unknown_callee")),
        ("targetId", Value::Null),
        ("targetId", json!("fn")),
        ("targetId", json!("missing")),
        ("targetSymbol", json!("app.routes.Other")),
        ("unresolvedReason", json!("target_not_declared")),
    ] {
        let mut invalid = callee_document();
        let row = &mut invalid["relationshipObservations"][0];
        row[key] = value;
        if row["targetId"].is_null() {
            row["unresolvedReason"] = json!("target_not_declared");
        }
        row["id"] = json!(python_references::identity(row).unwrap());
        reproject_v3(&mut invalid);
        assert!(validate_document(&invalid).is_err(), "{key}");
    }
}

#[test]
fn v3_requires_exact_policy_closed_fields_and_bounded_observations() {
    for policy in [LEGACY_POLICY, V2_POLICY, POLICY, "view-model-unknown"] {
        let mut invalid = callee_document();
        invalid["producerVersion"] = json!(policy);
        assert!(validate_document(&invalid).is_err(), "{policy}");
    }
    for key in ["interpretation", "relationshipObservations"] {
        let mut invalid = callee_document();
        invalid.as_object_mut().unwrap().remove(key);
        assert!(validate_document(&invalid).is_err(), "{key}");
    }
    for mutation in ["document", "row", "missing-member", "count", "language"] {
        let mut invalid = callee_document();
        match mutation {
            "document" => invalid["extra"] = Value::Null,
            "row" => invalid["relationshipObservations"][0]["extra"] = Value::Null,
            "missing-member" => {
                invalid["relationshipObservations"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("memberName");
            }
            "count" => invalid["relationshipObservations"] = json!(vec![Value::Null; 65_537]),
            _ => invalid["bundle"]["language"] = json!("javascript-typescript"),
        }
        assert!(validate_document(&invalid).is_err(), "{mutation}");
    }
}

#[test]
fn v2_observations_roundtrip_and_exhaust_effective_adjacency() {
    let model = observations_document();
    validate_document(&model).unwrap();
    assert_eq!(model.as_object().unwrap().len(), 7);
    assert_eq!(model["bundle"]["relationships"], json!([]));
    let projected = &model["presentation"];
    assert_eq!(rows(projected, "relationships").unwrap().len(), 3);
    assert_eq!(
        projected["relationships"][0]["label"],
        "declared attribute type"
    );
    assert_eq!(projected["relationships"][0]["arrow"], "dependency");
    assert!(text(&projected["relationships"][2], "boundaryLabel").contains("app.routes.B"));
    let classes = index(rows(projected, "classes").unwrap(), "entityId").unwrap();
    assert_eq!(rows(classes["a"], "relationshipIds").unwrap().len(), 3);
    assert_eq!(rows(classes["b"], "relationshipIds").unwrap().len(), 2);
    assert_eq!(
        rows(&projected["members"][0], "relationshipIds")
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        rows(&projected["members"][1], "relationshipIds")
            .unwrap()
            .len(),
        2
    );
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("model.json");
    let raw = serde_json::to_vec_pretty(&model).unwrap();
    std::fs::write(&path, &raw).unwrap();
    assert_eq!(read_view_capture(&path).unwrap(), (model, hash(&raw)));
}

#[test]
fn v2_observation_text_bounds_count_utf8_bytes_after_reidentification() {
    for text in ["x".repeat(4096), "\u{e9}".repeat(2048)] {
        for extra in ["", "x"] {
            for field in ["memberName", "factId"] {
                let mut model = observations_document();
                let row = &mut model["relationshipObservations"][0];
                let value = format!("{text}{extra}");
                assert_eq!(value.len(), 4096 + extra.len());
                if field == "factId" {
                    row["sources"][0]["factId"] = json!(value);
                } else {
                    row[field] = json!(value);
                }
                row["id"] = json!(python_references::identity(row).unwrap());
                reproject_v2(&mut model);
                assert_eq!(
                    validate_document(&model).is_ok(),
                    extra.is_empty(),
                    "{field}"
                );
                if extra.is_empty() {
                    let manifest = batch_manifest(&model, &["a"]);
                    let composed =
                        compose(&model, &manifest, &"d".repeat(64), &"e".repeat(64)).unwrap();
                    validate_document(&composed).unwrap();
                    assert_eq!(
                        composed["relationshipObservations"],
                        model["relationshipObservations"]
                    );
                }
            }
        }
    }
    // Labels are strings, not a separately capped observation field in JS.
    let mut model = observations_document();
    let row = &mut model["relationshipObservations"][0];
    row["label"] = json!("x".repeat(4097));
    row["id"] = json!(python_references::identity(row).unwrap());
    reproject_v2(&mut model);
    validate_document(&model).unwrap();
}

#[test]
fn method_parameter_type_arguments_do_not_link_same_named_fields_without_stores() {
    let mut model = observations_document();
    let mut row = observation("type_argument", Some("b"), None);
    row["sources"] = json!([source("method-annotation", 9)]);
    row["expression"] = json!("list[B]");
    row["id"] = json!(python_references::identity(&row).unwrap());
    model["relationshipObservations"] = json!([row]);
    reproject_v2(&mut model);
    validate_document(&model).unwrap();
    assert_eq!(
        model["bundle"]["entities"][0]["members"][0]["name"],
        "value"
    );
    assert_eq!(
        model["presentation"]["members"][0]["relationshipIds"],
        json!([])
    );
    assert_eq!(
        model["presentation"]["members"][1]["relationshipIds"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn v2_effective_inventory_keeps_frozen_bundle_edges_and_new_observations() {
    let mut model = observations_document();
    model["bundle"]["relationships"] = json!([{"id":"legacy-base","sourceId":"a","targetId":"b",
        "kind":"extends","label":"B","sources":[source("base", 1)]}]);
    model["bundle"]["coverage"]["relationships"] = json!(1);
    reproject_v2(&mut model);
    validate_document(&model).unwrap();
    let classes = index(rows(&model["presentation"], "classes").unwrap(), "entityId").unwrap();
    assert_eq!(classes["a"]["inheritanceIds"], json!(["legacy-base"]));
    assert_eq!(classes["a"]["baseIds"], json!(["b"]));
    assert_eq!(rows(classes["a"], "relationshipIds").unwrap().len(), 3);
    assert_eq!(
        rows(&model["presentation"], "relationships").unwrap().len(),
        4
    );
    assert_eq!(
        model["presentation"]["relationships"][0]["relationshipId"],
        "legacy-base"
    );
    let mut forged = model;
    forged["presentation"]["relationships"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert!(validate_document(&forged).is_err());
}

#[test]
fn v2_observation_contract_rejects_reidentified_invalid_claims() {
    let model = observations_document();
    for (key, invalid) in [
        ("sourceId", json!("fn")),
        ("targetId", json!("fn")),
        ("sourceId", json!("unknown")),
        ("targetId", json!("unknown")),
        ("targetSymbol", json!("wrong.symbol")),
        ("targetSymbol", json!("")),
        ("expression", json!("x".repeat(4097))),
        ("kind", json!("unknown")),
        ("unresolvedReason", json!("target_not_declared")),
        ("memberName", json!(false)),
    ] {
        let mut forged = model.clone();
        let row = &mut forged["relationshipObservations"][0];
        row[key] = invalid;
        row["id"] = json!(python_references::identity(row).unwrap());
        reproject_v2(&mut forged);
        assert!(validate_document(&forged).is_err(), "{key}");
    }
    for reason in [Value::Null, json!("unknown")] {
        let mut forged = model.clone();
        let row = &mut forged["relationshipObservations"][2];
        row["unresolvedReason"] = reason;
        row["id"] = json!(python_references::identity(row).unwrap());
        reproject_v2(&mut forged);
        assert!(validate_document(&forged).is_err());
    }
    let mut forged = model.clone();
    forged["relationshipObservations"][0]["id"] = json!("pyref_bad");
    assert!(validate_document(&forged).is_err());
    let mut forged = model.clone();
    let duplicate = forged["relationshipObservations"][0].clone();
    forged["relationshipObservations"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    reproject_v2(&mut forged);
    assert!(validate_document(&forged).is_err());
    let mut forged = model.clone();
    forged["bundle"]["relationships"] = json!([{
        "id":forged["relationshipObservations"][0]["id"],"sourceId":"a","targetId":"b",
        "kind":"extends","label":"B","sources":[source("annotation", 8)]}]);
    forged["bundle"]["coverage"]["relationships"] = json!(1);
    reproject_v2(&mut forged);
    assert!(validate_document(&forged).is_err());
    let mut forged = model;
    forged["bundle"]["language"] = json!("javascript-typescript");
    reproject_v2(&mut forged);
    assert!(validate_document(&forged).is_err());
}

#[test]
fn view_versions_require_exact_closed_shapes_and_observation_count_limits() {
    let model = observations_document();
    let mut forged = model.clone();
    forged
        .as_object_mut()
        .unwrap()
        .remove("relationshipObservations");
    assert!(validate_document(&forged).is_err());
    let mut forged = model.clone();
    forged["producerVersion"] = json!(LEGACY_POLICY);
    assert!(validate_document(&forged).is_err());
    let mut forged = model.clone();
    forged["relationshipObservations"][0]["unknown"] = Value::Null;
    assert!(validate_document(&forged).is_err());
    let mut forged = model.clone();
    forged["relationshipObservations"][0]
        .as_object_mut()
        .unwrap()
        .remove("memberName");
    assert!(validate_document(&forged).is_err());
    let mut forged = model;
    forged["relationshipObservations"] = json!(vec![Value::Null; 65_537]);
    assert!(validate_document(&forged)
        .unwrap_err()
        .contains("65536 items"));
    let mut legacy = document(bundle(vec![], vec![]), BTreeMap::new());
    legacy["relationshipObservations"] = json!([]);
    assert!(validate_document(&legacy).is_err());
}

#[test]
fn v2_citations_share_the_bundle_file_allowlist_and_global_fact_identity() {
    let model = observations_document();
    for sources in [
        json!([]),
        json!(vec![source("annotation", 8); 33]),
        json!([source("annotation", 8), source("annotation", 8)]),
        json!([source("a", 8)]),
        json!([source("method-annotation", 8)]),
        json!([{"factId":"proof","path":"unknown.py","line":8,"endLine":8}]),
    ] {
        let mut forged = model.clone();
        let row = &mut forged["relationshipObservations"][0];
        row["sources"] = sources;
        row["id"] = json!(python_references::identity(row).unwrap());
        reproject_v2(&mut forged);
        assert!(validate_document(&forged).is_err());
    }
}

#[test]
fn v2_all_kinds_and_unresolved_reasons_are_producer_presented() {
    for kind in &[
        "parameter_type",
        "return_type",
        "attribute_type",
        "base_type",
        "type_argument",
        "stores_parameter",
    ] {
        for reason in python_references::REASONS {
            let mut model = observations_document();
            let mut row = observation(kind, None, None);
            row["unresolvedReason"] = json!(reason);
            row["id"] = json!(python_references::identity(&row).unwrap());
            model["relationshipObservations"] = json!([row]);
            reproject_v2(&mut model);
            validate_document(&model).unwrap();
            assert_eq!(
                model["presentation"]["relationships"][0]["category"],
                "relationship"
            );
            assert_eq!(
                model["presentation"]["relationships"][0]["arrow"],
                if *kind == "stores_parameter" {
                    "association"
                } else {
                    "dependency"
                }
            );
            if *reason == "missing_extraction" {
                assert!(
                    text(&model["presentation"]["relationships"][0], "boundaryLabel")
                        .contains("Declaration unavailable: source extraction failed")
                );
            }
        }
    }
}

#[test]
fn all_versions_baseline_and_interpreted_portable_readers_preserve_exact_documents() {
    let legacy = document(
        bundle(vec![entity("a", "class", "A", None, 1)], vec![]),
        BTreeMap::new(),
    );
    assert_eq!(legacy.as_object().unwrap().len(), 6);
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("model.json");
    for baseline in [
        legacy.clone(),
        observations_document(),
        callee_document(),
        property_document(),
    ] {
        let mut manifest = batch_manifest(&baseline, &["a"]);
        if baseline["schemaVersion"] != LEGACY_VERSION {
            manifest["entityOverrides"][0]["evidenceIds"] = json!(["annotation"]);
        }
        let interpreted = compose(&baseline, &manifest, &"d".repeat(64), &"e".repeat(64)).unwrap();
        assert_eq!(interpreted["bundle"], baseline["bundle"]);
        assert_eq!(
            interpreted["relationshipObservations"],
            baseline["relationshipObservations"]
        );
        assert_eq!(
            interpreted["presentation"]["relationships"],
            baseline["presentation"]["relationships"]
        );
        assert_eq!(
            interpreted["propertyTypeEvidence"],
            baseline["propertyTypeEvidence"]
        );
        assert_eq!(
            interpreted["presentation"]["properties"],
            baseline["presentation"]["properties"]
        );
        assert_eq!(
            interpreted["presentation"]["members"],
            baseline["presentation"]["members"]
        );
        for model in [baseline, interpreted] {
            let raw = serde_json::to_vec_pretty(&model).unwrap();
            std::fs::write(&path, &raw).unwrap();
            assert_eq!(read_view_capture(&path).unwrap(), (model, hash(&raw)));
        }
    }
    let manifest = batch_manifest(&legacy, &["a"]);
    let mut upgraded = legacy;
    upgraded["schemaVersion"] = json!(V3_VERSION);
    upgraded["producerVersion"] = json!(V3_POLICY);
    upgraded["relationshipObservations"] = json!([]);
    reproject_v3(&mut upgraded);
    validate_document(&upgraded).unwrap();
    assert!(compose(&upgraded, &manifest, &"d".repeat(64), &"e".repeat(64)).is_err());
}

#[test]
fn v4_export_preserves_explorer_v1_v2_v3_bytes_receipts_and_mtimes() {
    let (_temp, path) = saved_catalog();
    crate::explorer::export(&path).unwrap();
    let store = crate::discovery::load(&path).unwrap();
    let mut previous = Vec::new();
    for (name, version) in [
        ("view-model", BaselineVersion::V1),
        ("view-model-v2", BaselineVersion::V2),
        ("view-model-v3", BaselineVersion::V3),
    ] {
        let canonical = canonical_version(
            &store.catalog,
            &store.evidence,
            &hash(&std::fs::read(path.join("catalog.json")).unwrap()),
            &hash(&std::fs::read(path.join("evidence.json")).unwrap()),
            store.explorer.as_ref(),
            version,
        )
        .unwrap();
        let slot = path.join("views").join(name);
        std::fs::create_dir_all(&slot).unwrap();
        std::fs::write(slot.join("model.json"), &canonical.bytes).unwrap();
        std::fs::write(
            slot.join("receipt.json"),
            storage::receipt(&canonical.document, &canonical.bytes).unwrap(),
        )
        .unwrap();
        previous.push((slot, canonical));
    }
    assert!(crate::discovery::load(&path).unwrap().view_model.is_none());
    let old: Vec<_> = [
        "views/explorer/bundle.json",
        "views/explorer/receipt.json",
        "views/view-model/model.json",
        "views/view-model/receipt.json",
        "views/view-model-v2/model.json",
        "views/view-model-v2/receipt.json",
        "views/view-model-v3/model.json",
        "views/view-model-v3/receipt.json",
    ]
    .into_iter()
    .map(|name| {
        let file = path.join(name);
        (
            file.clone(),
            std::fs::read(&file).unwrap(),
            std::fs::metadata(file).unwrap().modified().unwrap(),
        )
    })
    .collect();
    let mut current = None;
    for reused in [false, true] {
        let report = serde_json::to_value(export(&path).unwrap()).unwrap();
        assert_eq!(report["reused"], reused);
        assert_eq!(
            report["viewModel"],
            json!(path.join("views/view-model-v4/model.json"))
        );
        let store = crate::discovery::load(&path).unwrap();
        assert_eq!(
            store.view_model.as_ref().unwrap().document["schemaVersion"],
            VERSION
        );
        for (file, bytes, modified) in &old {
            assert_eq!(&std::fs::read(file).unwrap(), bytes);
            assert_eq!(
                &std::fs::metadata(file).unwrap().modified().unwrap(),
                modified
            );
        }
        let state: Vec<_> = ["model.json", "receipt.json"]
            .into_iter()
            .map(|name| {
                let file = path.join("views/view-model-v4").join(name);
                (
                    std::fs::read(&file).unwrap(),
                    std::fs::metadata(file).unwrap().modified().unwrap(),
                )
            })
            .collect();
        if let Some(previous) = &current {
            assert_eq!(&state, previous);
        }
        current = Some(state);
    }
    let newest = read_view(&path.join("views/view-model-v4/model.json")).unwrap();
    let newest_bytes = encoded(&newest).unwrap();
    let current_slot: Vec<_> = ["model.json", "receipt.json"]
        .into_iter()
        .map(|name| {
            let file = path.join("views/view-model-v4").join(name);
            let bytes = std::fs::read(&file).unwrap();
            let modified = std::fs::metadata(&file).unwrap().modified().unwrap();
            (file, bytes, modified)
        })
        .collect();
    for (slot, canonical) in &previous {
        let mut forged = canonical.document.clone();
        forged["presentation"]["entities"][0]["label"] = json!("Forged historical label");
        let bytes = encoded(&forged).unwrap();
        for (model, bytes) in [(&forged, &bytes), (&newest, &newest_bytes)] {
            std::fs::write(slot.join("model.json"), bytes).unwrap();
            let receipt = storage::receipt(model, bytes).unwrap();
            std::fs::write(slot.join("receipt.json"), &receipt).unwrap();
            assert!(crate::discovery::load(&path).is_err());
            assert!(export(&path).is_err());
            assert_eq!(std::fs::read(slot.join("model.json")).unwrap(), *bytes);
            assert_eq!(std::fs::read(slot.join("receipt.json")).unwrap(), receipt);
            for (file, bytes, modified) in &current_slot {
                assert_eq!(&std::fs::read(file).unwrap(), bytes);
                assert_eq!(
                    &std::fs::metadata(file).unwrap().modified().unwrap(),
                    modified
                );
            }
        }
        std::fs::write(slot.join("model.json"), &canonical.bytes).unwrap();
        std::fs::write(
            slot.join("receipt.json"),
            storage::receipt(&canonical.document, &canonical.bytes).unwrap(),
        )
        .unwrap();
        crate::discovery::load(&path).unwrap();
    }
    // Valid historical bytes cannot occupy the new slot either.
    for (_, canonical) in previous {
        let slot = path.join("views/view-model-v4");
        std::fs::write(slot.join("model.json"), &canonical.bytes).unwrap();
        let receipt = storage::receipt(&canonical.document, &canonical.bytes).unwrap();
        std::fs::write(slot.join("receipt.json"), &receipt).unwrap();
        assert!(crate::discovery::load(&path).is_err());
        assert!(export(&path).is_err());
        assert_eq!(
            std::fs::read(slot.join("model.json")).unwrap(),
            canonical.bytes
        );
        assert_eq!(std::fs::read(slot.join("receipt.json")).unwrap(), receipt);
    }
}

#[test]
fn saved_python_observations_are_derived_and_regrounded_not_just_rehashed() {
    let mut evidence = evidence();
    evidence.facts[0].value = "app.routes".into();
    for (id, kind, symbol, line, end_line, value) in [
        ("class-a", "class", "app.routes.A", 30, 40, "A"),
        ("class-b", "class", "app.routes.B", 50, 60, "B"),
        ("method-a", "function", "app.routes.A.run", 31, 35, "run"),
        (
            "parameter-a",
            "parameter",
            "app.routes.A.run.value",
            31,
            31,
            "value",
        ),
        (
            "type-a",
            "parameter_annotation",
            "app.routes.A.run.value",
            31,
            31,
            "B",
        ),
    ] {
        evidence.facts.push(Fact {
            id: id.into(),
            kind: kind.into(),
            path: "app/routes.py".into(),
            symbol: symbol.into(),
            line,
            end_line,
            value: value.into(),
        });
    }
    let (_temp, path) = saved_catalog_with_evidence(evidence);
    let report = serde_json::to_value(export(&path).unwrap()).unwrap();
    let model_path = std::path::Path::new(report["viewModel"].as_str().unwrap());
    let receipt_path = std::path::Path::new(report["viewReceipt"].as_str().unwrap());
    let mut model = read_view(model_path).unwrap();
    assert_eq!(model["schemaVersion"], VERSION);
    let observations = rows(&model, "relationshipObservations").unwrap();
    assert_eq!(observations.len(), 1);
    assert_eq!(observations[0]["kind"], "parameter_type");
    assert_eq!(observations[0]["targetSymbol"], "app.routes.B");
    assert!(observations[0]["targetId"].is_string());
    assert_eq!(observations[0]["memberName"], "value");
    let id = observations[0]["id"].clone();
    assert!(rows(&model["presentation"], "members")
        .unwrap()
        .iter()
        .any(|m| m["relationshipIds"].as_array().unwrap().contains(&id)));
    let row = &mut model["relationshipObservations"][0];
    row["expression"] = json!("ForgedShape");
    row["id"] = json!(python_references::identity(row).unwrap());
    // Preserve real API receiver claims while rebuilding the effective graph.
    let evidence = crate::discovery::load(&path).unwrap();
    let receivers = presentation::receivers(&evidence.catalog, &evidence.evidence).unwrap();
    let effective: Vec<_> = rows(&model["bundle"], "relationships")
        .unwrap()
        .iter()
        .chain(rows(&model, "relationshipObservations").unwrap())
        .cloned()
        .collect();
    model["presentation"] =
        presentation::build_v3(&model["bundle"], &receivers, &effective).unwrap();
    let mut projected = model["presentation"].take();
    property_types::present(
        &model["bundle"],
        rows(&model, "propertyTypeEvidence").unwrap(),
        &mut projected,
    )
    .unwrap();
    model["presentation"] = projected;
    validate_document(&model).unwrap(); // Portable consistency is not authenticity.
    let bytes = encoded(&model).unwrap();
    std::fs::write(model_path, &bytes).unwrap();
    std::fs::write(receipt_path, storage::receipt(&model, &bytes).unwrap()).unwrap();
    assert!(crate::discovery::load(&path).is_err());
    assert!(export(&path).is_err());
}

#[test]
fn v4_reidentified_callee_expression_member_and_proofs_require_saved_fact_grounding() {
    let mut evidence = evidence();
    evidence.facts.clear();
    for (id, kind, symbol, line, end_line, value) in [
        ("module", "module", "app.routes", 1, 1, "app.routes"),
        ("target", "class", "app.routes.B", 2, 4, "B"),
        ("owner", "class", "app.routes.A", 10, 90, "A"),
        ("method", "function", "app.routes.A.run", 12, 80, "run"),
        (
            "signature",
            "signature",
            "app.routes.A.run",
            12,
            80,
            r#"{"positional":["self"],"keywordOnly":[],"positionalOnly":0}"#,
        ),
        ("self", "parameter", "app.routes.A.run.self", 12, 12, "self"),
        ("call", "call", "app.routes.A.run", 20, 20, "B()"),
        (
            "store",
            "binding",
            "app.routes.A.run",
            20,
            20,
            r#"{"source":"B()","target":"self.value"}"#,
        ),
    ] {
        evidence.facts.push(Fact {
            id: id.into(),
            kind: kind.into(),
            path: "app/routes.py".into(),
            symbol: symbol.into(),
            line,
            end_line,
            value: value.into(),
        });
    }
    let (_temp, path) = saved_catalog_with_evidence(evidence);
    let report = serde_json::to_value(export(&path).unwrap()).unwrap();
    let model_path = std::path::Path::new(report["viewModel"].as_str().unwrap());
    let receipt_path = std::path::Path::new(report["viewReceipt"].as_str().unwrap());
    let baseline = read_view(model_path).unwrap();
    let store = crate::discovery::load(&path).unwrap();
    let catalog_sha = hash(&std::fs::read(path.join("catalog.json")).unwrap());
    let evidence_sha = hash(&std::fs::read(path.join("evidence.json")).unwrap());
    for version in [
        BaselineVersion::V1,
        BaselineVersion::V2,
        BaselineVersion::V3,
    ] {
        let historical = build_version(
            &store.catalog,
            &store.evidence,
            &catalog_sha,
            &evidence_sha,
            version,
        )
        .unwrap();
        assert!(baseline_version(&historical).unwrap() == version);
        assert_eq!(historical["bundle"], baseline["bundle"]);
        assert_eq!(historical["input"], baseline["input"]);
        if version == BaselineVersion::V1 {
            assert!(historical.get("relationshipObservations").is_none());
        } else if version == BaselineVersion::V2 {
            assert!(rows(&historical, "relationshipObservations")
                .unwrap()
                .iter()
                .all(|row| row["kind"] != "class_callee"));
        } else {
            assert_eq!(
                historical["relationshipObservations"],
                baseline["relationshipObservations"]
            );
            assert!(historical.get("propertyTypeEvidence").is_none());
            assert!(historical["presentation"].get("properties").is_none());
        }
    }
    let position = rows(&baseline, "relationshipObservations")
        .unwrap()
        .iter()
        .position(|row| row["kind"] == "class_callee")
        .expect("saved direct class call must produce a v3 observation");
    assert_eq!(
        baseline["relationshipObservations"][position]["memberName"],
        "value"
    );
    assert!(
        rows(&baseline["relationshipObservations"][position], "sources")
            .unwrap()
            .len()
            > 1
    );
    let original_model = std::fs::read(model_path).unwrap();
    let original_receipt = std::fs::read(receipt_path).unwrap();
    for mutation in ["expression", "memberName", "proofs"] {
        let mut forged = baseline.clone();
        let row = &mut forged["relationshipObservations"][position];
        match mutation {
            "expression" => row["expression"] = json!("Other()"),
            "memberName" => row["memberName"] = json!("other"),
            _ => row["sources"] = json!([row["sources"][0]]),
        }
        row["id"] = json!(python_references::identity(row).unwrap());
        let effective: Vec<_> = rows(&forged["bundle"], "relationships")
            .unwrap()
            .iter()
            .chain(rows(&forged, "relationshipObservations").unwrap())
            .cloned()
            .collect();
        forged["propertyTypeEvidence"] =
            json!(property_types::derive(&store.evidence, &forged["bundle"], &effective).unwrap());
        reproject_v4(&mut forged);
        validate_document(&forged).unwrap();
        let bytes = encoded(&forged).unwrap();
        let receipt = storage::receipt(&forged, &bytes).unwrap();
        std::fs::write(model_path, &bytes).unwrap();
        std::fs::write(receipt_path, &receipt).unwrap();
        assert!(crate::discovery::load(&path).is_err(), "{mutation}");
        assert!(export(&path).is_err(), "{mutation}");
        assert_eq!(std::fs::read(model_path).unwrap(), bytes);
        assert_eq!(std::fs::read(receipt_path).unwrap(), receipt);
        std::fs::write(model_path, &original_model).unwrap();
        std::fs::write(receipt_path, &original_receipt).unwrap();
        crate::discovery::load(&path).unwrap();
    }
}
