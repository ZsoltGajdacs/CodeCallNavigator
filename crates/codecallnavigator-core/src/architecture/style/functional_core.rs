pub(super) mod detection;

use super::{
    Assessment, ConnectionKind, Evidence, Report, Style,
    evidence::declaration_owner,
    groups::{Placement, Placements, collect},
    rules::{Evaluation, Verdict, is_resolved},
};
use crate::{model::GraphData, search::ClassIdentity};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

pub const FUNCTIONAL_CORE_ROLE: &str = "Functional Core";
pub const IMPERATIVE_SHELL_ROLE: &str = "Imperative Shell";

pub const DECLARATION_PATH: &str = ".codecallnavigator/functional-core.yml";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum RoleDeclaration {
    Declared {
        core: Vec<String>,
        shell: Vec<String>,
    },
    Invalid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    core: Vec<String>,
    shell: Vec<String>,
}

impl RoleDeclaration {
    pub fn parse(bytes: &[u8]) -> Self {
        let Ok(Manifest {
            version: 1,
            core,
            shell,
        }) = serde_yaml::from_slice(bytes)
        else {
            return Self::Invalid;
        };
        match (normalize_prefixes(core), normalize_prefixes(shell)) {
            (Some(core), Some(shell)) => Self::Declared { core, shell },
            _ => Self::Invalid,
        }
    }
}

fn normalize_prefixes(mut prefixes: Vec<String>) -> Option<Vec<String>> {
    if prefixes.is_empty() || !prefixes.iter().all(|prefix| valid_prefix(prefix)) {
        return None;
    }
    prefixes.sort_unstable();
    prefixes.dedup();
    Some(prefixes)
}

fn valid_prefix(prefix: &str) -> bool {
    !prefix.is_empty()
        && !prefix.contains(['\\', ':'])
        && prefix
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
        && Path::new(prefix)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Role {
    Core,
    Shell,
}

impl Role {
    fn placement(self) -> Placement {
        let (key, label) = match self {
            Self::Core => ("functional_core", FUNCTIONAL_CORE_ROLE),
            Self::Shell => ("imperative_shell", IMPERATIVE_SHELL_ROLE),
        };
        Placement {
            owner: vec![key.into()],
            label: label.into(),
            role: Some(label),
        }
    }
}

pub(super) fn describe(
    report: &mut Report,
    graph: &GraphData,
    declaration: Option<(&RoleDeclaration, &Path)>,
) {
    let Some((RoleDeclaration::Declared { core, shell }, root)) = declaration else {
        let message = if declaration.is_some() {
            "Invalid functional-core.yml. Expected version 1 and repository-relative core and shell directory prefixes."
        } else {
            "No saved functional-core.yml. Add core and shell declarations and refresh analysis."
        };
        report.gaps.push(message.into());
        report.message = format!("{message} Showing call boundaries.");
        return;
    };
    let facts = Evidence::from_graph(graph);
    let prefixes = RolePrefixes { root, core, shell };
    let roles = prefixes.assign(graph, &facts, &mut report.gaps);
    let style = Style::FunctionalCoreImperativeShell;
    let both_roles = roles.values().any(|role| *role == Role::Core)
        && roles.values().any(|role| *role == Role::Shell);
    let evaluation = evaluation(&facts, &roles, both_roles);
    report.candidates.push(evaluation.candidate.clone());
    if !both_roles {
        report.message =
            "Both core and shell need unambiguous production members. Showing call boundaries."
                .into();
        report.gaps.push(report.message.clone());
        return;
    }
    report.selected = Some(style);
    report.groups = collect(style, &facts, &evaluation.placements);
    report.evidence = evaluation.explain(&facts);
    report.gaps.extend(facts.gaps);
    report.message = "Declared roles · purity unverified".into();
}

fn evaluation(
    facts: &Evidence,
    roles: &BTreeMap<ClassIdentity, Role>,
    signature: bool,
) -> Evaluation {
    let placements = roles
        .iter()
        .map(|(class, role)| (class.clone(), role.placement()))
        .collect::<Placements>();
    let verdicts = facts
        .connections
        .iter()
        .map(|(link, attribution)| {
            classify(
                roles.get(&link.from).copied(),
                roles.get(&link.to).copied(),
                link.kind,
                is_resolved(link, attribution),
            )
        })
        .collect();
    Evaluation::from_verdicts(
        Style::FunctionalCoreImperativeShell,
        placements,
        verdicts,
        signature,
    )
}

fn source_owners(graph: &GraphData) -> impl Iterator<Item = (ClassIdentity, &str)> {
    let nodes = graph
        .nodes
        .iter()
        .filter(|node| !node.is_test && !node.is_generated)
        .map(|node| (ClassIdentity::from_node(node), node.file.as_str()));
    let declarations = graph
        .architecture
        .iter()
        .filter(|architecture| architecture.version == crate::architecture::FACTS_VERSION)
        .flat_map(|architecture| &architecture.files)
        .filter(|file| !file.is_test)
        .flat_map(|file| {
            file.type_declarations.iter().filter_map(|declaration| {
                declaration_owner(file, None, declaration).map(|owner| (owner, file.file.as_str()))
            })
        });
    nodes.chain(declarations)
}

struct RolePrefixes<'a> {
    root: &'a Path,
    core: &'a [String],
    shell: &'a [String],
}

