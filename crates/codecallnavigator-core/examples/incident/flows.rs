//! Check each body against its immutable analyzed file, without layout or expansion.
use anyhow::{Result, ensure};
use codecallnavigator_core::flow::{FlowInventory, checked_chart};

#[derive(serde::Deserialize)]
struct Request {
    inventory: FlowInventory,
    sources: Vec<String>,
}

pub(super) fn evaluate(input: &str) -> Result<String> {
    let Request { inventory, sources } = serde_json::from_str(input)?;
    ensure!(
        inventory.functions.len() == sources.len(),
        "Expected one analyzed source per body"
    );
    let charts = inventory
        .functions
        .iter()
        .zip(sources)
        .map(|(function, content)| checked_chart(function, &content))
        .collect::<Result<Vec<_>>>()?;
    Ok(serde_json::to_string(&(inventory, charts))?)
}
