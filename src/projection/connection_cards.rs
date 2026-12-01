//! Shared connection-view cards and directed connectors.
use super::{GraphView, GroupKind, ViewEdge, ViewNode, card_metrics};
use codecallnavigator::{
    graph::GraphIndex, model::RelationshipClassification, query::EntryPointEdge,
    search::ClassIdentity,
};
use std::collections::{BTreeMap, HashMap};

pub(super) fn class_label<'a>(graph: &'a GraphIndex, symbol: &str) -> Option<&'a str> {
    let index = graph.node_index(symbol)?;
    Some(codecallnavigator::search::class_name(
        &graph.data.nodes[index as usize],
    ))
}

pub(super) fn class_card(identity: &ClassIdentity, row: &str, label: Option<&str>) -> ViewNode {
    let class_key = super::class_key(identity);
    let key = if row.is_empty() {
        class_key
    } else {
        serde_json::to_string(&[row, &class_key]).expect("string arrays serialize")
    };
    ViewNode {
        key,
        label: label.unwrap_or(&identity.container).to_owned(),
        description: identity.container.clone(),
        detail: identity.project.clone(),
        group_kind: Some(GroupKind::Class),
        size: card_metrics::size(0),
        ..Default::default()
    }
}

#[derive(Default)]
pub(super) struct Connectors(BTreeMap<(usize, usize, RelationshipClassification), ViewEdge>);

impl Connectors {
    pub(super) fn add(
        &mut self,
        endpoints: (usize, usize),
        classification: RelationshipClassification,
        count: u32,
    ) -> &mut ViewEdge {
        let (from, to) = endpoints;
        let display = self
            .0
            .entry((from, to, classification))
            .or_insert_with(|| ViewEdge {
                from,
                to,
                classification,
                ..Default::default()
            });
        display.count += u64::from(count);
        display
    }

    pub(super) fn add_snapshot(
        &mut self,
        graph: &GraphIndex,
        index: u32,
        endpoints: (usize, usize),
    ) {
        let count = graph.data.edges[index as usize].count;
        self.add(endpoints, graph.classification(index), count)
            .snapshot_edges
            .push(index);
    }

    pub(super) fn finish(self) -> Vec<ViewEdge> {
        self.0.into_values().collect()
    }
}

pub(super) fn display_edges(
    links: impl IntoIterator<Item = (usize, usize, EntryPointEdge)>,
) -> Vec<ViewEdge> {
    let mut connectors = Connectors::default();
    for (from, to, edge) in links {
        connectors.add((from, to), edge.classification, edge.count);
    }
    connectors.finish()
}

#[derive(Default)]
pub(super) struct ClassCards(HashMap<ClassIdentity, usize>);

impl ClassCards {
    pub(super) fn get(&self, identity: &ClassIdentity) -> Option<usize> {
        self.0.get(identity).copied()
    }

    pub(super) fn insert(
        &mut self,
        view: &mut GraphView,
        identity: &ClassIdentity,
        label: Option<&str>,
    ) -> usize {
        *self.0.entry(identity.clone()).or_insert_with(|| {
            let index = view.nodes.len();
            view.nodes.push(class_card(identity, "", label));
            index
        })
    }
}
