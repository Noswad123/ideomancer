//! Portable, producer-owned presentation of verified saved facts.
//! Validation establishes consistency, not authenticity or runtime truth.
mod batches;
mod presentation;
mod property_types;
mod python_references;
mod storage;
#[cfg(test)]
mod tests;
mod validation;

use crate::{analysis::Evidence, catalog::Catalog};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
pub(crate) use batches::aggregate_hashes;
pub(crate) use batches::{compose_batched, validate_batched};
pub(crate) use storage::{
    read_view, read_view_capture, validate_slot, validate_slot_cached, ExportReport,
};
pub(crate) use validation::validate_document;

pub(crate) fn export(path: &std::path::Path) -> Result<ExportReport, String> {
    storage::export(path)
}

const VERSION: &str = "ideomancer.view-model.v4";
const POLICY: &str = "view-model-4";
const V3_VERSION: &str = "ideomancer.view-model.v3";
const V3_POLICY: &str = "view-model-3";
const V2_VERSION: &str = "ideomancer.view-model.v2";
const V2_POLICY: &str = "view-model-2";
const LEGACY_VERSION: &str = "ideomancer.view-model.v1";
const LEGACY_POLICY: &str = "view-model-1";
const MAX_BYTES: usize = 32 * 1024 * 1024;
// Every JSON container entry is charged, including embedded facts, presentation,
// adjacency and repeated references. This deliberately bounds the whole document.
const MAX_ENTRIES: usize = 1_000_000;
const MAX_WALK: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BaselineVersion {
    V1,
    V2,
    V3,
    V4,
}

impl BaselineVersion {
    fn policy(self) -> (&'static str, &'static str) {
        match self {
            Self::V1 => (LEGACY_VERSION, LEGACY_POLICY),
            Self::V2 => (V2_VERSION, V2_POLICY),
            Self::V3 => (V3_VERSION, V3_POLICY),
            Self::V4 => (VERSION, POLICY),
        }
    }
}

pub(crate) fn baseline_version(document: &Value) -> Result<BaselineVersion, String> {
    validate_document(document)?;
    if !document["interpretation"].is_null() {
        return Err("Interpretation requires an uninterpreted baseline".into());
    }
    document_version(document)
}

fn document_version(document: &Value) -> Result<BaselineVersion, String> {
    match (
        text(document, "schemaVersion"),
        text(document, "producerVersion"),
    ) {
        (LEGACY_VERSION, LEGACY_POLICY) => Ok(BaselineVersion::V1),
        (V2_VERSION, V2_POLICY) => Ok(BaselineVersion::V2),
        (V3_VERSION, V3_POLICY) => Ok(BaselineVersion::V3),
        (VERSION, POLICY) => Ok(BaselineVersion::V4),
        _ => Err("Unsupported view-model policy".into()),
    }
}

/// A single verified Store's producer result, never a snapshot-ID-only cache.
pub(crate) struct Canonical {
    document: Value,
    bytes: Vec<u8>,
}

fn canonical(
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
    explorer: Option<&crate::explorer::Canonical>,
) -> Result<Canonical, String> {
    canonical_version(
        catalog,
        evidence,
        catalog_sha256,
        evidence_sha256,
        explorer,
        BaselineVersion::V4,
    )
}

fn canonical_version(
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
    explorer: Option<&crate::explorer::Canonical>,
    version: BaselineVersion,
) -> Result<Canonical, String> {
    let bundle = if let Some(explorer) = explorer {
        explorer.value(&catalog.snapshot_id, catalog_sha256, evidence_sha256)?
    } else {
        serde_json::to_value(crate::explorer::model::build(catalog, evidence)?)
            .map_err(|e| e.to_string())?
    };
    let document = build_bundle_version(
        catalog,
        evidence,
        catalog_sha256,
        evidence_sha256,
        bundle,
        version,
    )?;
    let bytes = encoded(&document)?;
    Ok(Canonical { document, bytes })
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn encoded(value: &Value) -> Result<Vec<u8>, String> {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len());
            if self.0 > MAX_BYTES {
                return Err(std::io::Error::other(
                    "View document exceeds 32 MiB; nothing was truncated",
                ));
            }
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    serde_json::to_writer(&mut Count(0), value).map_err(|e| e.to_string())?;
    serde_json::to_vec(value).map_err(|e| e.to_string())
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

fn rows<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], String> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("View document requires array {key}"))
}

fn index<'a>(entries: &'a [Value], key: &str) -> Result<BTreeMap<&'a str, &'a Value>, String> {
    let mut result = BTreeMap::new();
    for entry in entries {
        let id = entry[key]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("Missing view identity")?;
        if result.insert(id, entry).is_some() {
            return Err("Duplicate view identity".into());
        }
    }
    Ok(result)
}

pub(crate) fn build(
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
) -> Result<Value, String> {
    build_version(
        catalog,
        evidence,
        catalog_sha256,
        evidence_sha256,
        BaselineVersion::V4,
    )
}

