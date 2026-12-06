//! Current-only explorer exports derived exclusively from verified saved catalogs.
pub(crate) mod model;

use crate::{analysis::Evidence, catalog::Catalog, discovery, workflow};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const MAX_BYTES: usize = 16 * 1024 * 1024;
const RECEIPT_VERSION: &str = "ideomancer.explorer-receipt.v1";
const EXPORTER_VERSION: &str = "explorer-1";

// Only this module can construct canonical bytes. The cache belongs to one
// loaded Store, not a process-wide or snapshot-ID-only authority.
pub(crate) struct Canonical {
    bytes: Vec<u8>,
    catalog_sha256: String,
    evidence_sha256: String,
    snapshot_id: String,
    complete: bool,
    warnings: Vec<String>,
}

impl Canonical {
    /// Reuse only this Store's grounded bytes, with exact saved input bindings.
    pub(crate) fn value(
        &self,
        snapshot_id: &str,
        catalog_sha256: &str,
        evidence_sha256: &str,
    ) -> Result<serde_json::Value, String> {
        if self.snapshot_id != snapshot_id
            || self.catalog_sha256 != catalog_sha256
            || self.evidence_sha256 != evidence_sha256
        {
            return Err("Explorer canonical cache input mismatch".into());
        }
        serde_json::from_slice(&self.bytes).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
thread_local! {
    static MODEL_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportReport {
    schema_version: &'static str,
    catalog_directory: PathBuf,
    bundle: PathBuf,
    receipt: PathBuf,
    snapshot_id: String,
    pub complete: bool,
    reused: bool,
    warnings: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Receipt {
    schema_version: String,
    snapshot_id: String,
    exporter_version: String,
    catalog_sha256: String,
    evidence_sha256: String,
    bundle_sha256: String,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

struct Count(usize);

impl Write for Count {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self.0.saturating_add(bytes.len());
        if self.0 > MAX_BYTES {
            return Err(io::Error::other(
                "Explorer JSON exceeds 16 MiB; nothing was truncated",
            ));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// Count compact JSON before reserving output. No trailing newline is emitted.
fn encoded(value: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut count = Count(0);
    serde_json::to_writer(&mut count, value).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(count.0)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut bytes, value).map_err(|e| e.to_string())?;
    if bytes.len() != count.0 {
        return Err("Explorer serialization changed during size accounting".into());
    }
    Ok(bytes)
}

fn canonical(
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
) -> Result<Canonical, String> {
    #[cfg(test)]
    MODEL_BUILDS.with(|count| count.set(count.get() + 1));
    let bundle = model::build(catalog, evidence)?;
    Ok(Canonical {
        bytes: encoded(&bundle)?,
        catalog_sha256: catalog_sha256.into(),
        evidence_sha256: evidence_sha256.into(),
        snapshot_id: catalog.snapshot_id.clone(),
        complete: bundle.complete,
        warnings: bundle.warnings,
    })
}

/// Caller has validated the saved catalog/evidence and holds its catalog lock.
/// This does not load a catalog or inspect live sources, avoiding loader recursion.
pub(crate) fn validate(
    path: &Path,
    catalog: &Catalog,
    evidence: &Evidence,
    catalog_sha256: &str,
    evidence_sha256: &str,
) -> Result<Canonical, String> {
    let canonical = canonical(catalog, evidence, catalog_sha256, evidence_sha256)?;
    validate_known(
        path,
        &catalog.snapshot_id,
        catalog_sha256,
        evidence_sha256,
        &canonical,
    )?;
    Ok(canonical)
}

/// Recheck disk artifacts against the same Store's already grounded projection.
/// Original byte identities must still match; receipt hashes alone never suffice.
pub(crate) fn validate_known(
    path: &Path,
    snapshot_id: &str,
    catalog_sha256: &str,
    evidence_sha256: &str,
    canonical: &Canonical,
) -> Result<(), String> {
    if canonical.snapshot_id != snapshot_id
        || canonical.catalog_sha256 != catalog_sha256
        || canonical.evidence_sha256 != evidence_sha256
    {
        return Err("Explorer canonical cache does not match the loaded catalog/evidence".into());
    }
    workflow::managed_files(path, &["bundle.json", "receipt.json"], &[])?;
    let receipt: Receipt = serde_json::from_slice(&discovery::read(&path.join("receipt.json"))?)
        .map_err(|e| format!("Invalid explorer receipt: {e}"))?;
    if receipt.schema_version != RECEIPT_VERSION
        || receipt.exporter_version != EXPORTER_VERSION
        || receipt.snapshot_id != snapshot_id
        || receipt.catalog_sha256 != catalog_sha256
        || receipt.evidence_sha256 != evidence_sha256
    {
        return Err(
            "Explorer receipt does not match the saved catalog/evidence or exporter policy".into(),
        );
    }
    let bytes = discovery::read(&path.join("bundle.json"))?;
    if bytes.len() > MAX_BYTES || hash(&bytes) != receipt.bundle_sha256 {
        return Err("Explorer bundle size or integrity failure".into());
    }
    if bytes != canonical.bytes {
        return Err("Explorer bundle does not match its saved evidence and builder policy".into());
    }
    Ok(())
}

pub(crate) fn export(path: &Path) -> Result<ExportReport, String> {
    let _lock = workflow::Lock::acquire(path)?;
    let initial = workflow::tree_snapshot(path)?.ok_or("Catalog directory does not exist")?;
    let mut store = discovery::load_locked(path)?;
    if workflow::tree_snapshot(&store.directory)?.as_ref() != Some(&initial) {
        return Err("Catalog storage changed during validation".into());
    }
    let catalog_sha256 = initial
        .get(Path::new("catalog.json"))
        .and_then(Option::as_deref)
        .ok_or("Missing saved catalog identity")?;
    let evidence_sha256 = initial
        .get(Path::new("evidence.json"))
        .and_then(Option::as_deref)
        .ok_or("Missing saved evidence identity")?;
    if store.explorer.is_none() {
        store.explorer = Some(canonical(
            &store.catalog,
            &store.evidence,
            catalog_sha256,
            evidence_sha256,
        )?);
    }
    let canonical = store
        .explorer
        .as_ref()
        .ok_or("Missing canonical explorer data")?;
    let bytes = &canonical.bytes;
    let receipt = encoded(&Receipt {
        schema_version: RECEIPT_VERSION.into(),
        snapshot_id: store.catalog.snapshot_id.clone(),
        exporter_version: EXPORTER_VERSION.into(),
        catalog_sha256: catalog_sha256.into(),
        evidence_sha256: evidence_sha256.into(),
        bundle_sha256: hash(bytes),
    })?;
    let base = crate::analyze::create_storage(&store.directory.join("views"))?;
    let destination = base.join("explorer");
    // Account for the sole allowed parent-directory creation on a fresh catalog.
    let mut expected = initial.clone();
    expected.entry(PathBuf::from("views")).or_insert(None);
    let previous = workflow::tree_snapshot(&destination)?;
    let reused = previous.is_some()
        && discovery::read(&destination.join("bundle.json"))?.as_slice() == bytes.as_slice()
        && discovery::read(&destination.join("receipt.json"))? == receipt;
    let stage = if reused {
        None
    } else {
        let stage = tempfile::Builder::new()
            .prefix(".explorer-init-")
            .tempdir_in(&base)
            .map_err(|e| e.to_string())?;
        discovery::write_new(&stage.path().join("bundle.json"), bytes)?;
        discovery::write_new(&stage.path().join("receipt.json"), &receipt)?;
        validate_known(
            stage.path(),
            &store.catalog.snapshot_id,
            catalog_sha256,
            evidence_sha256,
            canonical,
        )?;
        Some(stage)
    };
    // Include all old views/caches and original artifact bytes, but exclude our
    // private stage. This catches noncooperating writers despite the slot lock.
    let mut current =
        workflow::tree_snapshot(&store.directory)?.ok_or("Catalog disappeared during export")?;
    if let Some(stage) = &stage {
        let relative = stage
            .path()
            .strip_prefix(&store.directory)
            .map_err(|e| e.to_string())?;
        current.retain(|path, _| !path.starts_with(relative));
    }
    if current != expected {
        return Err("Catalog storage changed before explorer publication".into());
    }
    if let Some(stage) = stage {
        let staged = stage.path().to_path_buf();
        workflow::publish_current(stage, &staged, &destination, previous.as_ref())?;
    }
    validate_known(
        &destination,
        &store.catalog.snapshot_id,
        catalog_sha256,
        evidence_sha256,
        canonical,
    )?;
    for name in ["catalog.json", "evidence.json", "receipt.json"] {
        if initial.get(Path::new(name)).and_then(Option::as_deref)
            != Some(hash(&discovery::read(&store.directory.join(name))?).as_str())
        {
            return Err("Saved catalog identity changed during explorer publication".into());
        }
    }
    discovery::write_views_index(&store)?;
    let canonical = store
        .explorer
        .take()
        .ok_or("Missing canonical explorer data")?;
    Ok(ExportReport {
        schema_version: "ideomancer.explorer-export.v1",
        catalog_directory: store.directory,
        bundle: destination.join("bundle.json"),
        receipt: destination.join("receipt.json"),
        snapshot_id: store.catalog.snapshot_id,
        complete: canonical.complete && store.catalog.complete && store.evidence.complete,
        reused,
        warnings: canonical.warnings,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;

    fn saved_catalog() -> (tempfile::TempDir, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("synthetic-app");
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("app.py"),
            "class Worker:\n    def run(self):\n        return observe()\n",
        )
        .unwrap();
        let store =
            discovery::discover_python_native(&root, &temp.path().join("catalogs")).unwrap();
        fs::remove_dir_all(&root).unwrap();
        (temp, store.directory)
    }

    #[test]
    fn one_model_build_per_fresh_export_reuse_and_loaded_store() {
        let (_temp, path) = saved_catalog();
        MODEL_BUILDS.with(|count| count.set(0));
        assert!(discovery::load(&path).unwrap().explorer.is_none());
        MODEL_BUILDS.with(|count| assert_eq!(count.get(), 0, "load without explorer"));
        let fresh = export(&path).unwrap();
        assert!(!fresh.reused);
        MODEL_BUILDS.with(|count| assert_eq!(count.get(), 1, "fresh export"));

        MODEL_BUILDS.with(|count| count.set(0));
        assert!(export(&path).unwrap().reused);
        MODEL_BUILDS.with(|count| assert_eq!(count.get(), 1, "reused export"));

        MODEL_BUILDS.with(|count| count.set(0));
        let _lock = workflow::Lock::acquire(&path).unwrap();
        let store = discovery::load_locked(&path).unwrap();
        MODEL_BUILDS.with(|count| assert_eq!(count.get(), 1, "ordinary load"));
        assert!(store.explorer.as_ref().unwrap().bytes.len() <= MAX_BYTES);
        discovery::write_views_index(&store).unwrap();
        discovery::write_views_index(&store).unwrap();
        MODEL_BUILDS.with(|count| assert_eq!(count.get(), 1, "cached index validation"));
    }

    #[test]
    fn cached_validation_still_rejects_rehashed_bundle_and_changed_source_binding() {
        let (_temp, path) = saved_catalog();
        export(&path).unwrap();
        let _lock = workflow::Lock::acquire(&path).unwrap();
        let store = discovery::load_locked(&path).unwrap();
        let cached = store.explorer.as_ref().unwrap();
        MODEL_BUILDS.with(|count| count.set(0));
        let slot = path.join("views/explorer");
        let mut bundle: serde_json::Value = serde_json::from_slice(&cached.bytes).unwrap();
        bundle["coverage"]["classes"] = serde_json::json!(999);
        let bytes = serde_json::to_vec(&bundle).unwrap();
        let receipt_path = slot.join("receipt.json");
        let original_receipt = discovery::read(&receipt_path).unwrap();
        let mut receipt: Receipt = serde_json::from_slice(&original_receipt).unwrap();
        receipt.bundle_sha256 = hash(&bytes);
        fs::write(slot.join("bundle.json"), bytes).unwrap();
        fs::write(&receipt_path, encoded(&receipt).unwrap()).unwrap();
        assert!(discovery::write_views_index(&store).is_err());

        fs::write(slot.join("bundle.json"), &cached.bytes).unwrap();
        fs::write(&receipt_path, original_receipt).unwrap();
        for name in ["catalog.json", "evidence.json"] {
            let artifact = path.join(name);
            let original = discovery::read(&artifact).unwrap();
            let mut changed = original.clone();
            changed.push(b'\n');
            fs::write(&artifact, changed).unwrap();
            assert!(discovery::write_views_index(&store).is_err(), "{name}");
            fs::write(&artifact, original).unwrap();
        }
        discovery::write_views_index(&store).unwrap();
        MODEL_BUILDS.with(|count| assert_eq!(count.get(), 0, "known-byte checks must not rebuild"));
    }
}
