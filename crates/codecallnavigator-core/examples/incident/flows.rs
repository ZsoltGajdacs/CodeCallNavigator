//! Check immutable analyzed bodies without layout or a native window.
use anyhow::{Context, Result, ensure};
use codecallnavigator_core::flow::{
    self, CallChoice, ExpansionLimits, ExpansionRequest, FlowInventory, FunctionSource,
    OccurrencePath, checked_chart,
};
use std::sync::atomic::AtomicBool;

#[derive(serde::Deserialize)]
struct Request {
    inventory: FlowInventory,
    sources: Vec<String>,
    expansion: Option<Expansion>,
}

#[derive(serde::Deserialize)]
struct Expansion {
    root: String,
    selections: Vec<Vec<CallChoice>>,
    limits: ExpansionLimits,
}

impl Expansion {
    fn evaluate(self, inputs: &[FunctionSource<'_>]) -> Result<String> {
        let mut request = ExpansionRequest::new(self.root).with_limits(self.limits);
        for mut path in self.selections {
            let choice = path.pop().context("Expected a complete call path")?;
            request = request.select(OccurrencePath(path), choice);
        }
        let result = flow::expand(inputs, &request, &AtomicBool::new(false))?;
        result.validate()?;
        Ok(serde_json::to_string(&result)?)
    }
}

pub(super) fn evaluate(input: &str) -> Result<String> {
    let Request {
        inventory,
        sources,
        expansion,
    } = serde_json::from_str(input)?;
    ensure!(
        inventory.functions.len() == sources.len(),
        "Expected one analyzed source per body"
    );
    let inputs = inventory
        .functions
        .iter()
        .zip(&sources)
        .map(|(function, content)| FunctionSource { function, content })
        .collect::<Vec<_>>();
    if let Some(expansion) = expansion {
        return expansion.evaluate(&inputs);
    }
    let charts = inputs
        .iter()
        .map(|input| checked_chart(input.function, input.content))
        .collect::<Result<Vec<_>>>()?;
    Ok(serde_json::to_string(&(inventory, charts))?)
}
