use super::{EntryPointEdge, EntryPointFocus, EntryPointMember, catalog::Catalog};
use crate::{
    graph::{Direction, Filter, GraphIndex, Neighborhood, NeighborhoodWitness, RankedSlice},
    model::TargetResolution,
};
use std::collections::HashSet;

pub(super) struct Request<'a> {
    pub symbol: &'a str,
    pub depth: u32,
    pub witness: &'a [String],
    pub filter: &'a Filter,
}

pub(super) fn neighborhood(
    graph: &GraphIndex,
    catalog: &Catalog<'_>,
    request: Request<'_>,
) -> Option<EntryPointFocus> {
    let Request {
        symbol,
        depth,
        witness,
        filter,
    } = request;
    let entry = catalog.descriptor(symbol)?;
    let node = graph.node_index(symbol)?;
    if !filter.accepts_node(&graph.data.nodes[node as usize]) {
        return None;
    }
    let witness = Witness::validated(graph, node, witness, filter).unwrap_or_default();
    let depth = depth.max(witness.edges.len() as u32);
    let RankedSlice { slice, depths } = graph.neighborhood_with_witness(
        &Neighborhood {
            node,
            direction: Direction::Outgoing,
            depth,
            filter,
        },
        NeighborhoodWitness {
            nodes: &witness.nodes,
            edges: &witness.edges,
        },
    );
    Some(EntryPointFocus {
        entry,
        members: slice
            .nodes
            .into_iter()
            .zip(depths)
            .map(|(id, depth)| EntryPointMember {
                symbol: graph.data.nodes[id as usize].id.clone(),
                depth,
            })
            .collect(),
        edges: slice
            .edges
            .into_iter()
            .map(|id| EntryPointEdge::from_graph(graph, id))
            .collect(),
        omitted_nodes: slice.omitted_nodes,
        omitted_edges: slice.omitted_edges,
    })
}

#[derive(Default)]
struct Witness {
    nodes: Vec<u32>,
    edges: Vec<u32>,
}

impl Witness {
    fn validated(
        graph: &GraphIndex,
        root: u32,
        symbols: &[String],
        filter: &Filter,
    ) -> Option<Self> {
        let nodes = symbols
            .iter()
            .map(|symbol| graph.node_index(symbol))
            .collect::<Option<Vec<_>>>()?;
        if nodes.first() != Some(&root) || nodes.iter().collect::<HashSet<_>>().len() != nodes.len()
        {
            return None;
        }
        let edges = nodes
            .windows(2)
            .map(|pair| best_edge(graph, pair[0], pair[1], filter))
            .collect::<Option<Vec<_>>>()?;
        Some(Self { nodes, edges })
    }
}

fn best_edge(graph: &GraphIndex, from: u32, to: u32, filter: &Filter) -> Option<u32> {
    graph
        .incident_edges(from, Direction::Outgoing, filter)
        .into_iter()
        .filter(|&id| graph.data.edges[id as usize].to == to)
        .min_by_key(|&id| graph.classification(id).resolution != TargetResolution::Direct)
}
