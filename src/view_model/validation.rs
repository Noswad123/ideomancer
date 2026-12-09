use super::*;

pub(super) fn sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub(super) fn keys(value: &Value, expected: &str) -> Result<(), String> {
    let object = value
        .as_object()
        .ok_or("View contract requires an object")?;
    let fields: BTreeSet<_> = expected.split_whitespace().collect();
    if object.len() != fields.len() || object.keys().any(|k| !fields.contains(k.as_str())) {
        return Err(format!("View object fields must be exactly: {expected}"));
    }
    Ok(())
}

pub(super) fn string(value: &Value, empty: bool) -> Result<&str, String> {
    value
        .as_str()
        .filter(|s| {
            (empty || !s.is_empty())
                && s.len() <= MAX_BYTES
                && !s.chars().any(
                    |c| matches!(c,'\u{0}'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{7f}'),
                )
        })
        .ok_or_else(|| "Invalid view text".into())
}

fn path(value: &Value, empty: bool) -> Result<&str, String> {
    let s = bundle_text(value, 4096, empty)?;
    if s.len() > 4096
        || !(empty && s.is_empty()
            || !s.contains(['\\', ':'])
                && !s.chars().any(char::is_control)
                && s.split('/').all(|p| !matches!(p, "" | "." | "..")))
    {
        return Err("Unsafe view source path".into());
    }
    Ok(s)
}

pub(super) fn source(value: &Value, files: &BTreeMap<&str, &Value>) -> Result<(), String> {
    keys(value, "factId path line endLine")?;
    bundle_text(&value["factId"], 4096, false)?;
    if !files.contains_key(path(&value["path"], false)?) {
        return Err("Unknown source file".into());
    }
    let line = value["line"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= 2_147_483_647)
        .ok_or("Invalid source line")?;
    if value["endLine"]
        .as_u64()
        .is_none_or(|n| n < line || n > 2_147_483_647)
    {
        return Err("Invalid source range".into());
    }
    Ok(())
}

fn reference<'a>(
    value: &Value,
    entities: &BTreeMap<&str, &'a Value>,
    nullable: bool,
) -> Result<Option<&'a Value>, String> {
    if nullable && value.is_null() {
        return Ok(None);
    }
    let id = bundle_text(value, 4096, false)?;
    entities
        .get(id)
        .copied()
        .map(Some)
        .ok_or_else(|| "Unknown entity reference".into())
}

fn unique_strings(value: &Value) -> Result<BTreeSet<&str>, String> {
    let entries = value.as_array().ok_or("Expected reference array")?;
    let mut seen = BTreeSet::new();
    for id in entries {
        if !seen.insert(string(id, false)?) {
            return Err("Duplicate reference".into());
        }
    }
    Ok(seen)
}

// These limits belong to the unchanged embedded explorer reader protocol, not
// to presentation IDs (whose source-derived group keys may be longer).
fn bundle_text(value: &Value, max: usize, empty: bool) -> Result<&str, String> {
    let text = string(value, empty)?;
    if text.encode_utf16().count() > max {
        return Err(format!("Embedded explorer text exceeds {max} UTF-16 units"));
    }
    Ok(text)
}

fn bundle_array(value: &Value, max: usize) -> Result<&[Value], String> {
    let entries = value.as_array().ok_or("Expected embedded explorer array")?;
    if entries.len() > max {
        return Err(format!("Embedded explorer array exceeds {max} items"));
    }
    Ok(entries)
}

fn bundle_strings(value: &Value, max: usize) -> Result<BTreeSet<&str>, String> {
    for id in bundle_array(value, max)? {
        bundle_text(id, 4096, false)?;
    }
    unique_strings(value)
}