pub(crate) fn build_version(
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
    version: BaselineVersion,
) -> Result<Value, String> {
    let bundle = serde_json::to_value(crate::explorer::model::build(catalog, evidence)?)
        .map_err(|e| e.to_string())?;
    build_bundle_version(
        catalog,
        evidence,
        catalog_sha256,
        evidence_sha256,
        bundle,
        version,
    )
}

/// Reuse only this loaded Store's already grounded presentation. Hash identities
/// come from the caller's frozen saved-input snapshot, never a global cache key.
pub(crate) fn baseline_for_store(
    store: &crate::discovery::Store,
    catalog_sha256: &str,
    evidence_sha256: &str,
) -> Result<Value, String> {
    baseline_for_store_version(store, catalog_sha256, evidence_sha256, BaselineVersion::V4)
}

pub(crate) fn baseline_for_store_version(
    store: &crate::discovery::Store,
    catalog_sha256: &str,
    evidence_sha256: &str,
    version: BaselineVersion,
) -> Result<Value, String> {
    if version != BaselineVersion::V4 {
        return canonical_version(
            &store.catalog,
            &store.evidence,
            catalog_sha256,
            evidence_sha256,
            store.explorer.as_ref(),
            version,
        )
        .map(|cached| cached.document);
    }
    if let Some(cached) = &store.view_model {
        let input = &cached.document["input"];
        if cached.document["schemaVersion"] != VERSION
            || input["catalogSha256"] != catalog_sha256
            || input["evidenceSha256"] != evidence_sha256
            || input["snapshotId"] != store.catalog.snapshot_id
            || input["extractorVersion"] != store.catalog.extractor_version
        {
            return Err("Cached view model does not bind this saved input".into());
        }
        return Ok(cached.document.clone());
    }
    canonical(
        &store.catalog,
        &store.evidence,
        catalog_sha256,
        evidence_sha256,
        store.explorer.as_ref(),
    )
    .map(|cached| cached.document)
}

fn build_bundle_version(
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
    bundle: Value,
    version: BaselineVersion,
) -> Result<Value, String> {
    let receivers = presentation::receivers(catalog, evidence)?;
    let observations = if version == BaselineVersion::V1 || evidence.is_javascript() {
        Vec::new()
    } else if matches!(version, BaselineVersion::V3 | BaselineVersion::V4) {
        python_references::derive_v3(evidence, &bundle)?
    } else {
        python_references::derive(evidence, &bundle)?
    };
    let effective: Vec<_> = rows(&bundle, "relationships")?
        .iter()
        .chain(&observations)
        .cloned()
        .collect();
    let properties = if version == BaselineVersion::V4 {
        property_types::derive(evidence, &bundle, &effective)?
    } else {
        Vec::new()
    };
    let mut presentation = if version == BaselineVersion::V1 {
        presentation::build(&bundle, &receivers)?
    } else if matches!(version, BaselineVersion::V3 | BaselineVersion::V4) {
        presentation::build_v3(&bundle, &receivers, &effective)?
    } else {
        presentation::build_with_relationships(&bundle, &receivers, &effective)?
    };
    if version == BaselineVersion::V4 {
        property_types::present(&bundle, &properties, &mut presentation)?;
    }
    let (schema, policy) = version.policy();
    let mut document = json!({
        "schemaVersion": schema,
        "producerVersion": policy,
        "input": {"snapshotId": bundle["snapshotId"], "extractorVersion": bundle["extractorVersion"],
            "catalogSha256": catalog_sha256, "evidenceSha256": evidence_sha256,
            "bundleSha256": hash(&encoded(&bundle)?)},
        "bundle": bundle, "presentation": presentation, "interpretation": null
    });
    if version != BaselineVersion::V1 {
        document["relationshipObservations"] = json!(observations);
    }
    if version == BaselineVersion::V4 {
        document["propertyTypeEvidence"] = json!(properties);
    }
    validate_document(&document)?;
    Ok(document)
}

/// Apply draft naming overlays only. Aggregate membership is batch-local;
/// legacy packet delivery remains the interpreter's responsibility.
pub(crate) fn compose(
    baseline: &Value,
    manifest: &Value,
    request_sha256: &str,
    packet_sha256: &str,
) -> Result<Value, String> {
    validate_document(baseline)?;
    if !baseline["interpretation"].is_null() {
        return Err("Composition requires an uninterpreted baseline".into());
    }
    let mut result = baseline.clone();
    apply_manifest(&mut result, manifest)?;
    if !validation::sha(request_sha256) || !validation::sha(packet_sha256) {
        return Err("Invalid interpretation request/packet SHA-256".into());
    }
    batches::check_hashes(manifest, request_sha256, packet_sha256)?;
    result["interpretation"] = json!({"manifest":manifest,"requestSha256":request_sha256,
        "packetSha256":packet_sha256,"status":"draft"});
    validate_document(&result)?;
    Ok(result)
}

