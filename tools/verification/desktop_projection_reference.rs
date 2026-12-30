//! Staged as a core example. Feed the exact CLI snapshot and navigation rows
//! to the Rust desktop projector without opening any native windows.
extern crate codecallnavigator_core as codecallnavigator;

#[allow(dead_code, unused_imports)]
#[path = "desktop/projection.rs"]
mod projection;
#[path = "desktop/source_path.rs"]
mod source_path;

use anyhow::{Context, Result};
use codecallnavigator::{graph::GraphIndex, model::GraphData};
use projection::{GraphView, Request, Scope};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, BufRead};
use std::sync::Arc;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Navigation {
    focus: Option<String>,
    focus_target: Option<projection::FocusTarget>,
    path_from: Option<String>,
    path_to: Option<String>,
    show_path: bool,
    expanded: std::collections::HashSet<String>,
    direction: projection::FlowDirection,
    depth: Option<u32>,
    filter: codecallnavigator::graph::Filter,
    page: usize,
}

impl Navigation {
    fn request(self, graph: &GraphIndex) -> Result<Request> {
        let index = |id: Option<&str>| {
            graph
                .node_index(id.context("missing endpoint")?)
                .context("unknown endpoint")
        };
        let scope = if self.show_path {
            Scope::Path(
                index(self.path_from.as_deref())?,
                index(self.path_to.as_deref())?,
            )
        } else if let Some(id) = self.focus.as_deref() {
            Scope::Focus(index(Some(id))?)
        } else {
            Scope::Overview
        };
        Ok(Request {
            scope,
            focus_target: self.focus_target,
            expanded: self.expanded,
            direction: self.direction,
            depth: self.depth.unwrap_or(1),
            filter: self.filter,
            page: self.page,
        })
    }
}

fn facts(view: GraphView) -> Value {
    let nodes: Vec<_> = view
        .nodes
        .iter()
        .map(|n| {
            let methods: Vec<_> = n.methods.iter().map(|m| &m.id).collect();
            let within: u64 = n.within_class.counts.values().sum();
            json!([
                n.key,
                n.label,
                n.count,
                n.internal_edges,
                n.cyclic,
                n.member,
                methods,
                within
            ])
        })
        .collect();
    let edges: Vec<_> = view
        .edges
        .iter()
        .map(|e| {
            json!([
                e.from,
                e.to,
                e.count,
                e.classification.kind,
                e.classification.resolution
            ])
        })
        .collect();
    let ordering: Vec<_> = view.ordering.iter().map(|o| (o.rank, o.parent)).collect();
    json!({
        "nodes": nodes, "edges": edges, "ordering": ordering, "pages": view.pages,
        "omitted_nodes": view.omitted_nodes, "omitted_edges": view.omitted_edges,
        "hidden_nodes": view.hidden_nodes, "hidden_edges": view.hidden_edges,
        "collapsed_edges": view.collapsed_edges, "focus_keys": view.focus_keys
    })
}

fn main() -> Result<()> {
    let mut input = io::stdin().lock().lines();
    let snapshot: GraphData = serde_json::from_str(&input.next().context("missing snapshot")??)?;
    let graph = GraphIndex::new(Arc::new(snapshot))?;
    for line in input {
        let navigation: Navigation = serde_json::from_str(&line?)?;
        let request = navigation.request(&graph)?;
        let selection = projection::fixture_selection(&graph, &request);
        let view = projection::project_prepared(&graph, &request, selection);
        println!("{}", facts(view));
    }
    Ok(())
}
