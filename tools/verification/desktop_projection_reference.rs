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

fn connection_facts(graph: &GraphIndex, row: &Value) -> Result<Value> {
    use projection::{boundary_overview, connection_overview};
    let boundary = row.get("invocation").is_some();
    let view = if boundary {
        connection_overview::boundaries(graph, serde_json::from_value(row["invocation"].clone())?)?
    } else {
        connection_overview::entry_points(graph, serde_json::from_value(row["entries"].clone())?)?
    };
    let areas: Vec<_> = view
        .boundary_boxes
        .iter()
        .map(|area| json!([area.key, area.name, area.members]))
        .collect();
    let mut result = json!({"areas":areas});
    result["offsets"] = json!(
        view.edges
            .iter()
            .map(|edge| &edge.snapshot_edges)
            .collect::<Vec<_>>()
    );
    if boundary {
        let view = boundary_overview::layout(view, &std::sync::atomic::AtomicBool::new(false))?;
        let overview = view
            .boundary_overview
            .as_ref()
            .context("missing overview")?;
        result["points"] = Value::Array(overview.bundles.iter().map(|b| json!(b.points)).collect());
        result["labels"] = Value::Array(overview.bundles.iter().map(|b| json!(b.label)).collect());
        result["bundles"] = Value::Array(overview.bundles.iter().map(|b| json!(b.edges)).collect());
        if let Some(map) = view.call_map() {
            let totals = map
                .endpoints
                .iter()
                .map(|area| {
                    let mut counts = [0usize; 2];
                    for route in &map.routes {
                        if route.endpoints[0] == *area {
                            counts[1] += route.class_pairs.len();
                        }
                        if route.endpoints[1] == *area {
                            counts[0] += route.class_pairs.len();
                        }
                    }
                    counts
                })
                .collect::<Vec<_>>();
            result["totals"] = json!(totals);
            result["endpoints"] = Value::Array(
                map.endpoints
                    .iter()
                    .map(|endpoint| {
                        let (pos, size) = endpoint.rect(&view);
                        json!([endpoint.name(&view), pos, size])
                    })
                    .collect(),
            );
            result["routes"] = Value::Array(
                map.routes
                    .iter()
                    .map(|r| {
                        let pairs: Vec<_> = r
                            .class_pairs
                            .iter()
                            .map(|p| (p.classes, p.snapshot_edge))
                            .collect();
                        json!(pairs)
                    })
                    .collect(),
            );
        }
        result["projection"] = facts(view);
    } else {
        result["projection"] = facts(view);
    }
    Ok(result)
}

fn main() -> Result<()> {
    let mut input = io::stdin().lock().lines();
    let snapshot: GraphData = serde_json::from_str(&input.next().context("missing snapshot")??)?;
    let graph = GraphIndex::new(Arc::new(snapshot))?;
    for line in input {
        let row: Value = serde_json::from_str(&line?)?;
        if row.get("entries").is_some() || row.get("invocation").is_some() {
            println!("{}", connection_facts(&graph, &row)?);
            continue;
        }
        let geometry = row.get("geometry").is_some();
        let navigation: Navigation = serde_json::from_value(row)?;
        let request = navigation.request(&graph)?;
        let selection = projection::fixture_selection(&graph, &request);
        let view = projection::project_prepared(&graph, &request, selection);
        if geometry {
            let layout = projection::layout(view, std::path::Path::new("dot"))?;
            let cards: Vec<_> = layout
                .nodes
                .iter()
                .map(|n| [n.position[0], n.position[1], n.size[0], n.size[1]])
                .collect();
            let routes: Vec<_> = layout.edges.iter().map(|e| &e.points).collect();
            println!("{}", json!([layout.size, cards, routes]));
        } else {
            println!("{}", facts(view));
        }
    }
    Ok(())
}
