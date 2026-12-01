//! Map method relationships to qualified classes for discovery and display.
use crate::{
    graph::{Filter, GraphIndex},
    model::RelationshipKind,
    search::ClassIdentity,
};
use std::collections::BTreeMap;

pub(super) struct ClassIndex {
    pub identities: Vec<ClassIdentity>,
    pub production_count: usize,
    pub method_classes: Vec<usize>,
}

impl ClassIndex {
    pub fn new(graph: &GraphIndex) -> Self {
        let mut classes = BTreeMap::<_, (bool, Vec<usize>)>::new();
        for (index, node) in graph.data.nodes.iter().enumerate() {
            let (production, methods) = classes.entry(ClassIdentity::from_node(node)).or_default();
            *production |= !node.is_test;
            methods.push(index);
        }

        let (production, test_only): (Vec<_>, Vec<_>) = classes
            .into_iter()
            .partition(|(_, (production, _))| *production);
        let production_count = production.len();
        let mut identities = Vec::with_capacity(production_count + test_only.len());
        let mut method_classes = vec![0; graph.data.nodes.len()];
        // Keep the production vertices contiguous and in their previous order.
        for (identity, (_, methods)) in production.into_iter().chain(test_only) {
            for method in methods {
                method_classes[method] = identities.len();
            }
            identities.push(identity);
        }
        Self {
            identities,
            production_count,
            method_classes,
        }
    }

    pub fn relationships<'a>(
        &'a self,
        graph: &'a GraphIndex,
        filter: &'a Filter,
    ) -> impl Iterator<Item = ClassRelationship> + 'a {
        (0..graph.data.edges.len() as u32)
            .filter(|&index| graph.accepts_edge(index, filter))
            .map(|relationship| {
                let edge = &graph.data.edges[relationship as usize];
                ClassRelationship {
                    source: self.method_classes[edge.from as usize],
                    target: self.method_classes[edge.to as usize],
                    relationship,
                }
            })
    }
}

#[derive(Clone, Copy)]
pub(super) struct ClassRelationship {
    pub source: usize,
    pub target: usize,
    pub relationship: u32,
}

pub(super) fn production_filter() -> Filter {
    Filter {
        include_generated: true,
        include_unavailable: true,
        relationship_kinds: [RelationshipKind::Call].into(),
        ..Filter::default()
    }
}
