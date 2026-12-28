//! Only a real Rust publication exposes both immutable objects for cross-reading.
use anyhow::{Result, ensure};
use codecallnavigator_core::artifact::{
    AnalysisLock, Artifact, local_snapshots::Store, storage::Manifest,
};
use serde::Deserialize;
use std::{fs, sync::atomic::AtomicBool};

#[derive(Deserialize)]
struct Bundle {
    manifest: String,
    structure: Vec<u8>,
    flows: Vec<u8>,
}

pub(super) fn evaluate(input: &str) -> Result<String> {
    if let Some(data) = input.strip_prefix("read:") {
        let bundle: Bundle = serde_json::from_str(data)?;
        let manifest = Manifest::from_bytes(bundle.manifest.as_bytes())?;
        let artifact = manifest.complete_with(|path| {
            if path == manifest.structure.path("structure") {
                return Ok(bundle.structure.clone());
            }
            ensure!(
                path == manifest.flows.path("flows"),
                "Unexpected graph object"
            );
            Ok(bundle.flows.clone())
        })?;
        return Ok(String::from_utf8(artifact.bytes()?)?);
    }
    let artifact = Artifact::from_bytes(input.as_bytes())?;
    let encoded = artifact.encode()?;
    let tmp = tempfile::tempdir()?;
    let project = tmp.path().join("checkout");
    fs::create_dir(&project)?;
    let root = tmp.path().join("library");
    let lock = AnalysisLock::acquire_in(&project, Store::at(root.clone()))?;
    lock.publish_encoded(&encoded, &AtomicBool::new(false))?;
    let bytes = encoded.as_ref();
    let manifest = Manifest::from_bytes(bytes)?;
    let structure = fs::read(root.join(manifest.structure.path("structure")))?;
    let flows = fs::read(root.join(manifest.flows.path("flows")))?;
    Ok(serde_json::to_string(&(
        std::str::from_utf8(bytes)?,
        blake3::hash(bytes).to_hex().to_string(),
        structure,
        flows,
    ))?)
}
