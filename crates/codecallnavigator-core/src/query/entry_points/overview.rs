//! Complete reachability through selected relationships from recognized entry methods.
use super::{EntryPointOverview, catalog::Catalog};
use crate::graph::{Direction, Filter, GraphIndex};
use std::collections::VecDeque;

pub(super) fn select(
    graph: &GraphIndex,
    catalog: &Catalog<'_>,
    filter: &Filter,
    depth: Option<u32>,
) -> EntryPointOverview {
    let entries = catalog.entries(filter);
    let roots = entries
        .iter()
        .filter_map(|entry| graph.node_index(&entry.symbol).map(|root| (root, 0)))
        .collect();
    let (snapshot_nodes, snapshot_edges) = outgoing_subgraph(graph, roots, filter, depth);
    EntryPointOverview {
        metadata_available: catalog.metadata_available(),
        entries,
        snapshot_nodes,
        snapshot_edges,
    }
}

fn outgoing_subgraph(
    graph: &GraphIndex,
    mut pending: VecDeque<(u32, u32)>,
    filter: &Filter,
    depth: Option<u32>,
) -> (Vec<u32>, Vec<u32>) {
    if pending.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut visited = vec![false; graph.data.nodes.len()];
    for &(root, _) in &pending {
        visited[root as usize] = true;
    }
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    while let Some((source, hops)) = pending.pop_front() {
        nodes.push(source);
        let outgoing = graph.incident_edges(source, Direction::Outgoing, filter);
        if depth.is_none_or(|maximum| hops < maximum) {
            pending.extend(outgoing.iter().filter_map(|&edge| {
                let target = graph.data.edges[edge as usize].to;
                (!std::mem::replace(&mut visited[target as usize], true))
                    .then_some((target, hops + 1))
            }));
        }
        edges.extend(outgoing);
    }
    edges.retain(|&edge| visited[graph.data.edges[edge as usize].to as usize]);
    nodes.sort_unstable();
    edges.sort_unstable();
    (nodes, edges)
}
