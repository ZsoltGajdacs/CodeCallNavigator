use super::super::{
    Assessment,
    evidence::{ClassFacts, Evidence},
    groups::{Placement, Placements},
};
use crate::{model::Visibility, search::ClassIdentity};

pub(super) const API: &str = "Public API";
pub(super) const ENTRY: &str = "Feature entry";
pub(super) const HANDLER: &str = "Feature handler";
pub(super) const MODEL: &str = "Domain model";
pub(super) const TRANSLATOR: &str = "Context translator";
pub(super) const INTERNAL: &str = "Internal member";
pub(super) const MEMBER: &str = "Member";

const TECHNICAL: &[&str] = &[
    "api",
    "internal",
    "application",
    "domain",
    "model",
    "models",
    "services",
    "service",
    "persistence",
    "repository",
    "repositories",
    "adapters",
    "adapter",
    "ports",
    "port",
    "infrastructure",
    "controllers",
    "endpoints",
    "presentation",
    "web",
    "handlers",
    "entities",
    "usecase",
    "usecases",
    "integration",
    "translation",
    "anticorruption",
    "contract",
    "contracts",
];

const BROAD_PACKAGES: &[&str] = &[
    "com",
    "org",
    "net",
    "io",
    "java",
    "kotlin",
    "ts",
    "src",
    "main",
    "app",
    "features",
    "modules",
    "contexts",
    "boundedcontexts",
];

pub(super) fn place(
    facts: &Evidence,
    markers: &[&str],
    role: fn(&ClassFacts) -> &'static str,
    use_module_declarations: bool,
) -> Placements {
    facts
        .classes
        .iter()
        .filter_map(|(class, metadata)| {
            let (owner, label) = owner(class, metadata, markers, use_module_declarations)?;
            Some((
                class.clone(),
                Placement {
                    owner,
                    label,
                    role: Some(role(metadata)),
                },
            ))
        })
        .collect()
}

fn owner(
    class: &ClassIdentity,
    facts: &ClassFacts,
    markers: &[&str],
    use_module_declarations: bool,
) -> Option<(Vec<String>, String)> {
    if use_module_declarations && let Some(module) = &facts.module {
        return qualified_owner(class, module, module.last()?.clone());
    }
    if facts.in_path(&["shared", "common", "platform"]) {
        return None;
    }
    let owner_path = inferred_owner_path(markers, &facts.path);
    let label = owner_path
        .last()
        .filter(|name| !BROAD_PACKAGES.contains(&name.as_str()))
        .cloned()
        .or_else(|| {
            (use_module_declarations && owner_path.is_empty() && !class.project.is_empty())
                .then(|| class.project.clone())
        })?;
    qualified_owner(class, &facts.namespace[..owner_path.len()], label)
}

fn inferred_owner_path<'a>(markers: &[&str], path: &'a [String]) -> &'a [String] {
    if let Some(index) = path
        .iter()
        .rposition(|segment| markers.contains(&segment.as_str()))
        && let Some(named) = path.get(..index + 2)
    {
        return named;
    }
    let end = path
        .iter()
        .position(|segment| TECHNICAL.contains(&segment.as_str()))
        .unwrap_or(path.len());
    &path[..end]
}

fn qualified_owner(
    class: &ClassIdentity,
    path: &[String],
    label: String,
) -> Option<(Vec<String>, String)> {
    let mut owner = vec![class.build.clone(), class.project.clone()];
    owner.extend_from_slice(path);
    Some((owner, label))
}

fn api(facts: &ClassFacts) -> bool {
    facts.named_interface
        || facts.in_path(&["api", "public", "contracts", "contract"])
        || facts.named_like(&["api", "facade"])
        || facts.annotations.contains("namedinterface")
}

pub(super) fn feature_role(facts: &ClassFacts) -> &'static str {
    if facts.entry || facts.named_like(&["endpoint", "controller"]) {
        ENTRY
    } else if facts.in_path(&["handlers", "usecases"]) || facts.named_like(&["handler"]) {
        HANDLER
    } else {
        MEMBER
    }
}

pub(super) fn context_role(facts: &ClassFacts) -> &'static str {
    if facts.in_path(&["translation", "anticorruption"])
        || facts.named_like(&["translator", "anticorruptionlayer"])
    {
        TRANSLATOR
    } else if api(facts) {
        API
    } else if facts.in_path(&["domain", "model", "models", "entities"]) {
        MODEL
    } else {
        MEMBER
    }
}

pub(super) fn module_role(facts: &ClassFacts) -> &'static str {
    if module_api(facts) {
        API
    } else if module_internal(facts) {
        INTERNAL
    } else {
        MEMBER
    }
}

fn module_api(facts: &ClassFacts) -> bool {
    api(facts)
        || (facts.visibility == Some(Visibility::Public)
            && facts.module.as_ref() == Some(&facts.namespace))
}

fn module_internal(facts: &ClassFacts) -> bool {
    if facts.in_path(&["internal", "persistence", "domain", "model"]) {
        return true;
    }
    if facts.named_like(&["repository"]) {
        return true;
    }
    facts
        .visibility
        .is_some_and(|visibility| visibility != Visibility::Public)
        && facts.named_like(&["service"])
}

pub(super) fn assess_ownership(
    from: &Placement,
    to: &Placement,
    crossing: super::Verdict,
) -> super::Verdict {
    if from.owner == to.owner {
        (
            Assessment::Supporting,
            "Connection stays within the inferred group.",
        )
    } else {
        crossing
    }
}

pub(super) const UNCLASSIFIED: super::Verdict = (
    Assessment::Unclassified,
    "The crossing does not establish an architectural contract.",
);
