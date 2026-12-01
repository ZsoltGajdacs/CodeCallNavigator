//! Descriptive grouping by the build and project recorded on graph nodes.
use super::{
    Assessment, Candidate, Report, Style,
    evidence::Evidence,
    groups::{self, Placement, Placements},
};
use crate::{graph::Filter, model::GraphData};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn candidate(graph: &GraphData) -> Candidate {
    let mut modules = graph.nodes.iter().filter_map(|node| {
        (!node.is_test
            && !node.is_generated
            && !node.container.is_empty()
            && has_owner(&node.build, &node.project))
        .then_some((&node.build, &node.project))
    });
    let distinguishing_evidence = modules
        .next()
        .is_some_and(|first| modules.any(|owner| first != owner));
    Candidate {
        style: Style::BuildModules,
        score: 0,
        supporting: 0,
        conflicting: 0,
        unclassified: 0,
        distinguishing_evidence,
        auto_assessment: None,
    }
}

pub(super) fn describe(report: &mut Report, graph: &GraphData, filter: &Filter) {
    let facts = Evidence::for_build_modules(graph, filter);
    report.selected = Some(Style::BuildModules);
    report.groups = groups::collect(Style::BuildModules, &facts, &place(&facts));
    report.evidence = facts
        .connections
        .iter()
        .map(|(link, attribution)| {
            attribution.connection(link, Assessment::Unclassified, "Recorded class connection.")
        })
        .collect();
    report.message = if report.groups.is_empty() {
        "Build Modules has no visible classes with recorded module ownership."
    } else {
        "Grouping classes by recorded build module."
    }
    .into();
}

fn place(facts: &Evidence) -> Placements {
    let mut builds_by_project = BTreeMap::<_, BTreeSet<_>>::new();
    for class in facts
        .classes
        .keys()
        .filter(|class| has_owner(&class.build, &class.project))
    {
        builds_by_project
            .entry(&class.project)
            .or_default()
            .insert(&class.build);
    }
    facts
        .classes
        .keys()
        .filter_map(|class| {
            let builds = builds_by_project.get(&class.project)?;
            if !builds.contains(&class.build) {
                return None;
            }
            let label = if builds.len() == 1 {
                class.project.clone()
            } else {
                format!("{} ({})", class.project, class.build)
            };
            Some((
                class.clone(),
                Placement {
                    owner: vec![class.build.clone(), class.project.clone()],
                    label,
                    role: None,
                },
            ))
        })
        .collect()
}

fn has_owner(build: &str, project: &str) -> bool {
    !build.is_empty() && !project.is_empty()
}