pub(super) fn bundle(value: &Value) -> Result<(), String> {
    if encoded(value)?.len() > 16 * 1024 * 1024 {
        return Err("Embedded explorer bundle exceeds its unchanged 16 MiB limit".into());
    }
    keys(value,"schemaVersion exporterVersion projectName snapshotId extractorVersion language complete warnings files entities calls relationships diagrams diagnostics coverage")?;
    for key in [
        "warnings",
        "files",
        "entities",
        "calls",
        "relationships",
        "diagnostics",
        "diagrams",
    ] {
        let entries = bundle_array(&value[key], if key == "diagrams" { 128 } else { 100_000 })?;
        if matches!(key, "entities" | "calls" | "relationships" | "diagrams") {
            for entry in entries {
                bundle_text(&entry["id"], 4096, false)?;
            }
        }
    }
    if value["schemaVersion"] != "ideomancer.explorer.v1"
        || value["exporterVersion"] != "explorer-1"
        || !matches!(text(value, "language"), "python" | "javascript-typescript")
        || !value["complete"].is_boolean()
    {
        return Err("Unsupported embedded explorer bundle".into());
    }
    for key in ["projectName", "snapshotId", "extractorVersion"] {
        bundle_text(&value[key], 4096, false)?;
    }
    for row in rows(value, "warnings")? {
        string(row, true)?;
    }
    let files = index(rows(value, "files")?, "path")?;
    for file in files.values() {
        keys(file, "path sha256")?;
        path(&file["path"], false)?;
        if !sha(text(file, "sha256")) {
            return Err("Invalid file SHA-256".into());
        }
    }
    let entities = index(rows(value, "entities")?, "id")?;
    let diagrams = index(rows(value, "diagrams")?, "id")?;
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut total_members = 0usize;
    for entity in entities.values() {
        keys(entity,"id kind name symbol source role ownerId catalogId diagramIds members httpMethod routePath")?;
        let kind = text(entity, "kind");
        if !matches!(kind, "class" | "callable" | "api" | "module") {
            return Err("Unsupported entity kind".into());
        }
        *counts.entry(kind).or_default() += 1;
        for key in ["name", "symbol"] {
            string(&entity[key], true)?;
        }
        for key in ["role", "httpMethod", "routePath"] {
            if !entity[key].is_null() {
                string(&entity[key], true)?;
            }
        }
        if !entity["catalogId"].is_null() {
            bundle_text(&entity["catalogId"], 4096, false)?;
        }
        source(&entity["source"], &files)?;
        reference(&entity["ownerId"], &entities, true)?;
        for id in bundle_strings(&entity["diagramIds"], 128)? {
            if !diagrams.contains_key(id) {
                return Err("Unknown diagram reference".into());
            }
        }
        let members = bundle_array(&entity["members"], 100_000)?;
        total_members = total_members.saturating_add(members.len());
        if total_members > 100_000 {
            return Err("Embedded explorer total members exceed 100000".into());
        }
        for member in members {
            keys(member, "name kind signature source")?;
            if !matches!(text(member, "kind"), "field" | "method") {
                return Err("Unsupported member kind".into());
            }
            string(&member["name"], true)?;
            string(&member["signature"], true)?;
            if !member["source"].is_null() {
                source(&member["source"], &files)?;
            }
        }
    }
    for call in index(rows(value, "calls")?, "id")?.values() {
        keys(call, "id ownerId expression source")?;
        reference(&call["ownerId"], &entities, true)?;
        string(&call["expression"], true)?;
        source(&call["source"], &files)?;
    }
    for relationship in index(rows(value, "relationships")?, "id")?.values() {
        keys(relationship, "id sourceId targetId kind label sources")?;
        let from = reference(&relationship["sourceId"], &entities, false)?.unwrap();
        let to = reference(&relationship["targetId"], &entities, true)?;
        if from["kind"] != "class" || to.is_some_and(|e| e["kind"] != "class") {
            return Err("Relationship endpoint must be a class or explicit boundary".into());
        }
        bundle_text(&relationship["kind"], 256, false)?;
        string(&relationship["label"], true)?;
        for citation in bundle_array(&relationship["sources"], 100_000)? {
            source(citation, &files)?;
        }
    }
    if diagrams.len() > 128 {
        return Err("Too many embedded diagrams".into());
    }
    for diagram in diagrams.values() {
        keys(diagram, "id title kind entityIds mermaid")?;
        if diagram["kind"] != "class" {
            return Err("Unsupported diagram kind".into());
        }
        string(&diagram["title"], true)?;
        string(&diagram["mermaid"], true)?;
        let ids = bundle_strings(&diagram["entityIds"], 44)?;
        if ids.len() > 44
            || ids
                .iter()
                .any(|id| entities.get(id).is_none_or(|e| e["kind"] != "class"))
        {
            return Err("Invalid diagram membership".into());
        }
    }
    for row in rows(value, "diagnostics")? {
        keys(row, "code path message")?;
        bundle_text(&row["code"], 256, false)?;
        path(&row["path"], true)?;
        string(&row["message"], true)?;
    }
    keys(
        &value["coverage"],
        "classes callables apis modules calls relationships diagrams",
    )?;
    for (key, count) in [
        ("classes", *counts.get("class").unwrap_or(&0)),
        ("callables", *counts.get("callable").unwrap_or(&0)),
        ("apis", *counts.get("api").unwrap_or(&0)),
        ("modules", *counts.get("module").unwrap_or(&0)),
        ("calls", rows(value, "calls")?.len()),
        ("relationships", rows(value, "relationships")?.len()),
        ("diagrams", diagrams.len()),
    ] {
        if count > 2_147_483_647 || value["coverage"][key].as_u64() != Some(count as u64) {
            return Err("Incorrect bundle coverage".into());
        }
    }
    let mut citations = BTreeMap::new();
    let mut all_sources = Vec::new();
    for entity in entities.values() {
        all_sources.push(&entity["source"]);
        for member in rows(entity, "members")? {
            if !member["source"].is_null() {
                all_sources.push(&member["source"]);
            }
        }
    }
    for call in rows(value, "calls")? {
        all_sources.push(&call["source"]);
    }
    for relationship in rows(value, "relationships")? {
        all_sources.extend(rows(relationship, "sources")?);
    }
    for citation in all_sources {
        if citations
            .insert(text(citation, "factId"), citation)
            .is_some_and(|old| old != citation)
        {
            return Err("A fact ID has conflicting source citations".into());
        }
    }
    Ok(())
}

