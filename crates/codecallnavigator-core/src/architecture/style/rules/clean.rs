use super::{AutoInput, Rules, Shape, rings::*};

pub(super) fn place_clean(facts: &Evidence) -> Placements {
    place(facts, clean_role)
}

pub(super) fn clean_signature(facts: &Evidence, placements: &Placements) -> bool {
    let mut application_uses_domain = false;
    let mut inverted_contract = false;
    for link in facts.connections.keys() {
        match roles(placements, &link.from, &link.to) {
            Some((APPLICATION, DOMAIN)) => application_uses_domain = true,
            Some((ADAPTERS | INFRASTRUCTURE, APPLICATION | DOMAIN)) => {
                inverted_contract |= link.kind == ConnectionKind::Implementation;
            }
            _ => {}
        }
    }
    application_uses_domain && inverted_contract
}

pub(super) fn assess_clean(from: &Placement, to: &Placement, _: ConnectionKind) -> super::Verdict {
    use Assessment::*;
    match (from.role.unwrap_or_default(), to.role.unwrap_or_default()) {
        (ADAPTERS | INFRASTRUCTURE, APPLICATION | DOMAIN) | (APPLICATION, DOMAIN) => (
            Supporting,
            "Dependency points inward toward application or domain code.",
        ),
        (APPLICATION | DOMAIN, ADAPTERS | INFRASTRUCTURE) | (DOMAIN, APPLICATION) => (
            Conflicting,
            "Dependency points outward from the application or domain.",
        ),
        _ => UNCLASSIFIED,
    }
}

use super::{Assessment, ConnectionKind, Evidence, Placement, Placements};

pub(super) fn rules() -> Rules {
    Rules::new(place_clean, clean_signature, assess_clean, auto_signature)
}

fn auto_signature(input: &AutoInput<'_>) -> Shape {
    let mut shape = Shape::default();
    for &id in &input.operations.order {
        let operation = &input.operations.operations[&id];
        if input.role(id) != Some(APPLICATION) || !input.start(operation) {
            continue;
        }
        let dependencies = input.dependencies(id);
        let domain = dependencies.iter().find(|domain| {
            input
                .placements
                .get(**domain)
                .is_some_and(|place| place.role == Some(DOMAIN))
        });
        let contract = dependencies.iter().find_map(|&contract| {
            let place = input.placements.get(contract)?;
            if !matches!(place.role, Some(APPLICATION | DOMAIN)) {
                return None;
            }
            let adapter = input.implementations(contract).find(|adapter| {
                input
                    .placements
                    .get(*adapter)
                    .is_some_and(|place| matches!(place.role, Some(ADAPTERS | INFRASTRUCTURE)))
            })?;
            Some((contract, adapter))
        });
        if let (Some(domain), Some((contract, adapter))) = (domain, contract) {
            shape.observe(
                id,
                format!(
                    "{} uses {} and {}, implemented by {}",
                    input.operation_label(id),
                    domain.container,
                    contract.container,
                    adapter.container
                ),
            );
        }
    }
    shape.require(shape.starts() != 0, "Requires one application operation using both a domain type and an inner-owned contract implemented by an outer adapter.");
    shape
}
