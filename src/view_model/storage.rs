use super::*;
use crate::{discovery, workflow};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const RECEIPT_VERSION: &str = "ideomancer.view-receipt.v1";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportReport {
    schema_version: &'static str,
    catalog_directory: PathBuf,
    bundle: PathBuf,
    receipt: PathBuf,
    view_model: PathBuf,
    view_model_sha256: String,
    view_receipt: PathBuf,
    snapshot_id: String,
    pub complete: bool,
    reused: bool,
    warnings: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Receipt {
    schema_version: String,
    producer_version: String,
    snapshot_id: String,
    catalog_sha256: String,
    evidence_sha256: String,
    bundle_sha256: String,
    model_sha256: String,
}

pub(super) fn receipt(model: &Value, bytes: &[u8]) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&Receipt {
        schema_version: RECEIPT_VERSION.into(),
        producer_version: text(model, "producerVersion").into(),
        snapshot_id: text(&model["input"], "snapshotId").into(),
        catalog_sha256: text(&model["input"], "catalogSha256").into(),
        evidence_sha256: text(&model["input"], "evidenceSha256").into(),
        bundle_sha256: text(&model["input"], "bundleSha256").into(),
        model_sha256: hash(bytes),
    })
    .map_err(|e| e.to_string())
}

fn validate_known(path: &Path, model: &Value, bytes: &[u8]) -> Result<(), String> {
    workflow::managed_files(path, &["model.json", "receipt.json"], &[])?;
    let saved_receipt = discovery::read(&path.join("receipt.json"))?;
    // Typed parse rejects unknown/duplicate fields. Canonical byte equality also
    // binds the policy, input artifacts and the embedded structural bundle.
    let _: Receipt = serde_json::from_slice(&saved_receipt).map_err(|e| e.to_string())?;
    if saved_receipt != receipt(model, bytes)? || read_bytes(&path.join("model.json"))? != bytes {
        return Err("View-model slot does not match saved facts and producer policy".into());
    }
    Ok(())
}

/// Caller holds the catalog lock and has verified these exact saved inputs.
/// Deliberately never calls discovery::load: validation must not recurse.
pub(crate) fn validate_slot(
    path: &Path,
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
) -> Result<Canonical, String> {
    let canonical = canonical_version(
        catalog,
        evidence,
        catalog_sha256,
        evidence_sha256,
        None,
        slot_version(path)?,
    )?;
    validate_known(path, &canonical.document, &canonical.bytes)?;
    Ok(canonical)
}

fn slot_version(path: &Path) -> Result<BaselineVersion, String> {
    match path.file_name().and_then(|name| name.to_str()) {
        Some("view-model") => Ok(BaselineVersion::V1),
        Some("view-model-v2") => Ok(BaselineVersion::V2),
        Some("view-model-v3") => Ok(BaselineVersion::V3),
        Some("view-model-v4") => Ok(BaselineVersion::V4),
        _ => Err("Unknown managed view-model slot".into()),
    }
}

pub(crate) fn validate_slot_cached(
    path: &Path,
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
    explorer: Option<&crate::explorer::Canonical>,
) -> Result<Canonical, String> {
    let Some(explorer) = explorer else {
        return super::validate_slot(path, catalog, evidence, catalog_sha256, evidence_sha256);
    };
    let canonical = canonical_version(
        catalog,
        evidence,
        catalog_sha256,
        evidence_sha256,
        Some(explorer),
        slot_version(path)?,
    )?;
    validate_known(path, &canonical.document, &canonical.bytes)?;
    Ok(canonical)
}