pub(super) fn budget(value: &Value) -> Result<(), String> {
    let mut entries = 0usize;
    let mut stack = vec![(value, 0usize)];
    while let Some((item, depth)) = stack.pop() {
        if depth > 64 {
            return Err("View document exceeds nesting limit".into());
        }
        match item {
            Value::Array(a) => {
                entries = entries.saturating_add(a.len());
                stack.extend(a.iter().map(|v| (v, depth + 1)));
            }
            Value::Object(o) => {
                entries = entries.saturating_add(o.len());
                stack.extend(o.values().map(|v| (v, depth + 1)));
            }
            Value::String(_) => {
                string(item, true)?;
            }
            _ => {}
        }
        if entries > MAX_ENTRIES {
            return Err("View document exceeds aggregate 1,000,000 container entries/references; nothing was truncated".into());
        }
    }
    encoded(value)?;
    Ok(())
}

pub(crate) fn validate_document(value: &Value) -> Result<(), String> {
    budget(value)?;
    let version = document_version(value)?;
    let v2 = version != BaselineVersion::V1;
    keys(
        value,
        if version == BaselineVersion::V4 {
            "schemaVersion producerVersion input bundle presentation interpretation relationshipObservations propertyTypeEvidence"
        } else if v2 {
            "schemaVersion producerVersion input bundle presentation interpretation relationshipObservations"
        } else {
            "schemaVersion producerVersion input bundle presentation interpretation"
        },
    )?;
    keys(
        &value["input"],
        "snapshotId extractorVersion catalogSha256 evidenceSha256 bundleSha256",
    )?;
    for key in ["catalogSha256", "evidenceSha256", "bundleSha256"] {
        if !sha(text(&value["input"], key)) {
            return Err("Invalid view input SHA-256".into());
        }
    }
    bundle(&value["bundle"])?;
    if v2 {
        observations(value, version)?;
    }
    if version == BaselineVersion::V4 {
        property_types::validate(value)?;
    }
    for key in ["snapshotId", "extractorVersion"] {
        if value["input"][key] != value["bundle"][key] {
            return Err("View input metadata mismatch".into());
        }
    }
    if value["input"]["bundleSha256"] != hash(&encoded(&value["bundle"])?) {
        return Err("Embedded bundle hash mismatch".into());
    }
    keys(
        &value["presentation"],
        if version == BaselineVersion::V4 {
            "entities members groups navigation relationships classes properties"
        } else {
            "entities members groups navigation relationships classes"
        },
    )?;
    for key in ["entities", "groups"] {
        for row in rows(&value["presentation"], key)? {
            string(&row["label"], false)?;
        }
    }
    for node in rows(&value["presentation"]["navigation"], "nodes")? {
        string(&node["label"], false)?;
    }
    let entities = index(rows(&value["bundle"], "entities")?, "id")?;
    // Portable documents omit raw route fact bodies. Their receiver/proof IDs
    // remain claims, not authenticated evidence. Recomposition checks lexical
    // membership and presentation; validate_slot additionally regrounds all of
    // these claims against the verified saved catalog and whole Evidence.
    let mut receivers = presentation::Receivers::new();
    let mut covered = BTreeSet::new();
    let groups = index(rows(&value["presentation"], "groups")?, "id")?;
    for group in groups.values() {
        keys(
            group,
            "id kind label path scopeLabel entityIds basis evidenceIds description",
        )?;
        let members = unique_strings(&group["entityIds"])?;
        if members.is_empty() {
            return Err("Empty API group".into());
        }
        let proof = unique_strings(&group["evidenceIds"])?;
        let receiver = if group["kind"] == "receiver" {
            let identity: Value = serde_json::from_str(text(group, "id"))
                .map_err(|_| "Invalid receiver group identity")?;
            let parts = identity
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or("Invalid receiver group identity")?;
            if parts[0] != "receiver" || parts[1] != group["path"] || proof.is_empty() {
                return Err("Invalid receiver group proof".into());
            }
            let receiver = parts[3]
                .as_str()
                .filter(|r| presentation::receiver_valid(r))
                .ok_or("Invalid receiver")?;
            Some(receiver.to_string())
        } else if group["kind"] == "file" && proof.is_empty() {
            None
        } else {
            return Err("Unsupported API group kind or proof".into());
        };
        for id in members {
            let entity = entities
                .get(id)
                .filter(|e| e["kind"] == "api" && e["source"]["path"] == group["path"])
                .ok_or("Invalid API group member")?;
            if !covered.insert(id) {
                return Err("API appears in multiple groups".into());
            }
            if let Some(receiver) = &receiver {
                receivers.insert(
                    text(entity, "id").into(),
                    (
                        receiver.clone(),
                        proof.iter().map(|s| s.to_string()).collect(),
                    ),
                );
            }
        }
    }
    if entities.values().filter(|e| e["kind"] == "api").count() != covered.len() {
        return Err("API groups do not cover the full inventory".into());
    }
    let mut expected = if v2 {
        let effective: Vec<_> = rows(&value["bundle"], "relationships")?
            .iter()
            .chain(rows(value, "relationshipObservations")?)
            .cloned()
            .collect();
        if matches!(version, BaselineVersion::V3 | BaselineVersion::V4) {
            presentation::build_v3(&value["bundle"], &receivers, &effective)?
        } else {
            presentation::build_with_relationships(&value["bundle"], &receivers, &effective)?
        }
    } else {
        presentation::build(&value["bundle"], &receivers)?
    };
    if version == BaselineVersion::V4 {
        property_types::present(
            &value["bundle"],
            rows(value, "propertyTypeEvidence")?,
            &mut expected,
        )?;
    }
    let mut baseline = value.clone();
    baseline["presentation"] = expected;
    baseline["interpretation"] = Value::Null;
    if value["interpretation"].is_null() {
        if baseline != *value {
            return Err(
                "Presentation does not match producer identities, memberships, links or policy"
                    .into(),
            );
        }
    } else {
        let interpretation = &value["interpretation"];
        keys(interpretation, "manifest requestSha256 packetSha256 status")?;
        if interpretation["status"] != "draft"
            || !sha(text(interpretation, "requestSha256"))
            || !sha(text(interpretation, "packetSha256"))
        {
            return Err("Invalid draft interpretation metadata".into());
        }
        apply_manifest(&mut baseline, &interpretation["manifest"])?;
        batches::check_hashes(
            &interpretation["manifest"],
            text(interpretation, "requestSha256"),
            text(interpretation, "packetSha256"),
        )?;
        baseline["interpretation"] = interpretation.clone();
        if baseline != *value {
            return Err(
                "Interpreted document differs from validated manifest recomposition".into(),
            );
        }
    }
    Ok(())
}

