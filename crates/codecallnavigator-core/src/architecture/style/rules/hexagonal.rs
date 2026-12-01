use super::{AutoInput, Rules, Shape, rings::*};

pub(super) fn place_hexagonal(facts: &Evidence) -> Placements {
    let mut placements = place(facts, hexagonal_role);
    infer_ports(facts, &mut placements);
    placements
}

pub(super) fn hexagonal_signature(facts: &Evidence, placements: &Placements) -> bool {
    let mut inbound_calls = BTreeSet::new();
    let mut inbound_bindings = Vec::new();
    let mut outbound_bindings = BTreeSet::new();
    let mut outbound_calls = BTreeSet::new();
    for link in facts.connections.keys() {
        match (roles(placements, &link.from, &link.to), link.kind) {
            (Some((INBOUND_ADAPTER, INBOUND_PORT | CORE)), ConnectionKind::Call) => {
                inbound_calls.insert(&link.to);
            }
            (Some((CORE, INBOUND_PORT)), ConnectionKind::Implementation) => {
                inbound_bindings.push((&link.from, &link.to));
            }
            (Some((OUTBOUND_ADAPTER, OUTBOUND_PORT)), ConnectionKind::Implementation) => {
                outbound_bindings.insert(&link.to);
            }
            (
                Some((CORE, OUTBOUND_PORT)),
                ConnectionKind::Call | ConnectionKind::TypeDependency,
            ) => {
                outbound_calls.insert(&link.to);
            }
            _ => {}
        }
    }
    inbound_bindings.into_iter().any(|(implementation, port)| {
        inbound_calls.contains(implementation) || inbound_calls.contains(port)
    }) && outbound_bindings
        .intersection(&outbound_calls)
        .next()
        .is_some()
}

pub(super) fn assess_hexagonal(
    from: &Placement,
    to: &Placement,
    kind: ConnectionKind,
) -> super::Verdict {
    use Assessment::*;
    match (from.role.unwrap_or_default(), to.role.unwrap_or_default()) {
        (INBOUND_ADAPTER, INBOUND_PORT) | (CORE, OUTBOUND_PORT) => {
            (Supporting, "Dependency goes through a core-owned port.")
        }
        (CORE, INBOUND_PORT) | (OUTBOUND_ADAPTER, OUTBOUND_PORT)
            if kind == ConnectionKind::Implementation =>
        {
            (
                Supporting,
                "Implementation depends on the core-owned port contract.",
            )
        }
        (CORE, OUTBOUND_ADAPTER) => (Conflicting, "Core has a dependency on an outbound adapter."),
        (INBOUND_ADAPTER, CORE) => (
            Unclassified,
            "The invocation reaches the core; its port binding is unresolved.",
        ),
        _ => UNCLASSIFIED,
    }
}

use super::{Assessment, ConnectionKind, Evidence, Placement, Placements};
use std::collections::BTreeSet;

pub(super) fn rules() -> Rules {
    Rules::new(
        place_hexagonal,
        hexagonal_signature,
        assess_hexagonal,
        auto_signature,
    )
}

fn auto_signature(input: &AutoInput<'_>) -> Shape {
    let mut shape = Shape::default();
    for &entry in &input.operations.order {
        let operation = &input.operations.operations[&entry];
        if input.role(entry) != Some(INBOUND_ADAPTER) || !input.start(operation) {
            continue;
        }
        let matches = input
            .outgoing(entry)
            .flat_map(|id| inbound_operations(input, id))
            .find_map(|core| {
                let port = outbound_port(input, core)?;
                Some((core, port))
            });
        if let Some((core, port)) = matches {
            shape.observe(
                entry,
                format!(
                    "{} → {} → {} (implemented outbound port)",
                    input.operation_label(entry),
                    input.operation_label(core),
                    port.container
                ),
            );
        }
    }
    shape.require(shape.starts() != 0, "Requires a connected inbound operation and a core-owned outbound contract with a resolved outer implementation.");
    shape
}

fn inbound_operations(input: &AutoInput<'_>, destination: u32) -> Vec<u32> {
    let operations = &input.operations.operations;
    let target = &operations[&destination];
    match input.role(destination) {
        Some(CORE) if target.public => vec![destination],
        Some(INBOUND_PORT) => {
            let matches: Vec<_> = input
                .implementations(&target.owner)
                .flat_map(|owner| {
                    operations.iter().filter_map(move |(&id, candidate)| {
                        (&candidate.owner == owner
                            && candidate.name == target.name
                            && target.parameter_signature.is_some()
                            && candidate.parameter_signature == target.parameter_signature
                            && input.role(id) == Some(CORE))
                        .then_some(id)
                    })
                })
                .collect();
            if matches.len() == 1 {
                matches
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

fn outbound_port<'a>(
    input: &'a AutoInput<'_>,
    operation: u32,
) -> Option<&'a crate::search::ClassIdentity> {
    let contract_used = |id| matching_port(input, id).is_some();
    let endpoint = if contract_used(operation) {
        operation
    } else {
        input.reachable(
            operation,
            |id| input.role(id) == Some(CORE),
            |id| input.role(id) == Some(CORE) && contract_used(id),
        )?
    };
    matching_port(input, endpoint)
}

fn matching_port<'a>(
    input: &'a AutoInput<'_>,
    operation: u32,
) -> Option<&'a crate::search::ClassIdentity> {
    input.dependencies(operation).into_iter().find(|port| {
        input
            .placements
            .get(*port)
            .is_some_and(|place| place.role == Some(OUTBOUND_PORT))
            && input.implementations(port).any(|adapter| {
                input
                    .placements
                    .get(adapter)
                    .is_some_and(|place| place.role == Some(OUTBOUND_ADAPTER))
            })
    })
}