pub(crate) fn apply_manifest(document: &mut Value, manifest: &Value) -> Result<(), String> {
    validation::budget(manifest)?;
    let folded;
    let manifest = if manifest["schemaVersion"] == batches::VERSION {
        folded = batches::fold(manifest, document)?;
        &folded
    } else {
        batches::validate_single(manifest)?;
        manifest
    };
    validation::keys(
        manifest,
        "schemaVersion baselineSha256 entityOverrides groupOverrides uncertainties",
    )?;
    if manifest["schemaVersion"] != "ideomancer.interpretation.v1"
        || manifest["baselineSha256"] != hash(&encoded(document)?)
    {
        return Err("Interpretation manifest does not bind this exact baseline".into());
    }
    let citations = baseline_citations(document)?;
    apply_overrides(document, manifest, &citations)
}

fn baseline_citations(document: &Value) -> Result<BTreeSet<String>, String> {
    let mut citations = BTreeSet::new();
    for entity in rows(&document["bundle"], "entities")? {
        citations.insert(text(&entity["source"], "factId").to_string());
        for member in rows(entity, "members")? {
            if let Some(id) = member["source"]["factId"].as_str() {
                citations.insert(id.into());
            }
        }
    }
    for key in ["calls", "relationships"] {
        for row in rows(&document["bundle"], key)? {
            if key == "calls" {
                citations.insert(text(&row["source"], "factId").into());
            } else {
                for source in rows(row, "sources")? {
                    citations.insert(text(source, "factId").into());
                }
            }
        }
    }
    for group in rows(&document["presentation"], "groups")? {
        for id in rows(group, "evidenceIds")? {
            citations.insert(id.as_str().ok_or("Invalid evidence ID")?.into());
        }
    }
    if matches!(
        document_version(document)?,
        BaselineVersion::V2 | BaselineVersion::V3 | BaselineVersion::V4
    ) {
        for observation in rows(document, "relationshipObservations")? {
            for source in rows(observation, "sources")? {
                citations.insert(text(source, "factId").into());
            }
        }
    }
    if document_version(document)? == BaselineVersion::V4 {
        for property in rows(document, "propertyTypeEvidence")? {
            for declaration in rows(property, "declarations")? {
                for source in rows(declaration, "sources")? {
                    citations.insert(text(source, "factId").into());
                }
            }
        }
    }
    Ok(citations)
}

fn apply_overrides(
    document: &mut Value,
    manifest: &Value,
    citations: &BTreeSet<String>,
) -> Result<(), String> {
    for (overrides, target, identity, fields) in [
        (
            "entityOverrides",
            "entities",
            "entityId",
            "entityId label secondaryLabel description evidenceIds rationale",
        ),
        (
            "groupOverrides",
            "groups",
            "groupId",
            "groupId label description evidenceIds rationale",
        ),
    ] {
        let mut seen = BTreeSet::new();
        for item in rows(manifest, overrides)? {
            validation::keys(item, fields)?;
            let id = item[identity].as_str().ok_or("Missing override identity")?;
            if !seen.insert(id) {
                return Err("Duplicate interpretation target".into());
            }
            for key in ["label", "description", "rationale"] {
                validation::string(&item[key], key == "description")?;
            }
            if target == "entities" {
                validation::string(&item["secondaryLabel"], true)?;
            }
            let proof = rows(item, "evidenceIds")?;
            if proof.is_empty() {
                return Err("Interpretation override requires citations".into());
            }
            let mut seen_proof = BTreeSet::new();
            for proof in proof {
                let proof = proof.as_str().ok_or("Invalid interpretation citation")?;
                if !citations.contains(proof) || !seen_proof.insert(proof) {
                    return Err("Unknown or duplicate interpretation citation".into());
                }
            }
            let entries = document["presentation"][target]
                .as_array_mut()
                .ok_or("Missing presentation")?;
            let row = entries
                .iter_mut()
                .find(|r| text(r, if target == "groups" { "id" } else { "entityId" }) == id)
                .ok_or("Unknown interpretation target")?;
            for field in ["label", "description"] {
                row[field] = item[field].clone();
            }
            if target == "entities" {
                row["secondaryLabel"] = item["secondaryLabel"].clone();
                row["searchText"] = json!(format!(
                    "{} {} {} {}",
                    text(row, "searchText"),
                    text(item, "label"),
                    text(item, "secondaryLabel"),
                    text(item, "description")
                )
                .to_lowercase());
                for node in document["presentation"]["navigation"]["nodes"]
                    .as_array_mut()
                    .ok_or("Missing navigation")?
                {
                    if node["entityId"] == id {
                        node["label"] = item["label"].clone();
                    }
                }
            } else {
                row["basis"] = json!("interpreted");
            }
        }
    }
    for uncertainty in rows(manifest, "uncertainties")? {
        validation::string(uncertainty, false)?;
    }
    Ok(())
}
