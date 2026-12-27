//! Stable ownership, member order and directed crossing groups.
use crate::projection::{GraphView, ViewEdge};
use codecallnavigator::model::{RelationshipKind, TargetResolution};
use petgraph::{Direction, algo::toposort, graph::DiGraph};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Area {
    Boundary(usize),
    Class(usize),
}

#[derive(Clone, Debug)]
pub(super) struct Crossing {
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) edges: Vec<usize>,
    pub(super) direct: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Topology {
    pub(super) areas: Vec<Area>,
    pub(super) owners: Vec<usize>,
    pub(super) crossings: Vec<Crossing>,
    pub(super) edge_crossings: Vec<Option<usize>>,
    pub(super) ranks: Vec<Option<usize>>,
    pub(super) members: Vec<Vec<usize>>,
}

impl Topology {
    pub(super) fn new(view: &GraphView) -> Self {
        let (areas, owners) = ownership(view);
        let mut links = BTreeMap::<_, Vec<_>>::new();
        let mut neighbors = vec![Vec::new(); view.nodes.len()];
        for (index, edge) in view.edges.iter().enumerate() {
            let (from, to) = (owners[edge.from], owners[edge.to]);
            if from != to {
                links.entry((from, to)).or_default().push(index);
            } else if direct_call(edge) {
                neighbors[edge.from].push(edge.to);
            }
        }
        for children in &mut neighbors {
            children.sort_unstable_by_key(|&child| &view.nodes[child].key);
            children.dedup();
        }
        let crossings: Vec<_> = links
            .into_iter()
            .map(|((from, to), edges)| Crossing {
                from,
                to,
                direct: edges.iter().any(|&index| direct_call(&view.edges[index])),
                edges,
            })
            .collect();
        let ranks = area_ranks(
            areas.len(),
            crossings
                .iter()
                .filter(|crossing| crossing.direct)
                .map(|crossing| (crossing.from, crossing.to)),
        );
        let edge_crossings = edge_crossings(&crossings, view.edges.len());
        let members = order_members(view, &areas, &neighbors);
        Self {
            areas,
            owners,
            crossings,
            edge_crossings,
            ranks,
            members,
        }
    }
}

fn edge_crossings(crossings: &[Crossing], edge_count: usize) -> Vec<Option<usize>> {
    let mut result = vec![None; edge_count];
    for (id, crossing) in crossings.iter().enumerate() {
        for &edge in &crossing.edges {
            result[edge] = Some(id);
        }
    }
    result
}

pub(super) fn direct_call(edge: &ViewEdge) -> bool {
    edge.classification.kind == RelationshipKind::Call
        && edge.classification.resolution == TargetResolution::Direct
}

fn ownership(view: &GraphView) -> (Vec<Area>, Vec<usize>) {
    let mut assigned = vec![false; view.nodes.len()];
    for &member in view.boundary_boxes.iter().flat_map(|group| &group.members) {
        assigned[member] = true;
    }
    let groups = view
        .boundary_boxes
        .iter()
        .enumerate()
        .map(|(index, group)| (group.key.as_str(), Area::Boundary(index)));
    let outside = view
        .nodes
        .iter()
        .enumerate()
        .filter(|(index, _)| !assigned[*index])
        .map(|(index, node)| (node.key.as_str(), Area::Class(index)));
    let mut areas: Vec<_> = groups.chain(outside).collect();
    areas.sort_by_key(|(key, _)| *key);
    let areas: Vec<_> = areas.into_iter().map(|(_, area)| area).collect();
    let mut owners = vec![0; view.nodes.len()];
    for (owner, area) in areas.iter().enumerate() {
        for &node in area_members(area, view) {
            owners[node] = owner;
        }
    }
    (areas, owners)
}

fn area_members<'a>(area: &'a Area, view: &'a GraphView) -> &'a [usize] {
    match area {
        Area::Boundary(group) => &view.boundary_boxes[*group].members,
        Area::Class(node) => std::slice::from_ref(node),
    }
}

fn area_ranks(count: usize, links: impl Iterator<Item = (usize, usize)>) -> Vec<Option<usize>> {
    let mut graph = DiGraph::new();
    let nodes: Vec<_> = (0..count).map(|area| graph.add_node(area)).collect();
    let mut connected = vec![false; count];
    for (from, to) in links {
        connected[from] = true;
        connected[to] = true;
        graph.add_edge(nodes[from], nodes[to], ());
    }
    let dag = petgraph::algo::condensation(graph, true);
    let mut ranks = vec![None; count];
    let mut levels = vec![0; dag.node_count()];
    for node in toposort(&dag, None).expect("condensation is acyclic") {
        let level = dag
            .neighbors_directed(node, Direction::Incoming)
            .map(|parent| levels[parent.index()] + 1)
            .max()
            .unwrap_or(0);
        levels[node.index()] = level;
        for &area in &dag[node] {
            ranks[area] = connected[area].then_some(level);
        }
    }
    ranks
}

fn order_members(view: &GraphView, areas: &[Area], neighbors: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut visited = vec![false; view.nodes.len()];
    areas
        .iter()
        .map(|&area| {
            let mut order = Vec::new();
            let mut roots = area_members(&area, view).to_vec();
            roots.sort_unstable_by_key(|&i| {
                let node = &view.nodes[i];
                (
                    !(node.architecture_entry || node.boundary_gateway.is_some()),
                    &node.key,
                )
            });
            let mut queue = VecDeque::new();
            for root in roots {
                queue.push_back(root);
                while let Some(node) = queue.pop_front() {
                    if !std::mem::replace(&mut visited[node], true) {
                        order.push(node);
                        queue.extend(
                            neighbors[node]
                                .iter()
                                .copied()
                                .filter(|&child| !visited[child]),
                        );
                    }
                }
            }
            order
        })
        .collect()
}
