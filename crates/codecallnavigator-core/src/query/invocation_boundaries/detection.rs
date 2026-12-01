//! Discover maximal single-gateway regions in the class invocation graph.
use super::relationships::{ClassIndex, ClassRelationship, production_filter};
use crate::{
    entry_points::{http_route_names, recognized_symbols},
    graph::GraphIndex,
};
use petgraph::{
    algo::{dominators::simple_fast, kosaraju_scc},
    graph::{DiGraph, NodeIndex},
    visit::EdgeRef,
};
use std::collections::BTreeSet;

const MIN_REGION_CLASSES: usize = 3;

pub(super) struct Region {
    pub gateway: usize,
    pub members: Vec<usize>,
}

impl Region {
    pub(super) fn contains(&self, class: usize) -> bool {
        self.members.binary_search(&class).is_ok()
    }
}

pub(super) struct ClassCalls {
    pub classes: ClassIndex,
    pub calls: Vec<ClassRelationship>,
    pub incident: Vec<Vec<usize>>,
    roots: BTreeSet<usize>,
}

impl ClassCalls {
    fn new(graph: &GraphIndex) -> Self {
        let classes = ClassIndex::new(graph);
        let mut calls = Vec::new();
        let mut incident = vec![Vec::new(); classes.production_count];
        for call in classes
            .relationships(graph, &production_filter())
            .filter(|call| call.source != call.target)
        {
            incident[call.source].push(calls.len());
            incident[call.target].push(calls.len());
            calls.push(call);
        }
        let roots = external_roots(graph, &classes);
        Self {
            classes,
            calls,
            incident,
            roots,
        }
    }

    fn graph(&self) -> DiGraph<(), ()> {
        let mut graph = DiGraph::with_capacity(self.classes.production_count + 1, self.calls.len());
        for _ in 0..self.classes.production_count {
            graph.add_node(());
        }
        let mut links = BTreeSet::new();
        for call in &self.calls {
            if links.insert((call.source, call.target)) {
                graph.add_edge(NodeIndex::new(call.source), NodeIndex::new(call.target), ());
            }
        }
        graph
    }
}

fn external_roots(graph: &GraphIndex, classes: &ClassIndex) -> BTreeSet<usize> {
    let mut roots = BTreeSet::new();
    let entries = recognized_symbols(&graph.data).chain(http_route_names(&graph.data).into_keys());
    roots.extend(
        entries
            .into_iter()
            .filter_map(|symbol| graph.node_index(symbol))
            .filter(|&index| !graph.data.nodes[index as usize].is_test)
            .map(|index| classes.method_classes[index as usize]),
    );
    // Methods with no identified container still supply ingress facts, but an
    // unnamed class bucket cannot be a member or gateway of a named boundary.
    roots.extend(
        classes.identities[..classes.production_count]
            .iter()
            .enumerate()
            .filter(|(_, class)| class.container.is_empty())
            .map(|(index, _)| index),
    );
    roots
}

pub(super) fn discover(graph: &GraphIndex) -> (ClassCalls, Vec<Region>) {
    let calls = ClassCalls::new(graph);
    let mut class_graph = calls.graph();
    let roots = source_components(&class_graph).chain(calls.roots.iter().copied());
    let root_targets: BTreeSet<_> = roots.collect();
    let root = class_graph.add_node(());
    for target in root_targets {
        class_graph.add_edge(root, NodeIndex::new(target), ());
    }
    let tree = DominatorTree::new(&class_graph, root);
    let mut regions = maximal_regions(&calls, &tree, root.index());
    regions
        .sort_unstable_by_key(|region| (std::cmp::Reverse(region.members.len()), region.gateway));
    (calls, regions)
}

fn source_components(graph: &DiGraph<(), ()>) -> impl Iterator<Item = usize> {
    let components = kosaraju_scc(graph);
    let mut component_of = vec![0; graph.node_count()];
    for (index, component) in components.iter().enumerate() {
        for node in component {
            component_of[node.index()] = index;
        }
    }
    let mut has_external_caller = vec![false; components.len()];
    for edge in graph.edge_references() {
        let source = component_of[edge.source().index()];
        let target = component_of[edge.target().index()];
        has_external_caller[target] |= source != target;
    }
    components
        .into_iter()
        .zip(has_external_caller)
        .filter(|(_, has_caller)| !has_caller)
        .flat_map(|(component, _)| component.into_iter().map(NodeIndex::index))
}

struct DominatorTree {
    children: Vec<Vec<usize>>,
    preorder: Vec<usize>,
    ranges: Vec<std::ops::Range<usize>>,
}

impl DominatorTree {
    fn new(graph: &DiGraph<(), ()>, root: NodeIndex) -> Self {
        let dominators = simple_fast(graph, root);
        let mut children = vec![Vec::new(); graph.node_count()];
        for node in graph.node_indices() {
            if let Some(parent) = dominators.immediate_dominator(node) {
                children[parent.index()].push(node.index());
            }
        }
        let (preorder, ranges) = subtree_ranges(&children, root.index());
        Self {
            children,
            preorder,
            ranges,
        }
    }

    fn region(&self, calls: &ClassCalls, gateway: usize) -> Option<Region> {
        let range = &self.ranges[gateway];
        if range.len() < MIN_REGION_CLASSES
            || calls.classes.identities[gateway].container.is_empty()
        {
            return None;
        }
        let members = &self.preorder[range.clone()];
        let inside = |class: usize| range.contains(&self.ranges[class].start);
        let inbound = |call: ClassRelationship| inside(call.target) && !inside(call.source);
        let gateway_called = calls.incident[gateway]
            .iter()
            .any(|&index| inbound(calls.calls[index]));
        if !gateway_called || !Self::all_incoming_at_gateway(calls, gateway, members, &inbound) {
            return None;
        }
        let mut members = members.to_vec();
        members.sort_unstable();
        Some(Region { gateway, members })
    }

    fn all_incoming_at_gateway(
        calls: &ClassCalls,
        gateway: usize,
        members: &[usize],
        inbound: &impl Fn(ClassRelationship) -> bool,
    ) -> bool {
        members.iter().all(|&member| {
            member == gateway
                || !calls.incident[member].iter().any(|&index| {
                    let call = calls.calls[index];
                    call.target == member && inbound(call)
                })
        })
    }
}

fn subtree_ranges(
    children: &[Vec<usize>],
    root: usize,
) -> (Vec<usize>, Vec<std::ops::Range<usize>>) {
    let mut preorder = Vec::with_capacity(children.len());
    let mut ranges = vec![0..0; children.len()];
    let mut stack = vec![(root, false)];
    while let Some((node, closing)) = stack.pop() {
        if closing {
            ranges[node].end = preorder.len();
        } else {
            ranges[node].start = preorder.len();
            preorder.push(node);
            stack.push((node, true));
            stack.extend(children[node].iter().rev().map(|&child| (child, false)));
        }
    }
    (preorder, ranges)
}

fn maximal_regions(calls: &ClassCalls, tree: &DominatorTree, root: usize) -> Vec<Region> {
    let mut result = Vec::new();
    let mut pending = tree.children[root].clone();
    while let Some(gateway) = pending.pop() {
        if let Some(region) = tree.region(calls, gateway) {
            result.push(region);
        } else {
            pending.extend_from_slice(&tree.children[gateway]);
        }
    }
    result
}