fn observations(document: &Value, version: BaselineVersion) -> Result<(), String> {
    let bundle = &document["bundle"];
    let files = index(rows(bundle, "files")?, "path")?;
    let entities = index(rows(bundle, "entities")?, "id")?;
    let mut ids: BTreeSet<_> = rows(bundle, "relationships")?
        .iter()
        .map(|r| text(r, "id"))
        .collect();
    let mut citations = BTreeMap::new();
    for entity in entities.values() {
        citations.insert(text(&entity["source"], "factId"), &entity["source"]);
        for member in rows(entity, "members")? {
            if !member["source"].is_null() {
                citations.insert(text(&member["source"], "factId"), &member["source"]);
            }
        }
    }
    for call in rows(bundle, "calls")? {
        citations.insert(text(&call["source"], "factId"), &call["source"]);
    }
    for relationship in rows(bundle, "relationships")? {
        for citation in rows(relationship, "sources")? {
            citations.insert(text(citation, "factId"), citation);
        }
    }
    let observations = bundle_array(&document["relationshipObservations"], 65_536)?;
    if bundle["language"] != "python" && !observations.is_empty() {
        return Err("Python relationship observations require a Python bundle".into());
    }
    for row in observations {
        keys(row, "id sourceId targetId kind label sources expression targetSymbol memberName unresolvedReason")?;
        let id = string(&row["id"], false)?;
        if !ids.insert(id) || id != python_references::identity(row)? {
            return Err("Duplicate or invalid relationship observation identity".into());
        }
        let class_callee = matches!(version, BaselineVersion::V3 | BaselineVersion::V4)
            && row["kind"] == "class_callee";
        if !python_references::KINDS.contains(&text(row, "kind")) && !class_callee {
            return Err("Unsupported relationship observation kind".into());
        }
        let from = reference(&row["sourceId"], &entities, false)?.unwrap();
        let to = reference(&row["targetId"], &entities, true)?;
        if class_callee && to.is_none() {
            return Err("Static class-callee reference requires a resolved class target".into());
        }
        if from["kind"] != "class" || to.is_some_and(|e| e["kind"] != "class") {
            return Err(
                "Relationship observation endpoint must be a class or explicit boundary".into(),
            );
        }
        string(&row["label"], true)?;
        for (key, empty) in [("expression", false), ("targetSymbol", false)] {
            if string(&row[key], empty)?.len() > 4096 {
                return Err("Relationship observation text exceeds 4096 bytes".into());
            }
        }
        if !row["memberName"].is_null() && string(&row["memberName"], true)?.len() > 4096 {
            return Err("Relationship observation member name exceeds 4096 bytes".into());
        }
        if let Some(to) = to {
            if !row["unresolvedReason"].is_null() || row["targetSymbol"] != to["symbol"] {
                return Err("Resolved relationship observation target metadata mismatch".into());
            }
        } else if !python_references::REASONS.contains(&text(row, "unresolvedReason")) {
            return Err("Unresolved relationship observation requires a known reason".into());
        }
        let sources = bundle_array(&row["sources"], 32)?;
        if sources.is_empty() {
            return Err("Relationship observation requires citations".into());
        }
        let mut seen = BTreeSet::new();
        for citation in sources {
            source(citation, &files)?;
            let id = text(citation, "factId");
            if id.len() > 4096 {
                return Err("Relationship observation fact ID exceeds 4096 bytes".into());
            }
            if !seen.insert(id)
                || citations
                    .insert(id, citation)
                    .is_some_and(|old| old != citation)
            {
                return Err("Duplicate or conflicting relationship observation citation".into());
            }
        }
    }
    Ok(())
}
