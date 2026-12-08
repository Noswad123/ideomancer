//! Sequential V2 controller. Immutable results are the recovery authority; root
//! manifests are portable checkpoints, not a second source of batch job status.
use super::*;
use planner::{BatchPlan, PreparedPlan};

const VERSION: &str = "ideomancer.interpretation-run.v2";
const BATCH_VERSION: &str = "ideomancer.interpretation-batch-run.v1";
const FAILURE: &str = "Interpretation batch failed validation or execution.";
const UNCERTAIN: &str = "Interpretation batch execution is indeterminate; reconcile before retry.";
const STORAGE_LIMIT: u64 = 256 * 1024 * 1024;
// Reserve enough space for a bounded result, batch manifest and root publication.
// The snapshot helper also enforces a 10,000-entry and 256 MiB traversal limit.
const CALL_RESERVE: u64 = 16 * 1024 * 1024;

#[cfg(test)]
thread_local! {
    static CHECKPOINT_RETURN_BARRIER: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Root {
    schema_version: String,
    invocation_sha256: String,
    input_sha256: String,
    baseline_sha256: String,
    plan_sha256: String,
    agent: PathBuf,
    model: Option<String>,
    timeout_seconds: u64,
    skill_sha256: String,
    policy_version: String,
    // Provider dispatch reservations survive removal/rollback of child storage.
    // A result receipt is added before any completion checkpoint is published.
    dispatched: BTreeMap<String, BTreeMap<u32, Dispatch>>,
    // During publication each entry permits the previous and next hash (or
    // absence). Write this journal BEFORE replacing either portable artifact.
    publications: BTreeMap<String, Vec<Option<String>>>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Dispatch {
    request_sha256: String,
    result_sha256: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BatchState {
    schema_version: String,
    invocation_sha256: String,
    batch_id: String,
    packet_sha256: String,
    status: String,
    attempts: u32,
    artifacts: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Completion {
    request_id: String,
    request_sha256: String,
    status: String,
    error: Option<String>,
    manifest: Option<Value>,
}

struct Batch {
    state: BatchState,
    manifest: Option<Value>,
    request_sha256: Option<String>,
    error: Option<String>,
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    serde_json::from_slice(&discovery::read(path)?)
        .map_err(|_| "Invalid managed interpretation artifact".into())
}

fn check_input(path: &Path, input: &Input) -> Result<(), String> {
    // Initial loading validates semantics. Later checks prove those exact bytes
    // remain frozen, without rebuilding the catalog/model. Only saved directories
    // have source_root; this is a storage-kind tag, never a source-root stat.
    absolute(path)?;
    let meta = fs::symlink_metadata(path).map_err(|_| "Cannot inspect frozen input")?;
    let fingerprint = match &input.source_root {
        Some(_) if meta.is_dir() && !meta.file_type().is_symlink() => {
            let _lock = workflow::Lock::acquire(path)?;
            let tree = workflow::tree_snapshot(path)?.ok_or("Missing frozen input directory")?;
            if tree.get(Path::new("")) != Some(&None) {
                return Err("Frozen input storage kind changed".into());
            }
            hash(&encoded(&tree)?)
        }
        None if meta.is_file() && !meta.file_type().is_symlink() => hash(&discovery::read(path)?),
        _ => return Err("Frozen input storage kind changed".into()),
    };
    absolute(path)?;
    let after = fs::symlink_metadata(path).map_err(|_| "Cannot inspect frozen input")?;
    let same_kind = if input.source_root.is_some() {
        after.is_dir()
    } else {
        after.is_file()
    };
    if !same_kind || after.file_type().is_symlink() || fingerprint != input.fingerprint {
        return Err("Saved input changed during interpretation".into());
    }
    Ok(())
}

fn unchanged(out: &Path, expected: &Option<workflow::TreeSnapshot>) -> Result<(), String> {
    if &workflow::tree_snapshot(out)? != expected {
        return Err("Interpretation storage changed; no further work was published".into());
    }
    Ok(())
}

fn record(
    expected: &mut Option<workflow::TreeSnapshot>,
    path: impl Into<PathBuf>,
    bytes: Option<&[u8]>,
) {
    if let Some(tree) = expected {
        tree.insert(path.into(), bytes.map(hash));
    }
}

fn replace_changed(
    out: &Path,
    relative: &Path,
    bytes: &[u8],
    expected: &mut Option<workflow::TreeSnapshot>,
) -> Result<(), String> {
    unchanged(out, expected)?;
    let exists = expected
        .as_ref()
        .is_some_and(|tree| tree.contains_key(relative));
    if !exists || discovery::read(&out.join(relative))? != bytes {
        let dir = out.join(relative.parent().ok_or("Artifact has no parent")?);
        let name = relative
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid artifact name")?;
        workflow::replace(&dir, name, bytes)?;
        fs::File::open(out.join(relative))
            .and_then(|file| file.sync_all())
            .map_err(|_| "Cannot sync managed interpretation artifact")?;
        fs::File::open(&dir)
            .and_then(|file| file.sync_all())
            .map_err(|_| "Cannot sync managed interpretation directory")?;
        record(expected, relative, Some(bytes));
    }
    unchanged(out, expected)
}

fn batch_lock(out: &Path, id: &str) -> Result<workflow::Lock, String> {
    // Keep transient locks outside the output tree, including on no-op reuse.
    let name = out
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid output slot name")?;
    workflow::Lock::acquire(&out.with_file_name(format!("{name}.{id}")))
}

fn request(root: &Root, id: &str, attempt: u32, packet: &Value) -> Result<Value, String> {
    let request_id = hash(&encoded(&(&root.invocation_sha256, id, attempt))?);
    let mut value = json!({"protocolVersion":"agent-execution.v1","requestId":request_id,
        "instructions":INSTRUCTIONS,"timeoutMs":root.timeout_seconds * 900,
        "input":packet,"responseSchema":protocol::schema(&root.baseline_sha256)});
    if let Some(model) = &root.model {
        value["model"] = json!(model);
    }
    Ok(value)
}

fn empty_batch(root: &Root, id: &str, packet_sha: &str) -> Batch {
    Batch {
        state: BatchState {
            schema_version: BATCH_VERSION.into(),
            invocation_sha256: root.invocation_sha256.clone(),
            batch_id: id.into(),
            packet_sha256: packet_sha.into(),
            status: "pending".into(),
            attempts: 0,
            artifacts: BTreeMap::new(),
        },
        manifest: None,
        request_sha256: None,
        error: None,
    }
}

// Every file, including orphan attempts, is enumerated and hashed. Never hide
// unknown files behind the saved receipt map or recycle an occupied number.
fn load_batch(
    dir: &Path,
    root: &Root,
    id: &str,
    packet: &Value,
    baseline: &Value,
) -> Result<Batch, String> {
    let packet_bytes = encoded(packet)?;
    let packet_sha = hash(&packet_bytes);
    let Some(tree) = workflow::tree_snapshot(dir)? else {
        if root.dispatched.contains_key(id) {
            return Err(
                "Previously dispatched batch storage is missing; reconcile without retry".into(),
            );
        }
        return Ok(empty_batch(root, id, &packet_sha));
    };
    if let Some(dispatched) = root.dispatched.get(id) {
        for (attempt, receipt) in dispatched {
            let request_name = format!("attempt-{attempt:04}.request.json");
            if tree.get(Path::new(&request_name)).and_then(Option::as_ref)
                != Some(&receipt.request_sha256)
            {
                return Err("Previously dispatched batch request is missing or changed".into());
            }
            if let Some(result_sha) = &receipt.result_sha256 {
                let result_name = format!("attempt-{attempt:04}.result.json");
                if tree.get(Path::new(&result_name)).and_then(Option::as_ref) != Some(result_sha) {
                    return Err("Previously completed batch result is missing or changed".into());
                }
            }
        }
    }
    let state: BatchState = read_json(&dir.join("state.json"))?;
    if state.schema_version != BATCH_VERSION
        || state.invocation_sha256 != root.invocation_sha256
        || state.batch_id != id
        || state.packet_sha256 != packet_sha
        || state.attempts > MAX_ATTEMPTS
        || !matches!(
            state.status.as_str(),
            "pending" | "running" | "failed" | "indeterminate" | "draft"
        )
        || discovery::read(&dir.join("packet.json"))? != packet_bytes
    {
        return Err("Saved batch identity changed".into());
    }
    let mut attempts = std::collections::BTreeSet::new();
    for path in tree.keys().filter(|p| !p.as_os_str().is_empty()) {
        let name = path.to_str().ok_or("Invalid batch artifact path")?;
        if attempt_name(name) {
            attempts.insert(
                name[8..12]
                    .parse::<u32>()
                    .map_err(|_| "Invalid attempt number")?,
            );
        } else if !matches!(name, "packet.json" | "state.json" | "manifest.json") {
            return Err("Unknown batch artifact; no files were overwritten".into());
        }
        if tree.get(path).and_then(Option::as_ref).is_none() {
            return Err("Batch artifacts must be regular files".into());
        }
    }
    for (name, digest) in &state.artifacts {
        if !(attempt_name(name) || name == "manifest.json")
            || tree.get(Path::new(name)).and_then(Option::as_ref) != Some(digest)
        {
            return Err("Batch artifact receipt mismatch".into());
        }
    }
    if state.attempts != 0 && !attempts.contains(&state.attempts) {
        return Err("Missing saved batch attempt".into());
    }
    let mut batch = empty_batch(root, id, &packet_sha);
    let mut succeeded = false;
    for attempt in attempts {
        if succeeded {
            return Err("Saved batch has work after a successful completion".into());
        }
        let request_name = format!("attempt-{attempt:04}.request.json");
        let result_name = format!("attempt-{attempt:04}.result.json");
        let expected = request(root, id, attempt, packet)?;
        let bytes = discovery::read(&dir.join(&request_name))?;
        if bytes != encoded(&expected)? {
            return Err("Saved batch request does not bind its packet".into());
        }
        let request_sha = hash(&bytes);
        batch.state.attempts = attempt;
        batch
            .state
            .artifacts
            .insert(request_name, request_sha.clone());
        batch.request_sha256 = Some(request_sha.clone());
        batch.state.status = "running".into();
        batch.error = None;
        if tree.contains_key(Path::new(&result_name)) {
            if root
                .dispatched
                .get(id)
                .and_then(|attempts| attempts.get(&attempt))
                .is_none()
            {
                return Err("Batch completion has no durable dispatch reservation".into());
            }
            let bytes = discovery::read(&dir.join(&result_name))?;
            let completion: Completion =
                serde_json::from_slice(&bytes).map_err(|_| "Invalid immutable batch completion")?;
            if completion.request_id != expected["requestId"].as_str().unwrap_or("")
                || completion.request_sha256 != request_sha
                || !matches!(
                    completion.status.as_str(),
                    "draft" | "failed" | "indeterminate"
                )
                || match completion.status.as_str() {
                    "draft" => completion.error.is_some() || completion.manifest.is_none(),
                    "failed" => {
                        completion.error.as_deref() != Some(FAILURE)
                            || completion.manifest.is_some()
                    }
                    _ => {
                        completion.error.as_deref() != Some(UNCERTAIN)
                            || completion.manifest.is_some()
                    }
                }
            {
                return Err("Invalid immutable batch completion identity".into());
            }
            if let Some(manifest) = &completion.manifest {
                let typed = serde_json::from_value(manifest.clone())
                    .map_err(|_| "Invalid saved batch manifest")?;
                let validated = protocol::validate(typed, baseline, packet)?;
                if encoded(&validated)? != encoded(manifest)? {
                    return Err("Saved batch manifest differs from validated overlay".into());
                }
                succeeded = true;
            }
            batch.state.status = completion.status;
            batch.manifest = completion.manifest;
            batch.error = completion.error;
            batch.state.artifacts.insert(result_name, hash(&bytes));
        }
    }
    if state.status == "draft" && batch.state.status != "draft" {
        return Err("Successful batch lost its completion receipt".into());
    }
    if tree.contains_key(Path::new("manifest.json")) {
        let bytes = discovery::read(&dir.join("manifest.json"))?;
        if batch.manifest.as_ref().map(encoded).transpose()?.as_ref() != Some(&bytes) {
            return Err("Saved manifest differs from immutable completion".into());
        }
        batch
            .state
            .artifacts
            .insert("manifest.json".into(), hash(&bytes));
    }
    // A completed result may precede manifest/state publication. Its embedded,
    // validated manifest is sufficient to recover without another provider call.
    Ok(batch)
}

fn aggregate(
    plan: &BatchPlan,
    plan_sha: &str,
    baseline: &Value,
    batches: &BTreeMap<String, Batch>,
) -> Value {
    let mut coverage = json!({"sourceComplete":baseline["bundle"]["complete"],"complete":true,
        "totalEntityCount":0,"totalGroupCount":0,"succeededEntityCount":0,"succeededGroupCount":0,
        "totalBatchCount":plan.batches.len(),"succeededBatchCount":0,"pendingBatchCount":0,
        "runningBatchCount":0,"failedBatchCount":0,"indeterminateBatchCount":0,"blockedBatchCount":0});
    let mut output = Vec::new();
    for row in &plan.batches {
        let batch = batches.get(&row.batch_id);
        let status = if row.blocked_reason.is_some() {
            "blocked"
        } else {
            batch.map_or("pending", |b| b.state.status.as_str())
        };
        let key = if status == "draft" {
            "succeededBatchCount".into()
        } else {
            format!("{status}BatchCount")
        };
        coverage[&key] = json!(coverage[&key].as_u64().unwrap_or(0) + 1);
        for (key, count) in [
            ("totalEntityCount", row.entity_ids.len()),
            ("totalGroupCount", row.group_ids.len()),
        ] {
            coverage[key] = json!(coverage[key].as_u64().unwrap_or(0) + count as u64);
        }
        if status == "draft" {
            for (key, count) in [
                ("succeededEntityCount", row.entity_ids.len()),
                ("succeededGroupCount", row.group_ids.len()),
            ] {
                coverage[key] = json!(coverage[key].as_u64().unwrap_or(0) + count as u64);
            }
        } else {
            coverage["complete"] = json!(false);
        }
        output.push(json!({"batchId":row.batch_id,"status":status,"entityIds":row.entity_ids,
            "groupIds":row.group_ids,"evidenceIds":row.evidence_ids,"packetSha256":row.packet_sha256,
            "requestSha256":batch.and_then(|b| b.request_sha256.as_ref()),
            "manifest":batch.and_then(|b| b.manifest.as_ref()),
            "error":row.blocked_reason.as_ref().or_else(|| batch.and_then(|b| b.error.as_ref()))}));
    }
    json!({"schemaVersion":"ideomancer.interpretation-batches.v1", "baselineSha256":plan.baseline_sha256,
        "planSha256":plan_sha,"coverage":coverage,"batches":output})
}

fn report(out: &Path, aggregate: &Value, planning: bool) -> Report {
    let coverage = &aggregate["coverage"];
    let complete = coverage["complete"] == true;
    let blocked = coverage["blockedBatchCount"].as_u64().unwrap_or(0) != 0;
    let failed = coverage["failedBatchCount"].as_u64().unwrap_or(0) != 0;
    let uncertain = coverage["indeterminateBatchCount"].as_u64().unwrap_or(0) != 0
        || coverage["runningBatchCount"].as_u64().unwrap_or(0) != 0;
    let status = if planning {
        "planned"
    } else if uncertain {
        "indeterminate"
    } else if failed {
        "failed"
    } else if complete {
        "draft"
    } else {
        "partial"
    };
    Report {
        success: if planning { !blocked } else { complete },
        directory: out.into(),
        view_model: out.join("view-model.json"),
        status: status.into(),
        complete: coverage["sourceComplete"] == true,
        error: if failed {
            Some(FAILURE.into())
        } else if uncertain {
            Some(UNCERTAIN.into())
        } else if blocked {
            Some("Interpretation plan contains blocked targets.".into())
        } else {
            None
        },
        coverage: Some(coverage.clone()),
        planned_batch_count: coverage["totalBatchCount"].as_u64().unwrap_or(0) as usize,
        estimated_calls: [
            "pendingBatchCount",
            "failedBatchCount",
            "indeterminateBatchCount",
            "runningBatchCount",
        ]
        .iter()
        .map(|key| coverage[*key].as_u64().unwrap_or(0) as usize)
        .sum(),
    }
}

fn verify_root(
    out: &Path,
    root: &Root,
    prepared: &PreparedPlan,
    baseline: &[u8],
    plan: &[u8],
) -> Result<(), String> {
    let tree = workflow::tree_snapshot(out)?.ok_or("Missing managed interpretation run")?;
    let mut reserved = 0u32;
    for (id, attempts) in &root.dispatched {
        if !prepared.packets.contains_key(id)
            || attempts.is_empty()
            || attempts.keys().any(|n| *n == 0 || *n > MAX_ATTEMPTS)
        {
            return Err("Invalid root dispatch ledger".into());
        }
        reserved = reserved
            .checked_add(*attempts.keys().next_back().ok_or("Empty dispatch ledger")?)
            .ok_or("Dispatch ledger attempt limit exceeded")?;
    }
    if reserved > MAX_ATTEMPTS {
        return Err("Dispatch ledger attempt limit exceeded".into());
    }
    if tree.get(Path::new("batches")) != Some(&None) {
        return Err("Managed interpretation run is missing its batch directory".into());
    }
    for (path, digest) in &tree {
        if path.as_os_str().is_empty() {
            continue;
        }
        let parts: Vec<_> = path.iter().filter_map(|p| p.to_str()).collect();
        let known = match parts.as_slice() {
            ["baseline.json" | "plan.json" | "state.json" | "manifest.json" | "view-model.json"] => {
                digest.is_some()
            }
            ["batches"] => digest.is_none(),
            ["batches", id] => digest.is_none() && prepared.packets.contains_key(*id),
            ["batches", id, name] => {
                prepared.packets.contains_key(*id)
                    && digest.is_some()
                    && (attempt_name(name)
                        || matches!(*name, "packet.json" | "state.json" | "manifest.json"))
            }
            _ => false,
        };
        if !known {
            return Err("Unknown interpretation artifact; no files were overwritten".into());
        }
    }
    if discovery::read(&out.join("baseline.json"))? != baseline
        || discovery::read(&out.join("plan.json"))? != plan
        || discovery::read(&out.join("state.json"))? != encoded(root)?
    {
        return Err("Saved interpretation baseline or plan changed".into());
    }
    for name in ["manifest.json", "view-model.json"] {
        let actual = tree.get(Path::new(name)).cloned().flatten();
        match root.publications.get(name) {
            Some(allowed)
                if !allowed.is_empty() && allowed.len() <= 2 && allowed.contains(&actual) => {}
            None if actual.is_none() => {}
            _ => return Err("Root publication receipt mismatch".into()),
        }
    }
    if root
        .publications
        .keys()
        .any(|k| k != "manifest.json" && k != "view-model.json")
    {
        return Err("Unknown root publication receipt".into());
    }
    if tree.contains_key(Path::new("manifest.json")) {
        let published: Value = read_json(&out.join("manifest.json"))?;
        for row in rows(&published, "batches")? {
            if let Some(request_sha) = row["requestSha256"].as_str() {
                let receipt = row["batchId"]
                    .as_str()
                    .and_then(|id| root.dispatched.get(id))
                    .and_then(|attempts| {
                        attempts
                            .values()
                            .find(|receipt| receipt.request_sha256 == request_sha)
                    })
                    .ok_or("Published batch has no durable dispatch reservation")?;
                if matches!(
                    row["status"].as_str(),
                    Some("draft" | "failed" | "indeterminate")
                ) && receipt.result_sha256.is_none()
                {
                    return Err("Published completion has no root result receipt".into());
                }
            }
        }
    }
    Ok(())
}

fn storage_bytes(out: &Path) -> Result<u64, String> {
    let tree = workflow::tree_snapshot(out)?.ok_or("Missing interpretation output")?;
    tree.iter()
        .filter(|(_, digest)| digest.is_some())
        .try_fold(0u64, |total, (path, _)| {
            let size = fs::symlink_metadata(out.join(path))
                .map_err(|_| "Cannot measure managed artifacts")?
                .len();
            total
                .checked_add(size)
                .ok_or_else(|| "Interpretation artifact budget overflow".into())
        })
}

// Keep the storage/input verification context explicit at the publication seam.
#[allow(clippy::too_many_arguments)]
fn write_checkpoint(
    out: &Path,
    root: &mut Root,
    aggregate: &Value,
    baseline: &Value,
    input_path: &Path,
    input: &Input,
    expected: &Option<workflow::TreeSnapshot>,
    prepared: &PreparedPlan,
    batches: &mut BTreeMap<String, Batch>,
) -> Result<Option<workflow::TreeSnapshot>, String> {
    // Startup load_batch and each new protocol::response validate this map.
    // Exact-tree equality preserves that authority across checkpoints; never
    // rebuild it from disk here or revalidate every historical overlay again.
    unchanged(out, expected)?;
    verify_root(
        out,
        root,
        prepared,
        &encoded(baseline)?,
        &encoded(&prepared.plan)?,
    )?;
    if self::aggregate(&prepared.plan, &root.plan_sha256, baseline, batches) != *aggregate {
        return Err("Batch receipts changed before checkpoint publication".into());
    }
    if batches.values().map(|b| b.state.attempts).sum::<u32>() > MAX_ATTEMPTS {
        return Err("Interpretation total attempt limit exceeded".into());
    }
    let mut outputs = vec![("manifest.json", encoded(aggregate)?)];
    if aggregate["coverage"]["succeededBatchCount"]
        .as_u64()
        .unwrap_or(0)
        > 0
        || aggregate["coverage"]["totalBatchCount"] == 0
    {
        outputs.push((
            "view-model.json",
            encoded(&view_model::compose_batched(baseline, aggregate)?)?,
        ));
    } else {
        // Composition validates both inputs when a view is produced. Without
        // successful batches, validate the checkpoint without publishing a view.
        view_model::validate_batched(aggregate, baseline)?;
    }
    check_input(input_path, input)?;
    unchanged(out, expected)?;
    let needed: u64 = outputs
        .iter()
        .filter(|(name, bytes)| {
            expected
                .as_ref()
                .and_then(|tree| tree.get(Path::new(name)))
                .and_then(Option::as_ref)
                != Some(&hash(bytes))
        })
        .map(|(_, bytes)| bytes.len() as u64)
        .sum();
    if needed > 0
        && storage_bytes(out)?
            .saturating_add(needed)
            .saturating_add(1024 * 1024)
            > STORAGE_LIMIT
    {
        return Err("Interpretation checkpoint exceeds the 256 MiB managed artifact budget".into());
    }
    let mut expected = expected.clone();
    // Conservatively reserve intact pre-dispatch orphan requests too: publishing
    // their running checkpoint must not let later child loss reset their identity.
    // Completed results already required reservations during load_batch.
    for (id, batch) in batches.iter() {
        if batch.state.attempts > 0 {
            let attempts = root.dispatched.entry(id.clone()).or_default();
            for attempt in 1..=batch.state.attempts {
                let name = format!("attempt-{attempt:04}.request.json");
                if let Some(digest) = batch.state.artifacts.get(&name) {
                    attempts.entry(attempt).or_insert_with(|| Dispatch {
                        request_sha256: digest.clone(),
                        result_sha256: None,
                    });
                }
            }
        }
        // Backfill the intact result-before-root-receipt crash window.
        if let Some(attempts) = root.dispatched.get_mut(id) {
            for (attempt, receipt) in attempts {
                let name = format!("attempt-{attempt:04}.result.json");
                if let Some(digest) = batch.state.artifacts.get(&name) {
                    receipt.result_sha256 = Some(digest.clone());
                }
            }
        }
    }
    // Reconstruct interrupted child publication from the immutable completion.
    // Never synthesize a result for an orphan request or overwrite a manifest.
    for (id, batch) in batches.iter_mut() {
        let relative = Path::new("batches").join(id);
        if expected
            .as_ref()
            .is_none_or(|tree| !tree.contains_key(&relative))
        {
            continue;
        }
        let manifest_bytes = batch.manifest.as_ref().map(encoded).transpose()?;
        if let Some(bytes) = &manifest_bytes {
            batch
                .state
                .artifacts
                .insert("manifest.json".into(), hash(bytes));
        }
        let bytes = encoded(&batch.state)?;
        let state_current = expected
            .as_ref()
            .and_then(|tree| tree.get(&relative.join("state.json")))
            .and_then(Option::as_ref)
            == Some(&hash(&bytes));
        let manifest_current = manifest_bytes.as_ref().is_none_or(|bytes| {
            expected
                .as_ref()
                .and_then(|tree| tree.get(&relative.join("manifest.json")))
                .and_then(Option::as_ref)
                == Some(&hash(bytes))
        });
        // Intact children require no locks, writes or repeated whole-tree scans.
        // The checkpoint's exact-tree guards cover all of them together.
        if state_current && manifest_current {
            continue;
        }
        let dir = out.join(&relative);
        let child_lock = batch_lock(out, id)?;
        unchanged(out, &expected)?;
        if !manifest_current {
            let manifest = manifest_bytes
                .as_ref()
                .ok_or("Missing validated batch manifest")?;
            workflow::publish(&dir, "manifest.json", manifest)?;
            record(
                &mut expected,
                relative.join("manifest.json"),
                Some(manifest),
            );
        }
        replace_changed(out, &relative.join("state.json"), &bytes, &mut expected)?;
        drop(child_lock);
        unchanged(out, &expected)?;
    }
    let mut final_receipts = BTreeMap::new();
    for (name, bytes) in &outputs {
        let old = expected
            .as_ref()
            .and_then(|t| t.get(Path::new(name)))
            .cloned()
            .flatten();
        let new = Some(hash(bytes));
        root.publications.insert(
            (*name).into(),
            if old == new {
                vec![new.clone()]
            } else {
                vec![old, new.clone()]
            },
        );
        final_receipts.insert((*name).into(), vec![new]);
    }
    // These are the only documented root checkpoint crash windows. Recovery
    // checks either journaled hash, then recomposes from immutable batch results.
    let bytes = encoded(root)?;
    replace_changed(out, Path::new("state.json"), &bytes, &mut expected)?;
    for (name, bytes) in outputs {
        replace_changed(out, Path::new(name), &bytes, &mut expected)?;
    }
    root.publications = final_receipts;
    let bytes = encoded(root)?;
    replace_changed(out, Path::new("state.json"), &bytes, &mut expected)?;
    #[cfg(test)]
    CHECKPOINT_RETURN_BARRIER.with(|barrier| {
        let callback = barrier.borrow_mut().take();
        if let Some(callback) = callback {
            callback();
        }
    });
    // Return only controller-recorded hashes. A fresh snapshot here or in the
    // caller would bless writes made after the checkpoint's final validation.
    Ok(expected)
}

pub(super) fn run(options: Options) -> Result<Report, String> {
    let input_path = absolute(&options.input)?;
    let out = absolute(&options.out)?;
    if input_path.starts_with(&out) || (input_path.is_dir() && out.starts_with(&input_path)) {
        return Err("Interpretation output and saved input must not contain one another".into());
    }
    // Read-only planning does not lock or adopt an existing output run.
    let previous = if options.plan_only {
        None
    } else {
        workflow::tree_snapshot(&out)?
    };
    let saved_root: Option<Root> = previous
        .as_ref()
        .map(|_| read_json(&out.join("state.json")))
        .transpose()?;
    let saved_baseline = previous
        .as_ref()
        .map(|_| view_model::read_view(&out.join("baseline.json")))
        .transpose()?;
    let input = if let Some(baseline) = &saved_baseline {
        saved_input_for_baseline(&input_path, false, Some(baseline))?
    } else {
        saved_input_with_completeness(&input_path, false)?
    };
    if !input.baseline["interpretation"].is_null() {
        return Err("Interpretation requires an uninterpreted baseline".into());
    }
    if let Some(source) = &input.source_root {
        let source = Path::new(source);
        if source.is_absolute() && out.starts_with(source) {
            return Err("Interpretation output must be outside the original source root".into());
        }
    }
    // Validate source-root separation before creating any output-side lock.
    let _lock = if options.plan_only {
        None
    } else {
        Some(workflow::Lock::acquire(&out)?)
    };
    if !options.plan_only {
        unchanged(&out, &previous)?;
    }
    let baseline = encoded(&input.baseline)?;
    let baseline_sha = hash(&baseline);
    let prepared = planner::prepare(&input.baseline, &baseline_sha)?;
    let plan = encoded(&prepared.plan)?;
    let plan_sha = hash(&plan);
    if options.plan_only {
        check_input(&input_path, &input)?;
        return Ok(report(
            &out,
            &aggregate(&prepared.plan, &plan_sha, &input.baseline, &BTreeMap::new()),
            true,
        ));
    }
    let agent = run_agent(
        &options.agent,
        saved_root.as_ref().map(|root| root.agent.as_path()),
    )?;
    let skill_sha = hash(INSTRUCTIONS.as_bytes());
    let invocation = hash(&encoded(
        &json!({"schemaVersion":VERSION,"inputSha256":input.fingerprint,
        "baselineSha256":baseline_sha,"planSha256":plan_sha,"agent":agent,"model":options.model,
        "timeoutSeconds":options.timeout_seconds,"skillSha256":skill_sha,"policyVersion":prepared.plan.policy_version}),
    )?);
    let mut root = Root {
        schema_version: VERSION.into(),
        invocation_sha256: invocation,
        input_sha256: input.fingerprint.clone(),
        baseline_sha256: baseline_sha,
        plan_sha256: plan_sha.clone(),
        agent,
        model: options.model.clone(),
        timeout_seconds: options.timeout_seconds,
        skill_sha256: skill_sha,
        policy_version: prepared.plan.policy_version.clone(),
        publications: BTreeMap::new(),
        dispatched: BTreeMap::new(),
    };
    let mut expected = if let Some(saved) = saved_root {
        root.publications = saved.publications.clone();
        root.dispatched = saved.dispatched.clone();
        if encoded(&root)? != encoded(&saved)? {
            return Err("Interpretation inputs or invocation changed; choose a new --out".into());
        }
        verify_root(&out, &root, &prepared, &baseline, &plan)?;
        unchanged(&out, &previous)?;
        previous.clone()
    } else {
        check_input(&input_path, &input)?;
        unchanged(&out, &previous)?;
        let stage = tempfile::Builder::new()
            .prefix(".interpretation-init-")
            .tempdir_in(out.parent().ok_or("Output has no parent")?)
            .map_err(|_| "Cannot stage interpretation output")?;
        fs::create_dir(stage.path().join("batches")).map_err(|_| "Cannot stage batch directory")?;
        workflow::publish(stage.path(), "baseline.json", &baseline)?;
        workflow::publish(stage.path(), "plan.json", &plan)?;
        let state_bytes = encoded(&root)?;
        workflow::publish(stage.path(), "state.json", &state_bytes)?;
        let mut expected = Some(BTreeMap::new());
        record(&mut expected, PathBuf::new(), None);
        record(&mut expected, "batches", None);
        record(&mut expected, "baseline.json", Some(&baseline));
        record(&mut expected, "plan.json", Some(&plan));
        record(&mut expected, "state.json", Some(&state_bytes));
        unchanged(stage.path(), &expected)?;
        let staged = stage.path().to_path_buf();
        workflow::publish_current(stage, &staged, &out, None)?;
        unchanged(&out, &expected)?;
        expected
    };
    let mut batches = BTreeMap::new();
    for row in &prepared.plan.batches {
        if let Some(packet) = prepared.packets.get(&row.batch_id) {
            let dir = out.join("batches").join(&row.batch_id);
            let _child_lock = batch_lock(&out, &row.batch_id)?;
            let batch = load_batch(&dir, &root, &row.batch_id, packet, &input.baseline)?;
            batches.insert(row.batch_id.clone(), batch);
        }
    }
    check_input(&input_path, &input)?;
    unchanged(&out, &expected)?;
    let mut current = aggregate(&prepared.plan, &plan_sha, &input.baseline, &batches);
    // Recover root publication before considering retries. Successful immutable
    // completions are never called again, even if their child state is stale.
    expected = write_checkpoint(
        &out,
        &mut root,
        &current,
        &input.baseline,
        &input_path,
        &input,
        &expected,
        &prepared,
        &mut batches,
    )?;
    unchanged(&out, &expected)?;
    let mut total_attempts: u32 = batches.values().map(|b| b.state.attempts).sum();
    let mut used = 0;
    let has_uncertain = batches.values().any(|b| {
        matches!(
            b.state.status.as_str(),
            "running" | "failed" | "indeterminate"
        )
    });
    if has_uncertain && !options.retry {
        unchanged(&out, &expected)?;
        return Ok(report(&out, &current, false));
    }
    for row in &prepared.plan.batches {
        let Some(packet) = prepared.packets.get(&row.batch_id) else {
            continue;
        };
        let batch = batches
            .get_mut(&row.batch_id)
            .ok_or("Missing prepared batch")?;
        if batch.state.status == "draft" {
            continue;
        }
        if used == options.max_batches {
            break;
        }
        if total_attempts >= MAX_ATTEMPTS {
            return Err("Interpretation total attempt limit reached".into());
        }
        if agent_path(&root.agent)? != root.agent {
            return Err("Trusted agent executable identity changed before dispatch".into());
        }
        check_input(&input_path, &input)?;
        unchanged(&out, &expected)?;
        if storage_bytes(&out)?.saturating_add(CALL_RESERVE) > STORAGE_LIMIT {
            return Err(
                "Interpretation call would exceed the 256 MiB managed artifact budget".into(),
            );
        }
        let dir = out.join("batches").join(&row.batch_id);
        let child_lock = batch_lock(&out, &row.batch_id)?;
        unchanged(&out, &expected)?;
        if !dir
            .try_exists()
            .map_err(|_| "Cannot inspect batch directory")?
        {
            let stage = tempfile::Builder::new()
                .prefix(".batch-init-")
                .tempdir_in(out.join("batches"))
                .map_err(|_| "Cannot stage batch")?;
            workflow::publish(stage.path(), "packet.json", &encoded(packet)?)?;
            workflow::publish(stage.path(), "state.json", &encoded(&batch.state)?)?;
            let staged = stage.path().to_path_buf();
            workflow::publish_current(stage, &staged, &dir, None)?;
            let relative = Path::new("batches").join(&row.batch_id);
            record(&mut expected, &relative, None);
            record(
                &mut expected,
                relative.join("packet.json"),
                Some(&encoded(packet)?),
            );
            record(
                &mut expected,
                relative.join("state.json"),
                Some(&encoded(&batch.state)?),
            );
            unchanged(&out, &expected)?;
        }
        let attempt = batch
            .state
            .attempts
            .checked_add(1)
            .ok_or("Attempt counter overflow")?;
        let request = request(&root, &row.batch_id, attempt, packet)?;
        let request_bytes = encoded(&request)?;
        let request_sha = hash(&request_bytes);
        let request_name = format!("attempt-{attempt:04}.request.json");
        let result_name = format!("attempt-{attempt:04}.result.json");
        // publish is no-clobber, but never accept even an identical occupied slot.
        if dir
            .join(&request_name)
            .try_exists()
            .map_err(|_| "Cannot inspect attempt slot")?
            || dir
                .join(&result_name)
                .try_exists()
                .map_err(|_| "Cannot inspect attempt slot")?
        {
            return Err("Batch attempt slot is occupied; no provider was called".into());
        }
        batch.state.attempts = attempt;
        batch.state.status = "running".into();
        batch
            .state
            .artifacts
            .insert(request_name.clone(), request_sha.clone());
        workflow::publish(&dir, &request_name, &request_bytes)?;
        let relative = Path::new("batches").join(&row.batch_id);
        record(
            &mut expected,
            relative.join(&request_name),
            Some(&request_bytes),
        );
        let state_bytes = encoded(&batch.state)?;
        replace_changed(
            &out,
            &relative.join("state.json"),
            &state_bytes,
            &mut expected,
        )?;
        check_input(&input_path, &input)?;
        unchanged(&out, &expected)?;
        let dispatched = root.dispatched.entry(row.batch_id.clone()).or_default();
        if dispatched.keys().next_back().is_some_and(|n| *n >= attempt) {
            return Err("Dispatch reservation must advance monotonically".into());
        }
        dispatched.insert(
            attempt,
            Dispatch {
                request_sha256: request_sha.clone(),
                result_sha256: None,
            },
        );
        let root_bytes = encoded(&root)?;
        replace_changed(&out, Path::new("state.json"), &root_bytes, &mut expected)?;
        check_input(&input_path, &input)?;
        unchanged(&out, &expected)?;
        used += 1;
        total_attempts += 1;
        let request_id = request["requestId"]
            .as_str()
            .ok_or("Missing batch request ID")?;
        eprintln!(
            "Interpreting {} of {} planned batches: {} entities, {} groups (attempt {}).",
            row.batch_id,
            prepared.plan.batches.len(),
            row.entity_ids.len(),
            row.group_ids.len(),
            attempt
        );
        let result = workflow::execute(
            &root.agent,
            &dir.join(&request_name),
            options.timeout_seconds,
        )
        .map_err(|failure| failure.uncertain)
        .and_then(|(success, bytes)| {
            protocol::response(success, &bytes, request_id, &input.baseline, packet)
                .map_err(|(uncertain, _)| uncertain)
        });
        unchanged(&out, &expected)?;
        // Preserve a successful validated provider completion even when the input
        // changed during the call. Subsequent reuse/publication still rejects it.
        let (status, manifest, error) = match result {
            Ok(manifest) => ("draft", Some(manifest), None),
            Err(true) => ("indeterminate", None, Some(UNCERTAIN.to_string())),
            Err(false) => ("failed", None, Some(FAILURE.to_string())),
        };
        let completion = Completion {
            request_id: request_id.into(),
            request_sha256: request_sha.clone(),
            status: status.into(),
            manifest: manifest.clone(),
            error: error.clone(),
        };
        let result_bytes = encoded(&completion)?;
        workflow::publish(&dir, &result_name, &result_bytes)?;
        fs::File::open(&dir)
            .and_then(|file| file.sync_all())
            .map_err(|_| "Cannot sync immutable batch completion")?;
        record(
            &mut expected,
            relative.join(&result_name),
            Some(&result_bytes),
        );
        let result_sha = hash(&result_bytes);
        batch
            .state
            .artifacts
            .insert(result_name, result_sha.clone());
        root.dispatched
            .get_mut(&row.batch_id)
            .and_then(|attempts| attempts.get_mut(&attempt))
            .ok_or("Missing dispatch reservation")?
            .result_sha256 = Some(result_sha);
        let root_bytes = encoded(&root)?;
        replace_changed(&out, Path::new("state.json"), &root_bytes, &mut expected)?;
        if let Some(manifest) = &manifest {
            let bytes = encoded(manifest)?;
            workflow::publish(&dir, "manifest.json", &bytes)?;
            record(&mut expected, relative.join("manifest.json"), Some(&bytes));
            batch
                .state
                .artifacts
                .insert("manifest.json".into(), hash(&bytes));
        }
        batch.state.status = status.into();
        batch.manifest = manifest;
        batch.request_sha256 = Some(request_sha);
        batch.error = error;
        let state_bytes = encoded(&batch.state)?;
        replace_changed(
            &out,
            &relative.join("state.json"),
            &state_bytes,
            &mut expected,
        )?;
        drop(child_lock);
        unchanged(&out, &expected)?;
        current = aggregate(&prepared.plan, &plan_sha, &input.baseline, &batches);
        expected = write_checkpoint(
            &out,
            &mut root,
            &current,
            &input.baseline,
            &input_path,
            &input,
            &expected,
            &prepared,
            &mut batches,
        )?;
        unchanged(&out, &expected)?;
        if status != "draft" {
            break;
        }
    }
    check_input(&input_path, &input)?;
    unchanged(&out, &expected)?;
    Ok(report(&out, &current, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct BarrierReset;

    impl Drop for BarrierReset {
        fn drop(&mut self) {
            CHECKPOINT_RETURN_BARRIER.with(|barrier| {
                let _ = barrier.borrow_mut().take();
            });
        }
    }

    fn checkpoint_return_preserves_authority(recovering: bool) {
        // Keep the small fixture disk-backed and framework-cleaned. No extractor,
        // provider, executable resolution or subprocess is involved in this test.
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").expect("Test requires a home directory"))
                    .join(".cache")
            });
        let parent = absolute(&cache.join("agent-test-runs")).unwrap();
        fs::create_dir_all(&parent).unwrap();
        let directory = tempfile::Builder::new()
            .prefix("interpretation-checkpoint-barrier-")
            .tempdir_in(parent)
            .unwrap();
        let evidence = crate::analysis::Evidence {
            schema_version: "ideomancer.evidence.v1".into(),
            snapshot_id: "checkpoint-barrier".into(),
            extractor_version: "synthetic".into(),
            python_version: "3.12.synthetic".into(),
            language: None,
            files: vec![crate::analysis::SourceFile {
                path: "example.py".into(),
                sha256: "a".repeat(64),
            }],
            facts: vec![crate::analysis::Fact {
                id: "module".into(),
                kind: "module".into(),
                path: "example.py".into(),
                symbol: "example".into(),
                line: 1,
                end_line: 1,
                value: String::new(),
            }],
            diagnostics: vec![],
            complete: true,
        };
        let catalog = crate::catalog::build(&evidence, "/synthetic/checkpoint-barrier").unwrap();
        let baseline =
            view_model::build(&catalog, &evidence, &"b".repeat(64), &"c".repeat(64)).unwrap();
        let baseline_bytes = encoded(&baseline).unwrap();
        let input_path = directory.path().join("input.json");
        fs::write(&input_path, &baseline_bytes).unwrap();
        let input = saved_input_with_completeness(&input_path, false).unwrap();
        let prepared = planner::prepare(&baseline, &hash(&baseline_bytes)).unwrap();
        assert_eq!(prepared.plan.batches.len(), 1);
        let plan_bytes = encoded(&prepared.plan).unwrap();
        let mut root = Root {
            schema_version: VERSION.into(),
            invocation_sha256: hash(b"checkpoint-barrier-invocation"),
            input_sha256: input.fingerprint.clone(),
            baseline_sha256: hash(&baseline_bytes),
            plan_sha256: hash(&plan_bytes),
            agent: directory.path().join("never-executed"),
            model: None,
            timeout_seconds: 1,
            skill_sha256: hash(INSTRUCTIONS.as_bytes()),
            policy_version: prepared.plan.policy_version.clone(),
            dispatched: BTreeMap::new(),
            publications: BTreeMap::new(),
        };
        let row = &prepared.plan.batches[0];
        let packet = &prepared.packets[&row.batch_id];
        let request = request(&root, &row.batch_id, 1, packet).unwrap();
        let request_bytes = encoded(&request).unwrap();
        let request_sha = hash(&request_bytes);
        let manifest = json!({"schemaVersion":"ideomancer.interpretation.v1",
            "baselineSha256":root.baseline_sha256,"entityOverrides":[],
            "groupOverrides":[],"uncertainties":[]});
        let completion = Completion {
            request_id: request["requestId"].as_str().unwrap().into(),
            request_sha256: request_sha.clone(),
            status: "draft".into(),
            error: None,
            manifest: Some(manifest.clone()),
        };
        let result_bytes = encoded(&completion).unwrap();
        let result_sha = hash(&result_bytes);
        root.dispatched.insert(
            row.batch_id.clone(),
            BTreeMap::from([(
                1,
                Dispatch {
                    request_sha256: request_sha.clone(),
                    result_sha256: if recovering {
                        None
                    } else {
                        Some(result_sha.clone())
                    },
                },
            )]),
        );
        let out = directory.path().join("out");
        let child = out.join("batches").join(&row.batch_id);
        fs::create_dir_all(&child).unwrap();
        let mut batch = empty_batch(&root, &row.batch_id, row.packet_sha256.as_deref().unwrap());
        batch.state.attempts = 1;
        batch.state.status = if recovering { "running" } else { "draft" }.into();
        batch
            .state
            .artifacts
            .insert("attempt-0001.request.json".into(), request_sha);
        if !recovering {
            batch
                .state
                .artifacts
                .insert("attempt-0001.result.json".into(), result_sha.clone());
            let bytes = encoded(&manifest).unwrap();
            fs::write(child.join("manifest.json"), &bytes).unwrap();
            batch
                .state
                .artifacts
                .insert("manifest.json".into(), hash(&bytes));
        }
        fs::write(out.join("baseline.json"), &baseline_bytes).unwrap();
        fs::write(out.join("plan.json"), &plan_bytes).unwrap();
        fs::write(out.join("state.json"), encoded(&root).unwrap()).unwrap();
        fs::write(child.join("packet.json"), encoded(packet).unwrap()).unwrap();
        fs::write(child.join("state.json"), encoded(&batch.state).unwrap()).unwrap();
        fs::write(child.join("attempt-0001.request.json"), request_bytes).unwrap();
        let result_path = child.join("attempt-0001.result.json");
        fs::write(&result_path, &result_bytes).unwrap();
        let mut expected = workflow::tree_snapshot(&out).unwrap();
        verify_root(&out, &root, &prepared, &baseline_bytes, &plan_bytes).unwrap();
        let loaded = load_batch(&child, &root, &row.batch_id, packet, &baseline).unwrap();
        let mut batches = BTreeMap::from([(row.batch_id.clone(), loaded)]);
        unchanged(&out, &expected).unwrap();
        let current = aggregate(&prepared.plan, &root.plan_sha256, &baseline, &batches);
        let mut changed = result_bytes;
        changed.push(b'\n');
        let tampered = changed.clone();
        let mutation_path = result_path.clone();
        let called = std::rc::Rc::new(std::cell::Cell::new(false));
        let callback_called = called.clone();
        let _reset = BarrierReset;
        CHECKPOINT_RETURN_BARRIER.with(|barrier| {
            *barrier.borrow_mut() = Some(Box::new(move || {
                callback_called.set(true);
                fs::write(mutation_path, changed).unwrap();
            }));
        });
        expected = write_checkpoint(
            &out,
            &mut root,
            &current,
            &baseline,
            &input_path,
            &input,
            &expected,
            &prepared,
            &mut batches,
        )
        .unwrap();
        assert!(called.get());
        // The caller must retain the returned authority, not recapture the
        // altered tree. Reject before further work/reporting without repair.
        assert_eq!(
            expected.as_ref().unwrap()[&Path::new("batches")
                .join(&row.batch_id)
                .join("attempt-0001.result.json")],
            Some(result_sha.clone())
        );
        assert!(unchanged(&out, &expected)
            .unwrap_err()
            .contains("storage changed"));
        assert_eq!(fs::read(&result_path).unwrap(), tampered);
        let saved: Root = read_json(&out.join("state.json")).unwrap();
        assert_eq!(
            saved.dispatched[&row.batch_id][&1].result_sha256.as_ref(),
            Some(&result_sha)
        );
    }

    #[test]
    fn initial_recovery_checkpoint_return_rejects_result_mutation() {
        checkpoint_return_preserves_authority(true);
    }

    #[test]
    fn final_success_checkpoint_return_rejects_result_mutation() {
        checkpoint_return_preserves_authority(false);
    }
}
