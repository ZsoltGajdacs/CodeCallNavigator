//! Relationships represented by an owning class card rather than a canvas route.
use super::{GraphView, GroupKind, ViewNode, card_metrics};
use codecallnavigator::model::RelationshipClassification;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug, Default)]
pub(crate) struct Summary {
    pub(crate) counts: BTreeMap<RelationshipClassification, u64>,
    snapshot_edges: Arc<Vec<u32>>,
}

impl ViewNode {
    pub(super) fn record_within_class(
        &mut self,
        classification: RelationshipClassification,
        count: u64,
        evidence: impl IntoIterator<Item = u32>,
    ) {
        if self.group_kind != Some(GroupKind::Class) || count == 0 {
            return;
        }
        if self.within_class.counts.is_empty() {
            self.size[1] += card_metrics::WITHIN_CLASS_HEIGHT + card_metrics::ROW_GAP;
        }
        *self.within_class.counts.entry(classification).or_default() += count;
        Arc::make_mut(&mut self.within_class.snapshot_edges).extend(evidence);
    }
}

pub(super) fn collect(view: &mut GraphView) {
    let edges = std::mem::take(&mut view.edges);
    view.edges = edges
        .into_iter()
        .filter_map(|edge| {
            if edge.from != edge.to || view.nodes[edge.from].group_kind != Some(GroupKind::Class) {
                return Some(edge);
            }
            view.nodes[edge.from].record_within_class(
                edge.classification,
                edge.count,
                edge.snapshot_edges,
            );
            None
        })
        .collect();
}