impl RolePrefixes<'_> {
    fn assign(
        &self,
        graph: &GraphData,
        facts: &Evidence,
        gaps: &mut Vec<String>,
    ) -> BTreeMap<ClassIdentity, Role> {
        let prefixes = self.all();
        let mut matched = BTreeSet::new();
        let mut assignments = BTreeMap::<_, BTreeSet<_>>::new();
        for (class, source) in
            source_owners(graph).filter(|(class, _)| facts.classes.contains_key(class))
        {
            let path = Path::new(source).strip_prefix(self.root).ok();
            let declared = match_prefixes(&prefixes, path, &mut matched);
            assignments.entry(class).or_default().extend(declared);
        }
        self.report_gaps(&prefixes, &matched, gaps);
        assignments
            .into_iter()
            .filter_map(|(class, roles)| {
                if roles.len() == 1 {
                    return roles.first().copied().flatten().map(|role| (class, role));
                }
                gaps.push(format!(
                    "{} spans multiple or undeclared roles.",
                    class.container
                ));
                None
            })
            .collect()
    }

    fn all(&self) -> Vec<(Role, &str)> {
        self.core
            .iter()
            .map(|path| (Role::Core, path.as_str()))
            .chain(self.shell.iter().map(|path| (Role::Shell, path.as_str())))
            .collect()
    }

    fn report_gaps(
        &self,
        prefixes: &[(Role, &str)],
        matched: &BTreeSet<(Role, &str)>,
        gaps: &mut Vec<String>,
    ) {
        gaps.extend(
            prefixes
                .iter()
                .filter(|entry| !matched.contains(entry))
                .map(|(_, prefix)| format!("Role prefix {prefix} matches no production source.")),
        );
        let pairs = self
            .core
            .iter()
            .flat_map(|core| self.shell.iter().map(move |shell| (core, shell)));
        gaps.extend(
            pairs
                .filter(|(core, shell)| {
                    Path::new(core).starts_with(shell) || Path::new(shell).starts_with(core)
                })
                .map(|(core, shell)| format!("Core prefix {core} overlaps shell prefix {shell}.")),
        );
    }
}

fn match_prefixes<'a>(
    prefixes: &[(Role, &'a str)],
    path: Option<&Path>,
    matched: &mut BTreeSet<(Role, &'a str)>,
) -> BTreeSet<Option<Role>> {
    let mut roles = BTreeSet::new();
    if let Some(path) = path {
        for &(role, prefix) in prefixes
            .iter()
            .filter(|(_, prefix)| path.starts_with(prefix))
        {
            matched.insert((role, prefix));
            roles.insert(Some(role));
        }
    }
    if roles.is_empty() {
        roles.insert(None);
    }
    roles
}

fn classify(from: Option<Role>, to: Option<Role>, kind: ConnectionKind, resolved: bool) -> Verdict {
    match (resolved, from, to, kind) {
        (true, Some(Role::Shell), Some(Role::Core), ConnectionKind::Call) => (
            Assessment::Supporting,
            "The imperative shell calls the functional core.",
        ),
        (true, Some(Role::Core), Some(Role::Shell), _) => (
            Assessment::Conflicting,
            "The declared functional core depends on the imperative shell.",
        ),
        (false, ..) => (
            Assessment::Unclassified,
            "The possible runtime target leaves the boundary dependency unresolved.",
        ),
        _ => (
            Assessment::Unclassified,
            "This relationship does not establish a core and shell crossing.",
        ),
    }
}
