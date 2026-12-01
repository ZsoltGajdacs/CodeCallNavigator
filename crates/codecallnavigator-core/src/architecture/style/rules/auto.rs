use super::super::{
    AutoAssessment, ConnectionKind,
    evidence::Evidence,
    groups::{Placement, Placements},
    operations::{Operation, Operations},
};
use crate::search::ClassIdentity;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct AutoInput<'a> {
    pub facts: &'a Evidence,
    pub operations: &'a Operations,
    pub placements: &'a Placements,
}

#[derive(Default)]
pub(super) struct Shape {
    starts: BTreeSet<u32>,
    observations: Vec<String>,
    missing: Vec<String>,
}

impl Shape {
    pub fn observe(&mut self, start: u32, observation: String) {
        if self.starts.insert(start) && self.observations.len() < 12 {
            self.observations.push(observation);
        }
    }

    pub fn require(&mut self, sufficient: bool, reason: &str) {
        if !sufficient {
            self.missing.push(reason.into());
        }
    }

    pub fn starts(&self) -> usize {
        self.starts.len()
    }

    pub fn assess(self, operations: &Operations, qualification: Option<&str>) -> AutoAssessment {
        let total_entries: BTreeSet<_> = operations
            .entries
            .iter()
            .map(|entry| &operations.operations[entry].owner)
            .collect();
        let covered_entries = covered_entries(operations, self.starts);
        let signature_complete = self.missing.is_empty();
        let mut missing = self.missing;
        if covered_entries < total_entries.len().div_ceil(2) {
            missing.push(
                "Fewer than half of the recognized entry classes reach the qualifying pattern."
                    .into(),
            );
        }
        AutoAssessment {
            signature_complete,
            covered_entries,
            total_entries: total_entries.len(),
            missing,
            observations: self.observations,
            qualification: qualification.map(str::to_owned),
            ..AutoAssessment::default()
        }
    }
}

fn covered_entries(operations: &Operations, starts: BTreeSet<u32>) -> usize {
    let incoming = incoming_calls(&operations.calls);
    let mut visited = starts;
    let mut pending: Vec<_> = visited.iter().copied().collect();
    while let Some(operation) = pending.pop() {
        for &caller in incoming.get(&operation).into_iter().flatten() {
            if visited.insert(caller) {
                pending.push(caller);
            }
        }
    }
    operations
        .entries
        .intersection(&visited)
        .map(|entry| &operations.operations[entry].owner)
        .collect::<BTreeSet<_>>()
        .len()
}

fn incoming_calls(calls: &BTreeMap<u32, Vec<u32>>) -> BTreeMap<u32, BTreeSet<u32>> {
    let mut incoming = BTreeMap::<_, BTreeSet<_>>::new();
    for (&from, targets) in calls {
        for &to in targets {
            incoming.entry(to).or_default().insert(from);
        }
    }
    incoming
}

impl AutoInput<'_> {
    pub fn start(&self, operation: &Operation) -> bool {
        !self.operations.entries.is_empty() || operation.public
    }

    pub fn starts_at_entry(&self, operation: u32, method: &Operation) -> bool {
        if self.operations.entries.is_empty() {
            method.public
        } else {
            self.operations.entries.contains(&operation)
        }
    }

    pub fn placement(&self, operation: u32) -> Option<&Placement> {
        self.placements
            .get(&self.operations.operations.get(&operation)?.owner)
    }

    pub fn role(&self, operation: u32) -> Option<&'static str> {
        self.placement(operation)?.role
    }

    pub fn outgoing(&self, operation: u32) -> impl Iterator<Item = u32> + '_ {
        self.operations
            .calls
            .get(&operation)
            .into_iter()
            .flatten()
            .copied()
    }

    pub fn dependencies(&self, operation: u32) -> BTreeSet<&ClassIdentity> {
        let source = &self.operations.operations[&operation];
        source
            .called_types
            .iter()
            .chain(&source.referenced_types)
            .chain(&source.parameter_types)
            .chain(source.return_type.iter())
            .chain(
                self.outgoing(operation)
                    .map(|target| &self.operations.operations[&target].owner),
            )
            .collect()
    }

    pub fn implementations<'a>(
        &'a self,
        contract: &'a ClassIdentity,
    ) -> impl Iterator<Item = &'a ClassIdentity> {
        self.facts
            .connections
            .iter()
            .filter_map(move |(link, evidence)| {
                (link.kind == ConnectionKind::Implementation
                    && link.to == *contract
                    && evidence
                        .provenance
                        .iter()
                        .any(|source| source.ends_with(" compiler declaration")))
                .then_some(&link.from)
            })
    }

    pub fn reachable(
        &self,
        start: u32,
        continue_through: impl Fn(u32) -> bool,
        target: impl Fn(u32) -> bool,
    ) -> Option<u32> {
        let mut visited = BTreeSet::from([start]);
        let mut pending = vec![start];
        while let Some(operation) = pending.pop() {
            for next in self.outgoing(operation) {
                if target(next) {
                    return Some(next);
                }
                if continue_through(next) && visited.insert(next) {
                    pending.push(next);
                }
            }
        }
        None
    }

    pub fn operation_label(&self, operation: u32) -> String {
        let method = &self.operations.operations[&operation];
        format!("{}.{}", method.owner.container, method.name)
    }
}
