//! The Rust oracle reads the real fixture directory. Blood consumes its raw entries.
use anyhow::Result;
use codecallnavigator_core::{
    discovery::{BuildDiscovery, CargoOptions, configure_cargo, discover, target_from_file},
    fingerprint::{ScanRoot, capture_excluding, collect_inputs},
};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

#[derive(Deserialize)]
struct Request {
    root: PathBuf,
    explicit: Option<PathBuf>,
    cargo: Option<CargoOptions>,
    broad: Vec<PathBuf>,
    required: Vec<PathBuf>,
    outputs: Vec<PathBuf>,
    probes: Vec<PathBuf>,
    sources_only: bool,
}

pub(super) fn evaluate(input: &str) -> Result<String> {
    let q: Request = serde_json::from_str(input)?;
    let mut targets = match q.explicit {
        Some(path) => vec![target_from_file(&path)?],
        None => discover(&q.root)?,
    };
    configure_cargo(&mut targets, q.cargo)?;
    let mut result = serde_json::to_value(BuildDiscovery::from_targets(targets))?;
    for target in result["targets"].as_array_mut().expect("target array") {
        target
            .as_object_mut()
            .expect("target")
            .entry("cargo")
            .or_insert(json!(null));
    }
    let roots = q
        .broad
        .into_iter()
        .map(ScanRoot::Broad)
        .chain(q.required.into_iter().map(ScanRoot::Required))
        .collect::<Vec<_>>();
    let paths = collect_inputs(&roots, &q.outputs, q.sources_only)?;
    let captured = capture_excluding(paths.iter().cloned().chain(q.probes), &q.outputs)?;
    let observations = captured
        .into_iter()
        .map(|f| json!([f.path, f.kind, f.hash, f.excluded_children, f.missing]))
        .collect::<Vec<_>>();
    Ok(serde_json::to_string(&(result, paths, observations))?)
}
