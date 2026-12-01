//! Preserve bundle slots and route traced links around placed class cards.
use super::super::routing::{Port, Side};
use super::{BundleGeometry, Input, Rect, Router, Selection, check_cancel};
use anyhow::{Context, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};

pub(super) struct EdgeGeometry<'a> {
    pub(super) cards: &'a [Rect],
    pub(super) moved: &'a BTreeMap<usize, [f32; 2]>,
    pub(super) bundles: &'a BTreeMap<usize, BundleGeometry>,
    pub(super) selected: Selection,
    pub(super) router: &'a Router<'a>,
}

impl EdgeGeometry<'_> {
    pub(super) fn updates(
        &self,
        input: &Input,
        cancel: &AtomicBool,
    ) -> Result<BTreeMap<usize, Vec<[f32; 2]>>> {
        let mut updates = self.selected_routes(input, cancel)?;
        let owners = &input.topology.owners;
        let affected_owners: BTreeSet<_> =
            self.moved.keys().map(|&member| owners[member]).collect();
        for (index, &endpoints) in input.relationships.endpoints().iter().enumerate() {
            check_cancel(cancel)?;
            if updates.contains_key(&index) {
                continue;
            }
            // A crossing lead can intersect a newly moved card anywhere in
            // its boundary, even if the crossing endpoints did not move.
            let changed_crossing = input.topology.edge_crossings[index].is_some_and(|bundle| {
                self.bundles.contains_key(&bundle)
                    || endpoints
                        .iter()
                        .any(|&endpoint| affected_owners.contains(&owners[endpoint]))
            });
            let moved_endpoints = endpoints
                .iter()
                .any(|endpoint| self.moved.contains_key(endpoint));
            if changed_crossing || moved_endpoints {
                updates.insert(index, self.router.edge(index, endpoints, cancel)?);
            }
        }
        Ok(updates)
    }

    fn selected_routes(
        &self,
        input: &Input,
        cancel: &AtomicBool,
    ) -> Result<BTreeMap<usize, Vec<[f32; 2]>>> {
        let router = self
            .router
            .local(self.selected.owner)
            .context("Selected trace has no boundary geometry")?;
        ordered_ports(input, self.selected.index, self.cards)
            .into_iter()
            .map(|(index, fraction)| {
                check_cancel(cancel)?;
                let [from, to] = input.relationships.endpoints()[index];
                let cards = [self.cards[from], self.cards[to]];
                let [start, end] = trace_ports(cards, from == self.selected.index, fraction);
                Ok((index, router.with_ports(start, end, cancel)?))
            })
            .collect()
    }
}

fn ordered_ports(input: &Input, selected: usize, cards: &[Rect]) -> BTreeMap<usize, f32> {
    let mut groups = [Vec::new(), Vec::new()];
    for &edge in input.relationships.incident(selected) {
        let [from, to] = input.relationships.endpoints()[edge];
        if from == to || input.topology.edge_crossings[edge].is_some() {
            continue;
        }
        let outgoing = from == selected;
        let neighbor = if outgoing { to } else { from };
        groups[usize::from(outgoing)].push((edge, cards[neighbor]));
    }
    groups.into_iter().flat_map(port_group).collect()
}

fn port_group(mut edges: Vec<(usize, Rect)>) -> impl Iterator<Item = (usize, f32)> {
    edges.sort_by(|(left_index, left), (right_index, right)| {
        left.middle(1)
            .total_cmp(&right.middle(1))
            .then(left.origin[0].total_cmp(&right.origin[0]))
            .then(left_index.cmp(right_index))
    });
    let denominator = (edges.len() + 1) as f32;
    edges
        .into_iter()
        .enumerate()
        .map(move |(order, (edge, _))| (edge, (order + 1) as f32 / denominator))
}

fn trace_ports([from, to]: [Rect; 2], outgoing: bool, slot: f32) -> [Port; 2] {
    let forward = from.origin[0] < to.origin[0];
    let first = if outgoing || forward {
        Side::Right
    } else {
        Side::Left
    };
    let second = if !outgoing || forward {
        Side::Left
    } else {
        Side::Right
    };
    let anchor = 0.18 + 0.64 * slot;
    let [source, target] = if outgoing {
        [anchor, 0.40]
    } else {
        [0.60, anchor]
    };
    [
        Port::new(first, from, source),
        Port::new(second, to, target),
    ]
}
