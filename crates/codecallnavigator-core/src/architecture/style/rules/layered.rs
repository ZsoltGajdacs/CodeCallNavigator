use super::{AutoInput, Rules, Shape, rings::*};

pub(super) fn place_layered(facts: &Evidence) -> Placements {
    place(facts, layered_role)
}

pub(super) fn layered_signature(facts: &Evidence, placements: &Placements) -> bool {
    let mut reached_business = BTreeSet::new();
    let mut business_to_storage = BTreeSet::new();
    for link in facts.connections.keys() {
        match roles(placements, &link.from, &link.to) {
            Some((PRESENTATION, BUSINESS)) => {
                reached_business.insert(&link.to);
            }
            Some((BUSINESS, PERSISTENCE)) => {
                business_to_storage.insert(&link.from);
            }
            _ => {}
        }
    }
    reached_business.intersection(&business_to_storage).count() >= 2
}

pub(super) fn assess_layered(
    from: &Placement,
    to: &Placement,
    _: ConnectionKind,
) -> super::Verdict {
    use Assessment::*;
    match (from.role.unwrap_or_default(), to.role.unwrap_or_default()) {
        (PRESENTATION, BUSINESS) | (BUSINESS, PERSISTENCE) => (
            Supporting,
            "Dependency proceeds to the next technical layer.",
        ),
        (PRESENTATION, PERSISTENCE) => (
            Conflicting,
            "Presentation accesses persistence across the business layer.",
        ),
        (BUSINESS | PERSISTENCE, PRESENTATION) | (PERSISTENCE, BUSINESS) => (
            Conflicting,
            "Dependency points back toward an outer technical layer.",
        ),
        _ => UNCLASSIFIED,
    }
}

use super::{Assessment, ConnectionKind, Evidence, Placement, Placements};
use std::collections::BTreeSet;

pub(super) fn rules() -> Rules {
    Rules::new(
        place_layered,
        layered_signature,
        assess_layered,
        auto_signature,
    )
    .with_auto_conflict(upward_dependency)
}

fn auto_signature(input: &AutoInput<'_>) -> Shape {
    let mut shape = Shape::default();
    for &entry in &input.operations.order {
        let operation = &input.operations.operations[&entry];
        if input.role(entry) != Some(PRESENTATION) || !input.starts_at_entry(entry, operation) {
            continue;
        }
        let business = |id| input.role(id) == Some(BUSINESS);
        let persistence = |id| input.role(id) == Some(PERSISTENCE);
        let path = input
            .outgoing(entry)
            .filter(|&id| business(id))
            .find_map(|service| {
                input
                    .reachable(service, business, persistence)
                    .map(|target| (service, target))
            });
        if let Some((service, target)) = path {
            shape.observe(
                entry,
                format!(
                    "{} → {} → {}",
                    input.operation_label(entry),
                    input.operation_label(service),
                    input.operation_label(target)
                ),
            );
        }
    }
    shape.require(
        shape.starts() >= 2,
        "Requires two distinct entry operations reaching business code and then persistence.",
    );
    shape
}

fn upward_dependency(input: &AutoInput<'_>, link: &super::Link, _: super::Verdict) -> bool {
    matches!(
        roles(input.placements, &link.from, &link.to),
        Some((BUSINESS | PERSISTENCE, PRESENTATION) | (PERSISTENCE, BUSINESS))
    )
}
