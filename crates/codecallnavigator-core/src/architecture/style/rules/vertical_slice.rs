use super::{AutoInput, Rules, Shape, ownership::*};

pub(super) fn place_slice(facts: &Evidence) -> Placements {
    place(facts, &["features", "slices"], feature_role, false)
}

pub(super) fn slice_signature(facts: &Evidence, placements: &Placements) -> bool {
    let mut entered = BTreeSet::new();
    let mut implemented = BTreeSet::new();
    for link in facts
        .connections
        .keys()
        .filter(|link| link.kind == ConnectionKind::Call)
    {
        let (Some(from), Some(to)) = (placements.get(&link.from), placements.get(&link.to)) else {
            continue;
        };
        if from.owner != to.owner {
            continue;
        }
        match (from.role, to.role) {
            (Some(ENTRY), Some(HANDLER)) => {
                entered.insert(&from.owner);
            }
            (Some(HANDLER), _) => {
                implemented.insert(&from.owner);
            }
            _ => {}
        }
    }
    entered.intersection(&implemented).count() >= 2
}

pub(super) fn assess_slice(
    from: &Placement,
    to: &Placement,
    kind: ConnectionKind,
) -> super::Verdict {
    let crossing = match to.role {
        Some(HANDLER | MEMBER) if kind != ConnectionKind::Implementation => (
            Assessment::Conflicting,
            "Connection reaches implementation code in another feature.",
        ),
        _ => UNCLASSIFIED,
    };
    assess_ownership(from, to, crossing)
}

use super::{Assessment, ConnectionKind, Evidence, Placement, Placements};
use std::collections::BTreeSet;

pub(super) fn rules() -> Rules {
    Rules::new(place_slice, slice_signature, assess_slice, auto_signature)
}

fn auto_signature(input: &AutoInput<'_>) -> Shape {
    let mut shape = Shape::default();
    let mut features = BTreeSet::new();
    for &entry in &input.operations.order {
        let operation = &input.operations.operations[&entry];
        let Some(feature) = input
            .placement(entry)
            .filter(|place| place.role == Some(ENTRY))
        else {
            continue;
        };
        if !input.start(operation) {
            continue;
        }
        if let Some(handler) = input.outgoing(entry).find(|&target| {
            input.placement(target).is_some_and(|place| {
                place.owner == feature.owner
                    && place.role == Some(HANDLER)
                    && input.operations.operations[&target].has_body
            })
        }) {
            features.insert(&feature.owner);
            shape.observe(
                entry,
                format!(
                    "{} → {} in {}",
                    input.operation_label(entry),
                    input.operation_label(handler),
                    feature.label
                ),
            );
        }
    }
    shape.require(
        features.len() >= 2,
        "Requires exact entry-to-handler bindings in two feature groups.",
    );
    shape
}
