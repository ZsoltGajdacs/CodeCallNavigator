use super::super::{
    Assessment, ConnectionKind,
    evidence::{ClassFacts, Evidence},
    groups::{Placement, Placements},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const PRESENTATION: &str = "Presentation";
pub(super) const BUSINESS: &str = "Business";
pub(super) const PERSISTENCE: &str = "Persistence";
pub(super) const DOMAIN: &str = "Domain";
pub(super) const APPLICATION: &str = "Application";
pub(super) const ADAPTERS: &str = "Interface adapters";
pub(super) const INFRASTRUCTURE: &str = "Infrastructure";
pub(super) const CORE: &str = "Core";
pub(super) const INBOUND_PORT: &str = "Inbound port";
pub(super) const OUTBOUND_PORT: &str = "Outbound port";
pub(super) const INBOUND_ADAPTER: &str = "Inbound adapter";
pub(super) const OUTBOUND_ADAPTER: &str = "Outbound adapter";
const UNCLASSIFIED_ADAPTER: &str = "Adapter";

pub(super) fn place(facts: &Evidence, role: fn(&ClassFacts) -> Option<&'static str>) -> Placements {
    facts
        .classes
        .iter()
        .filter_map(|(class, metadata)| Some((class.clone(), placement(role(metadata)?))))
        .collect()
}

fn placement(role: &'static str) -> Placement {
    let label = match role {
        INBOUND_PORT | OUTBOUND_PORT => CORE,
        _ => role,
    };
    Placement {
        owner: vec![label.into()],
        label: label.into(),
        role: Some(role),
    }
}

pub(super) fn infer_ports(facts: &Evidence, placements: &mut Placements) {
    let mut inferred = BTreeMap::<_, BTreeSet<_>>::new();
    let mut adapters = BTreeSet::new();
    let implementation_links = facts
        .connections
        .keys()
        .filter(|link| link.kind == ConnectionKind::Implementation);
    for link in implementation_links {
        let Some((from, to)) = roles(placements, &link.from, &link.to) else {
            continue;
        };
        if let Some(port) = port_direction(from, to, facts.classes[&link.to].interface) {
            inferred.entry(&link.to).or_default().insert(port);
        }
        if from == UNCLASSIFIED_ADAPTER && matches!(to, CORE | OUTBOUND_PORT) {
            adapters.insert(&link.from);
        }
    }
    let ports = inferred.into_iter().filter_map(|(class, roles)| {
        (roles.len() == 1).then(|| {
            (
                class.clone(),
                placement(roles.first().expect("one inferred role")),
            )
        })
    });
    placements.extend(ports);
    placements.extend(
        adapters
            .into_iter()
            .map(|class| (class.clone(), placement(OUTBOUND_ADAPTER))),
    );
}

fn port_direction(from: &str, to: &str, interface: bool) -> Option<&'static str> {
    match (from, to, interface) {
        (CORE, CORE, true) => Some(INBOUND_PORT),
        (OUTBOUND_ADAPTER | UNCLASSIFIED_ADAPTER, CORE, true) => Some(OUTBOUND_PORT),
        _ => None,
    }
}

pub(super) fn roles(
    placements: &Placements,
    from: &crate::search::ClassIdentity,
    to: &crate::search::ClassIdentity,
) -> Option<(&'static str, &'static str)> {
    Some((placements.get(from)?.role?, placements.get(to)?.role?))
}

fn presentation(class: &ClassFacts) -> bool {
    class.entry
        || class.in_path(&[
            "web",
            "presentation",
            "controllers",
            "endpoints",
            "ui",
            "cli",
            "rest",
        ])
        || class.named_like(&["controller", "endpoint", "presenter"])
}

fn application(class: &ClassFacts) -> bool {
    class.in_path(&[
        "application",
        "usecase",
        "usecases",
        "use-cases",
        "interactors",
    ])
}

fn domain(class: &ClassFacts) -> bool {
    class.in_path(&["domain", "core", "entities"])
}

fn infrastructure(class: &ClassFacts) -> bool {
    class.in_path(&[
        "data",
        "persistence",
        "repository",
        "repositories",
        "dal",
        "storage",
        "infrastructure",
        "integrations",
    ]) || class.named_like(&["repository", "dao", "sqlclient"])
}

pub(super) fn layered_role(class: &ClassFacts) -> Option<&'static str> {
    if presentation(class) {
        Some(PRESENTATION)
    } else if infrastructure(class) {
        Some(PERSISTENCE)
    } else if business(class) {
        Some(BUSINESS)
    } else {
        None
    }
}

fn business(class: &ClassFacts) -> bool {
    application(class) || domain(class) || class.in_path(&["service", "services", "business"])
}

pub(super) fn clean_role(class: &ClassFacts) -> Option<&'static str> {
    if domain(class) {
        Some(DOMAIN)
    } else if application(class) {
        Some(APPLICATION)
    } else if infrastructure(class) {
        Some(INFRASTRUCTURE)
    } else if presentation(class) || class.in_path(&["adapters", "adapter"]) {
        Some(ADAPTERS)
    } else {
        None
    }
}

pub(super) fn hexagonal_role(class: &ClassFacts) -> Option<&'static str> {
    if class.interface && class.in_path(&["port", "ports"]) {
        return direction(class, INBOUND_PORT, OUTBOUND_PORT).or(Some(CORE));
    }
    if class.in_path(&["adapter", "adapters"]) {
        return direction(class, INBOUND_ADAPTER, OUTBOUND_ADAPTER)
            .or_else(|| adapter_role(class))
            .or(Some(UNCLASSIFIED_ADAPTER));
    }
    if application(class) || domain(class) {
        return Some(CORE);
    }
    adapter_role(class)
}

fn direction(
    class: &ClassFacts,
    inbound: &'static str,
    outbound: &'static str,
) -> Option<&'static str> {
    if class.in_path(&["in", "inbound", "primary", "driving"]) {
        Some(inbound)
    } else if class.in_path(&["out", "outbound", "secondary", "driven"]) {
        Some(outbound)
    } else {
        None
    }
}

fn adapter_role(class: &ClassFacts) -> Option<&'static str> {
    if presentation(class) {
        Some(INBOUND_ADAPTER)
    } else if infrastructure(class) {
        Some(OUTBOUND_ADAPTER)
    } else {
        None
    }
}

pub(super) const UNCLASSIFIED: super::Verdict = (
    Assessment::Unclassified,
    "This connection does not establish a dependency direction for the style.",
);
