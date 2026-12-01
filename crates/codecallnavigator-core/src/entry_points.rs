//! Recognized entry methods and analyzer-reported aliases.
pub(crate) mod reverse;

use crate::model::GraphData;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn recognized_symbols(graph: &GraphData) -> impl Iterator<Item = &str> {
    graph
        .entry_points
        .iter()
        .flat_map(|points| {
            points
                .application_starts
                .iter()
                .chain(&points.framework_entries)
        })
        .map(String::as_str)
}

pub(crate) fn http_route_names(graph: &GraphData) -> BTreeMap<&str, BTreeSet<String>> {
    let mut names = BTreeMap::<&str, BTreeSet<String>>::new();
    let routes = graph
        .boundaries
        .iter()
        .flat_map(|inventory| &inventory.routes);
    for route in routes.filter(|route| route.kind == "http") {
        if let Some((symbol, path)) = route.symbol.as_deref().zip(route.path.as_ref()) {
            let methods = route.methods.join("/");
            let name = if methods.is_empty() {
                path.clone()
            } else {
                format!("{methods} {path}")
            };
            names.entry(symbol).or_default().insert(name);
        }
    }
    names
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryPointReachability {
    Possible,
    Direct,
}
