use super::*;

pub(super) const VERSION: &str = "ideomancer.interpretation-batches.v1";

pub(crate) fn compose_batched(baseline: &Value, aggregate: &Value) -> Result<Value, String> {
    if aggregate["schemaVersion"] != VERSION {
        return Err("Expected interpretation-batches.v1 manifest".into());
    }
    let (request, packet) = aggregate_hashes(aggregate)?;
    compose(baseline, aggregate, &request, &packet)
}

/// Receipt-list identities, in plan order; not authenticated delivery receipts.
/// Returns (requestSha256, packetSha256).
pub(crate) fn aggregate_hashes(aggregate: &Value) -> Result<(String, String), String> {
    validation::budget(aggregate)?;
    validation::keys(
        aggregate,
        "schemaVersion baselineSha256 planSha256 coverage batches",
    )?;
    if aggregate["schemaVersion"] != VERSION {
        return Err("Unsupported aggregate interpretation schema".into());
    }
    let batches = rows(aggregate, "batches")?;
    if batches.len() > 4096 {
        return Err("Interpretation aggregate exceeds 4096 batches".into());
    }
    let mut hashes = Vec::new();
    for key in ["requestSha256", "packetSha256"] {
        let mut receipts = Vec::new();
        let mut seen = BTreeSet::new();
        for row in batches {
            let id = bounded_text(&row["batchId"], false)?;
            if !seen.insert(id) {
                return Err("Duplicate interpretation batch identity".into());
            }
            let receipt = row.get(key).ok_or("Missing batch receipt")?;
            if !receipt.is_null() {
                if !validation::sha(receipt.as_str().unwrap_or("")) {
                    return Err("Invalid batch receipt SHA-256".into());
                }
                let mut entry = serde_json::Map::new();
                entry.insert("batchId".into(), row["batchId"].clone());
                entry.insert(key.into(), receipt.clone());
                receipts.push(Value::Object(entry));
            }
        }
        hashes.push(hash(&encoded(&json!(receipts))?));
    }
    Ok((hashes.remove(0), hashes.remove(0)))
}

pub(super) fn check_hashes(manifest: &Value, request: &str, packet: &str) -> Result<(), String> {
    if manifest["schemaVersion"] == VERSION {
        let expected = aggregate_hashes(manifest)?;
        if expected.0 != request || expected.1 != packet {
            return Err("Aggregate interpretation receipt hashes mismatch".into());
        }
    }
    Ok(())
}

fn bounded_text(value: &Value, empty: bool) -> Result<&str, String> {
    let s = validation::string(value, empty)?;
    if s.len() > 4096
        || (!empty && s.trim().is_empty())
        || s.chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err("Interpretation text exceeds 4096 bytes or is blank".into());
    }
    Ok(s)
}

pub(super) fn validate_single(manifest: &Value) -> Result<(), String> {
    validation::keys(
        manifest,
        "schemaVersion baselineSha256 entityOverrides groupOverrides uncertainties",
    )?;
    if manifest["schemaVersion"] != "ideomancer.interpretation.v1" {
        return Err("Unsupported interpretation manifest".into());
    }
    if rows(manifest, "entityOverrides")?.len() > 500
        || rows(manifest, "groupOverrides")?.len() > 128
        || rows(manifest, "uncertainties")?.len() > 128
    {
        return Err("Interpretation override or uncertainty count exceeded".into());
    }
    let mut refs = 0usize;
    for (key, identity) in [
        ("entityOverrides", "entityId"),
        ("groupOverrides", "groupId"),
    ] {
        for item in rows(manifest, key)? {
            validation::keys(
                item,
                if key == "entityOverrides" {
                    "entityId label secondaryLabel description evidenceIds rationale"
                } else {
                    "groupId label description evidenceIds rationale"
                },
            )?;
            for field in [identity, "label", "description", "rationale"] {
                bounded_text(&item[field], field == "description")?;
            }
            if key == "entityOverrides" {
                bounded_text(&item["secondaryLabel"], true)?;
            }
            let proof = rows(item, "evidenceIds")?;
            refs += proof.len();
            if proof.is_empty() || proof.len() > 128 || refs > 8192 {
                return Err("Interpretation citation reference limit exceeded".into());
            }
            for id in proof {
                bounded_text(id, false)?;
            }
        }
    }
    for uncertainty in rows(manifest, "uncertainties")? {
        bounded_text(uncertainty, false)?;
    }
    Ok(())
}

/// Checks portable consistency only. The controller validates the actual plan hash.
pub(crate) fn validate_batched(aggregate: &Value, baseline: &Value) -> Result<(), String> {
    validate_document(baseline)?;
    fold(aggregate, baseline).map(|_| ())
}

