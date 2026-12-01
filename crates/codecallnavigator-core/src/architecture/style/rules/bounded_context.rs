use super::{AutoInput, Rules, Shape, ownership::*};

pub(super) fn place_context(facts: &Evidence) -> Placements {
    place(facts, &["contexts", "boundedcontexts"], context_role, false)
}

pub(super) fn context_signature(facts: &Evidence, placements: &Placements) -> bool {
    let models: BTreeSet<_> = placements
        .values()
        .filter(|member| member.role == Some(MODEL))
        .map(|member| &member.owner)
        .collect();
    facts.connections.keys().any(|link| {
        let (Some(from), Some(to)) = (placements.get(&link.from), placements.get(&link.to)) else {
            return false;
        };
        from.owner != to.owner
            && models.contains(&from.owner)
            && models.contains(&to.owner)
            && from.role == Some(TRANSLATOR)
            && to.role == Some(API)
    })
}

pub(super) fn assess_context(
    from: &Placement,
    to: &Placement,
    _: ConnectionKind,
) -> super::Verdict {
    assess_ownership(
        from,
        to,
        match (from.role, to.role) {
            (Some(TRANSLATOR), Some(API)) => (
                Assessment::Supporting,
                "Context crossing goes through a translator and API.",
            ),
            (_, Some(MODEL)) => (
                Assessment::Conflicting,
                "Context crossing directly targets a different domain model.",
            ),
            _ => UNCLASSIFIED,
        },
    )
}

use super::{Assessment, ConnectionKind, Evidence, Placement, Placements};
use crate::search::ClassIdentity;
use std::collections::BTreeSet;

pub(super) fn rules() -> Rules {
    Rules::new(
        place_context,
        context_signature,
        assess_context,
        auto_signature,
    )
    .with_gap("Domain intent unverified")
}

fn auto_signature(input: &AutoInput<'_>) -> Shape {
    let mut shape = Shape::default();
    for &id in &input.operations.order {
        let operation = &input.operations.operations[&id];
        let Some(context) = input
            .placement(id)
            .filter(|place| place.role == Some(TRANSLATOR))
        else {
            continue;
        };
        if !input.start(operation) {
            continue;
        }
        if let Some((model, contract)) = typed_bridge(input, id, context) {
            shape.observe(
                id,
                format!(
                    "{} connects model {} to exposed contract {}",
                    input.operation_label(id),
                    model.container,
                    contract.container
                ),
            );
        }
    }
    shape.require(shape.starts() != 0, "Requires distinct context models and a typed bridge operation using the other context's exposed contract.");
    shape
}

fn typed_bridge<'a>(
    input: &'a AutoInput<'_>,
    id: u32,
    context: &Placement,
) -> Option<(&'a ClassIdentity, &'a ClassIdentity)> {
    let operation = &input.operations.operations[&id];
    let result = operation.return_type.as_ref()?;
    operation.parameter_types.iter().find_map(|parameter| {
        [(parameter, result), (result, parameter)]
            .into_iter()
            .find(|(local, remote)| {
                input
                    .placements
                    .get(*local)
                    .is_some_and(|place| place.owner == context.owner && place.role == Some(MODEL))
                    && remote_contract(input, id, context, remote)
            })
    })
}

fn remote_contract(
    input: &AutoInput<'_>,
    id: u32,
    context: &Placement,
    contract: &ClassIdentity,
) -> bool {
    let Some(remote) = input.placements.get(contract) else {
        return false;
    };
    remote.owner != context.owner
        && remote.role == Some(API)
        && exposed_contract(input, contract)
        && input
            .placements
            .values()
            .any(|model| model.owner == remote.owner && model.role == Some(MODEL))
        && calls_contract(input, id, remote, contract)
}

fn calls_contract(
    input: &AutoInput<'_>,
    id: u32,
    remote: &Placement,
    contract: &ClassIdentity,
) -> bool {
    input.operations.operations[&id]
        .called_types
        .contains(contract)
        || input.outgoing(id).any(|target| {
            let method = &input.operations.operations[&target];
            method.owner == *contract
                || (input
                    .placement(target)
                    .is_some_and(|api| api.owner == remote.owner && api.role == Some(API))
                    && exposed_contract(input, &method.owner)
                    && (method.return_type.as_ref() == Some(contract)
                        || method.parameter_types.contains(contract)))
        })
}

fn exposed_contract(input: &AutoInput<'_>, class: &ClassIdentity) -> bool {
    let facts = &input.facts.classes[class];
    facts.declaration_visibility.or(facts.visibility) == Some(crate::model::Visibility::Public)
        || facts.exported == Some(true)
        || facts.exposed_module_api
}