pub(crate) fn export(path: &Path) -> Result<ExportReport, String> {
    // Preserve the v1 slot and receipt exactly, using its existing publication
    // lifecycle first. The second lock protects this separate managed slot.
    let legacy = crate::explorer::export(path)?;
    let legacy_json = serde_json::to_value(&legacy).map_err(|e| e.to_string())?;
    let _lock = workflow::Lock::acquire(path)?;
    let initial = workflow::tree_snapshot(path)?.ok_or("Catalog directory does not exist")?;
    let mut store = discovery::load_locked(path)?;
    if workflow::tree_snapshot(&store.directory)?.as_ref() != Some(&initial) {
        return Err("Catalog changed during view validation".into());
    }
    if legacy_json["snapshotId"] != store.catalog.snapshot_id
        || legacy_json["catalogDirectory"] != json!(store.directory)
    {
        return Err("Catalog changed between explorer and view-model exports".into());
    }
    let identity = |name: &str| {
        initial
            .get(Path::new(name))
            .and_then(Option::as_deref)
            .ok_or_else(|| format!("Missing saved identity: {name}"))
    };
    let canonical = match store.view_model.take() {
        Some(canonical) => canonical,
        None => canonical(
            &store.catalog,
            &store.evidence,
            identity("catalog.json")?,
            identity("evidence.json")?,
            store.explorer.as_ref(),
        )?,
    };
    let model = &canonical.document;
    if model["input"]["catalogSha256"] != identity("catalog.json")?
        || model["input"]["evidenceSha256"] != identity("evidence.json")?
        || model["input"]["snapshotId"] != store.catalog.snapshot_id
    {
        return Err("View-model canonical cache input mismatch".into());
    }
    let bytes = &canonical.bytes;
    let receipt_bytes = receipt(model, bytes)?;
    let base = crate::analyze::create_storage(&store.directory.join("views"))?;
    let destination = base.join("view-model-v4");
    let previous = workflow::tree_snapshot(&destination)?;
    let reused = previous.is_some();
    if reused {
        validate_known(&destination, model, bytes)?;
    }
    let stage = if reused {
        None
    } else {
        let stage = tempfile::Builder::new()
            .prefix(".view-model-v4-init-")
            .tempdir_in(&base)
            .map_err(|e| e.to_string())?;
        discovery::write_new(&stage.path().join("model.json"), bytes)?;
        discovery::write_new(&stage.path().join("receipt.json"), &receipt_bytes)?;
        validate_known(stage.path(), model, bytes)?;
        Some(stage)
    };
    let mut expected = initial.clone();
    expected.entry(PathBuf::from("views")).or_insert(None);
    let mut current = workflow::tree_snapshot(&store.directory)?
        .ok_or("Catalog disappeared during view export")?;
    if let Some(stage) = &stage {
        let relative = stage
            .path()
            .strip_prefix(&store.directory)
            .map_err(|e| e.to_string())?;
        current.retain(|path, _| !path.starts_with(relative));
    }
    if current != expected {
        return Err("Catalog storage changed before view publication".into());
    }
    if let Some(stage) = stage {
        let staged = stage.path().to_path_buf();
        workflow::publish_current(stage, &staged, &destination, previous.as_ref())?;
    }
    validate_known(&destination, model, bytes)?;
    let mut published = workflow::tree_snapshot(&store.directory)?
        .ok_or("Catalog disappeared after publication")?;
    published.retain(|path, _| !path.starts_with("views/view-model-v4"));
    expected.retain(|path, _| !path.starts_with("views/view-model-v4"));
    if published != expected {
        return Err("Catalog storage changed during view publication".into());
    }
    Ok(ExportReport {
        schema_version: "ideomancer.view-export.v1",
        catalog_directory: store.directory.clone(),
        bundle: store.directory.join("views/explorer/bundle.json"),
        receipt: store.directory.join("views/explorer/receipt.json"),
        view_model: destination.join("model.json"),
        view_model_sha256: hash(bytes),
        view_receipt: destination.join("receipt.json"),
        snapshot_id: store.catalog.snapshot_id,
        complete: legacy.complete,
        reused: reused && legacy_json["reused"] == true,
        warnings: rows(&model["bundle"], "warnings")?
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
    })
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_BYTES as u64
    {
        return Err("View input must be a regular non-symlink file of at most 32 MiB".into());
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(
            (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32,
        );
    }
    let file = options.open(path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("View input is not regular".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_BYTES {
        return Err("View input exceeds 32 MiB".into());
    }
    Ok(bytes)
}

// Value's default map visitor accepts duplicate keys. Portable input must not
// silently erase an earlier identity or nullable field before validation.
struct Unique(Value);

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Unique;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("JSON without duplicate object keys")
            }
            fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Unique, E> {
                Ok(Unique(json!(value)))
            }
            fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Unique, E> {
                Ok(Unique(json!(value)))
            }
            fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Unique, E> {
                Ok(Unique(json!(value)))
            }
            fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Unique, E> {
                serde_json::Number::from_f64(value)
                    .map(|n| Unique(Value::Number(n)))
                    .ok_or_else(|| E::custom("Nonfinite JSON number"))
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Unique, E> {
                Ok(Unique(json!(value)))
            }
            fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Unique, E> {
                Ok(Unique(Value::String(value)))
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Unique, A::Error> {
                let mut values = Vec::new();
                while let Some(Unique(value)) = seq.next_element()? {
                    if values.len() >= MAX_ENTRIES {
                        return Err(serde::de::Error::custom("JSON array exceeds entry budget"));
                    }
                    values.push(value);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Unique, A::Error> {
                let mut values = serde_json::Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if values.len() >= MAX_ENTRIES || values.contains_key(&key) {
                        return Err(serde::de::Error::custom(
                            "Duplicate JSON key or oversized object",
                        ));
                    }
                    let Unique(value) = map.next_value()?;
                    values.insert(key, value);
                }
                Ok(Unique(Value::Object(values)))
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

pub(crate) fn read_view(path: &Path) -> Result<Value, String> {
    read_view_capture(path).map(|(document, _)| document)
}

pub(crate) fn read_view_capture(path: &Path) -> Result<(Value, String), String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if metadata.file_type().is_symlink() {
        return Err("View input must not be a symlink".into());
    }
    if metadata.is_dir() {
        let _lock = workflow::Lock::acquire(path)?;
        let initial = workflow::tree_snapshot(path)?.ok_or("Missing catalog")?;
        let mut store = discovery::load_locked(path)?;
        if workflow::tree_snapshot(&store.directory)?.as_ref() != Some(&initial) {
            return Err("Saved catalog changed during read".into());
        }
        let identity = |name: &str| {
            initial
                .get(Path::new(name))
                .and_then(Option::as_deref)
                .ok_or("Missing saved identity")
        };
        let canonical = match store.view_model.take() {
            Some(canonical) => canonical,
            None => canonical(
                &store.catalog,
                &store.evidence,
                identity("catalog.json")?,
                identity("evidence.json")?,
                store.explorer.as_ref(),
            )?,
        };
        let digest = hash(&canonical.bytes);
        return Ok((canonical.document, digest));
    }
    let bytes = read_bytes(path)?;
    let Unique(value) =
        serde_json::from_str(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    validate_document(&value)?;
    Ok((value, hash(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_json_keys_are_rejected_before_projection() {
        assert!(serde_json::from_str::<Unique>(
            r#"{"input":{"snapshotId":"first","snapshotId":"second"}}"#
        )
        .is_err());
    }
}
