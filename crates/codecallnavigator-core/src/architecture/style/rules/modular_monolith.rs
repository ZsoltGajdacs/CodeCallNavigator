use super::{AutoInput, Rules, Shape, ownership::*};

pub(super) fn place_monolith(facts: &Evidence) -> Placements {
    place(facts, &["modules"], module_role, true)
}

pub(super) fn module_signature(facts: &Evidence, placements: &Placements) -> bool {
    let internal_work: BTreeSet<_> = facts
        .connections
        .keys()
        .filter_map(|link| {
            let from = placements.get(&link.from)?;
            let to = placements.get(&link.to)?;
            (from.owner == to.owner && from.role == Some(API) && to.role == Some(INTERNAL))
                .then_some(&from.owner)
        })
        .collect();
    facts.connections.keys().any(|link| {
        let (Some(from), Some(to)) = (placements.get(&link.from), placements.get(&link.to)) else {
            return false;
        };
        from.owner != to.owner && to.role == Some(API) && internal_work.contains(&to.owner)
    })
}

pub(super) fn assess_module(from: &Placement, to: &Placement, _: ConnectionKind) -> super::Verdict {
    assess_ownership(
        from,
        to,
        match to.role {
            Some(API) => (
                Assessment::Supporting,
                "Module crossing targets a public API.",
            ),
            Some(INTERNAL) => (
                Assessment::Conflicting,
                "Module crossing targets an internal class.",
            ),
            _ => UNCLASSIFIED,
        },
    )
}

use super::{Assessment, ConnectionKind, Evidence, Placement, Placements};
use std::collections::BTreeSet;

pub(super) fn rules() -> Rules {
    Rules::new(
        place_monolith,
        module_signature,
        assess_module,
        auto_signature,
    )
    .with_auto_conflict(closed_module_violation)
    .with_gap("Shared deployment unverified")
}

fn auto_signature(input: &AutoInput<'_>) -> Shape {
    let mut shape = Shape::default();
    let crossings = input
        .operations
        .order
        .iter()
        .copied()
        .filter(|&id| declared_module(input, id))
        .filter_map(|source| {
            exposed_crossings(input, source)
                .next()
                .map(|(target, member)| (source, target, member))
        });
    for (source, target, member) in crossings {
        let start = if input.start(&input.operations.operations[&source]) {
            source
        } else {
            target
        };
        shape.observe(
            start,
            format!(
                "{} crosses to {} → {}",
                input.operation_label(source),
                input.operation_label(target),
                input.operation_label(member)
            ),
        );
    }
    shape.require(shape.starts() != 0, "Requires two declared modules and an exposed API operation connected to its own internals.");
    shape
}

fn declared_module(input: &AutoInput<'_>, operation: u32) -> bool {
    input.facts.classes[&input.operations.operations[&operation].owner]
        .module_open
        .is_some()
}

fn exposed_crossings<'a>(
    input: &'a AutoInput<'_>,
    source: u32,
) -> impl Iterator<Item = (u32, u32)> + 'a {
    input.outgoing(source).filter_map(move |target| {
        let caller = input.placement(source)?;
        let api = input.placement(target)?;
        let owner = &input.operations.operations[&target].owner;
        let facts = &input.facts.classes[owner];
        let exposed = facts.exposed_module_api && facts.module_open.is_some();
        if api.owner == caller.owner || !exposed {
            return None;
        }
        let same_module = |id| {
            input
                .placement(id)
                .is_some_and(|place| place.owner == api.owner)
        };
        let member = input.reachable(target, same_module, |id| {
            let owner = &input.operations.operations[&id].owner;
            same_module(id) && !input.facts.classes[owner].exposed_module_api
        })?;
        Some((target, member))
    })
}

fn closed_module_violation(input: &AutoInput<'_>, link: &super::Link, _: super::Verdict) -> bool {
    let (Some(from), Some(to)) = (
        input.placements.get(&link.from),
        input.placements.get(&link.to),
    ) else {
        return false;
    };
    let target = &input.facts.classes[&link.to];
    from.owner != to.owner
        && input.facts.classes[&link.from].module_open.is_some()
        && target.module_open == Some(false)
        && target.declaration_visibility.is_some()
        && !target.exposed_module_api
}