pub(super) fn fold(aggregate: &Value, baseline: &Value) -> Result<Value, String> {
    aggregate_hashes(aggregate)?;
    if !baseline["interpretation"].is_null()
        || aggregate["baselineSha256"] != hash(&encoded(baseline)?)
        || !validation::sha(text(aggregate, "planSha256"))
    {
        return Err("Aggregate does not bind an uninterpreted baseline/valid plan SHA-256".into());
    }
    let entities = index(rows(&baseline["presentation"], "entities")?, "entityId")?;
    let groups = index(rows(&baseline["presentation"], "groups")?, "id")?;
    let citations = baseline_citations(baseline)?;
    let mut assigned_entities = BTreeSet::new();
    let mut assigned_groups = BTreeSet::new();
    let mut coverage = json!({"sourceComplete":baseline["bundle"]["complete"], "complete":true,
        "totalEntityCount":entities.len(), "totalGroupCount":groups.len(),
        "succeededEntityCount":0, "succeededGroupCount":0,
        "totalBatchCount":rows(aggregate,"batches")?.len(), "succeededBatchCount":0,
        "pendingBatchCount":0, "runningBatchCount":0, "failedBatchCount":0,
        "indeterminateBatchCount":0, "blockedBatchCount":0});
    let mut folded = json!({"schemaVersion":"ideomancer.interpretation.v1",
        "baselineSha256":aggregate["baselineSha256"],"entityOverrides":[],"groupOverrides":[],"uncertainties":[]});
    for row in rows(aggregate, "batches")? {
        validation::keys(row, "batchId status entityIds groupIds evidenceIds requestSha256 packetSha256 manifest error")?;
        let status = text(row, "status");
        let request = &row["requestSha256"];
        let packet = &row["packetSha256"];
        let valid_receipts = match status {
            "draft" | "failed" | "indeterminate" => {
                validation::sha(request.as_str().unwrap_or(""))
                    && validation::sha(packet.as_str().unwrap_or(""))
            }
            "pending" => request.is_null() && validation::sha(packet.as_str().unwrap_or("")),
            "running" => {
                (request.is_null() || validation::sha(request.as_str().unwrap_or("")))
                    && validation::sha(packet.as_str().unwrap_or(""))
            }
            "blocked" => request.is_null() && packet.is_null(),
            _ => false,
        };
        let valid_manifest = if status == "draft" {
            row["manifest"].is_object()
        } else {
            row["manifest"].is_null()
        };
        if !valid_receipts || !valid_manifest {
            return Err("Invalid interpretation batch status/receipts/manifest".into());
        }
        if matches!(status, "failed" | "indeterminate" | "blocked") {
            bounded_text(&row["error"], false)?;
        } else if !row["error"].is_null() {
            return Err("Unexpected interpretation batch error".into());
        }
        let mut local = Vec::new();
        for (key, known, assigned) in [
            ("entityIds", &entities, &mut assigned_entities),
            ("groupIds", &groups, &mut assigned_groups),
        ] {
            let mut ids = BTreeSet::new();
            for id in rows(row, key)? {
                let id = validation::string(id, false)?;
                if !known.contains_key(id) || !ids.insert(id) || !assigned.insert(id) {
                    return Err("Unknown or duplicate aggregate target assignment".into());
                }
            }
            local.push(ids);
        }
        let mut evidence = BTreeSet::new();
        for id in rows(row, "evidenceIds")? {
            let id = validation::string(id, false)?;
            if !citations.contains(id) || !evidence.insert(id) {
                return Err("Unknown or duplicate batch evidence identity".into());
            }
        }
        let count_key = if status == "draft" {
            "succeededBatchCount".to_string()
        } else {
            format!("{status}BatchCount")
        };
        coverage[&count_key] = json!(coverage[&count_key].as_u64().unwrap() + 1);
        if status != "draft" {
            coverage["complete"] = json!(false);
            continue;
        }
        let manifest = &row["manifest"];
        validate_single(manifest)?;
        if manifest["baselineSha256"] != aggregate["baselineSha256"] {
            return Err("Batch manifest baseline hash mismatch".into());
        }
        for (i, key, identity) in [
            (0, "entityOverrides", "entityId"),
            (1, "groupOverrides", "groupId"),
        ] {
            let mut seen = BTreeSet::new();
            for item in rows(manifest, key)? {
                let id = text(item, identity);
                if !local[i].contains(id) || !seen.insert(id) {
                    return Err("Foreign or duplicate batch override target".into());
                }
                let mut proof = BTreeSet::new();
                for id in rows(item, "evidenceIds")? {
                    let id = id.as_str().ok_or("Invalid batch citation")?;
                    if !evidence.contains(id) || !proof.insert(id) {
                        return Err("Foreign or duplicate batch citation".into());
                    }
                }
            }
            folded[key]
                .as_array_mut()
                .unwrap()
                .extend_from_slice(rows(manifest, key)?);
        }
        folded["uncertainties"]
            .as_array_mut()
            .unwrap()
            .extend_from_slice(rows(manifest, "uncertainties")?);
        for (key, count) in [
            ("succeededEntityCount", local[0].len()),
            ("succeededGroupCount", local[1].len()),
        ] {
            coverage[key] = json!(coverage[key].as_u64().unwrap() + count as u64);
        }
    }
    if assigned_entities.len() != entities.len() || assigned_groups.len() != groups.len() {
        return Err("Aggregate assignments do not cover the exact baseline inventory".into());
    }
    if aggregate["coverage"] != coverage {
        return Err("Incorrect aggregate interpretation coverage".into());
    }
    validation::budget(&folded)?;
    Ok(folded)
}
