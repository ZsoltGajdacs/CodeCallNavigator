//! Exercise the real read-only loader on the paired test's isolated checkout.
use anyhow::Result;
use codecallnavigator_core::{
    architecture::{self, ArchitectureFacts, FACTS_VERSION, FileFacts, Selection},
    model::GraphData,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Deserialize)]
struct Fixture {
    root: PathBuf,
    selection: Selection,
    files: Vec<FileFacts>,
}

pub(super) fn evaluate(input: &str) -> Result<Value> {
    let fixture: Fixture = serde_json::from_str(input)?;
    let loaded = architecture::load_readonly(&fixture.root, fixture.selection)?;
    // The engine serializes this tuple before consulting its generation cache.
    let signature = serde_json::to_string(&(
        fixture.selection,
        &loaded.config,
        &loaded.origin,
        &loaded.config.root,
    ))?;
    let graph = GraphData {
        architecture: Some(ArchitectureFacts {
            version: FACTS_VERSION,
            files: fixture.files,
        }),
        ..GraphData::default()
    };
    let assignments = architecture::classify(&graph, &loaded.config, loaded.origin)?;
    Ok(json!([signature, assignments]))
}
