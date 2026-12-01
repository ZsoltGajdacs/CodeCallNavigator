//! Architecture hypotheses derived from a single saved graph.
mod build_modules;
mod evidence;
mod functional_core;
pub use functional_core::{
    DECLARATION_PATH, FUNCTIONAL_CORE_ROLE, IMPERATIVE_SHELL_ROLE, RoleDeclaration,
};
mod groups;
mod operations;
mod rules;
#[cfg(test)]
mod tests;

use crate::{
    graph::{Filter, GraphIndex},
    model::TargetResolution,
    search::ClassIdentity,
};
use evidence::Evidence;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const RULESET_VERSION: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Hexagonal,
    CleanOnion,
    Layered,
    VerticalSlice,
    BoundedContext,
    ModularMonolith,
    BuildModules,
    FunctionalCoreImperativeShell,
}

impl Style {
    pub const ALL: [Self; 8] = [
        Self::BuildModules,
        Self::Hexagonal,
        Self::CleanOnion,
        Self::Layered,
        Self::VerticalSlice,
        Self::BoundedContext,
        Self::ModularMonolith,
        Self::FunctionalCoreImperativeShell,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hexagonal => "Hexagonal / Ports and Adapters",
            Self::CleanOnion => "Clean / Onion",
            Self::Layered => "Layered",
            Self::VerticalSlice => "Vertical Slice",
            Self::BoundedContext => "DDD Bounded Context",
            Self::ModularMonolith => "Modular Monolith",
            Self::BuildModules => "Build Modules",
            Self::FunctionalCoreImperativeShell => "Functional Core / Imperative Shell",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Mode {
    #[default]
    Auto,
    Calls,
    Explicit {
        style: Style,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub ruleset_version: u32,
    pub selected: Option<Style>,
    pub candidates: Vec<Candidate>,
    pub groups: Vec<Group>,
    pub evidence: Vec<Connection>,
    pub gaps: Vec<String>,
    pub message: String,
    pub auto_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub style: Style,
    /// Signed fit in basis points. Descriptive candidates carry a neutral zero.
    pub score: i32,
    pub supporting: usize,
    pub conflicting: usize,
    pub unclassified: usize,
    pub distinguishing_evidence: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_assessment: Option<AutoAssessment>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoAssessment {
    pub signature_complete: bool,
    pub covered_entries: usize,
    pub total_entries: usize,
    pub violations: Vec<String>,
    pub missing: Vec<String>,
    pub observations: Vec<String>,
    pub qualification: Option<String>,
}

impl AutoAssessment {
    fn credible(&self) -> bool {
        self.signature_complete && self.violations.is_empty()
    }

    fn eligible(&self) -> bool {
        self.credible() && self.covered()
    }

    fn covered(&self) -> bool {
        self.covered_entries >= self.total_entries.div_ceil(2)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub label: String,
    pub members: Vec<ClassIdentity>,
    pub entries: Vec<ClassIdentity>,
    pub roles: Vec<MemberRole>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberRole {
    pub class: ClassIdentity,
    pub role: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionKind {
    Call,
    Implementation,
    TypeDependency,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Assessment {
    Supporting,
    Conflicting,
    Unclassified,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub from: ClassIdentity,
    pub to: ClassIdentity,
    pub kind: ConnectionKind,
    pub assessment: Assessment,
    pub reason: String,
    pub provenance: BTreeSet<String>,
    pub resolutions: BTreeSet<TargetResolution>,
}

pub fn evaluate(graph: &GraphIndex, mode: Mode, selected_sources: Option<usize>) -> Report {
    evaluate_filtered(graph, mode, selected_sources, &Filter::default())
}

pub fn evaluate_filtered(
    graph: &GraphIndex,
    mode: Mode,
    selected_sources: Option<usize>,
    filter: &Filter,
) -> Report {
    evaluate_saved(
        graph,
        mode,
        filter,
        SavedAnalysis {
            selected_sources,
            functional_core: None,
        },
    )
}

pub struct SavedAnalysis<'a> {
    pub selected_sources: Option<usize>,
    pub functional_core: Option<(&'a RoleDeclaration, &'a std::path::Path)>,
}

pub fn evaluate_saved(
    graph: &GraphIndex,
    mode: Mode,
    filter: &Filter,
    analysis: SavedAnalysis<'_>,
) -> Report {
    let auto_available = analysis.selected_sources == Some(1);
    let mut report = Report {
        ruleset_version: RULESET_VERSION,
        auto_available,
        selected: None,
        candidates: Vec::new(),
        groups: Vec::new(),
        evidence: Vec::new(),
        gaps: Vec::new(),
        message: String::new(),
    };
    match mode {
        Mode::Calls => {}
        Mode::Explicit {
            style: Style::BuildModules,
        } => {
            report
                .candidates
                .push(build_modules::candidate(&graph.data));
            build_modules::describe(&mut report, &graph.data, filter);
        }
        Mode::Explicit {
            style: Style::FunctionalCoreImperativeShell,
        } => {
            if analysis.functional_core.is_none()
                && functional_core::detection::applicable(&graph.data)
            {
                describe_inferred_functional_core(&mut report, graph, mode);
            } else {
                functional_core::describe(&mut report, &graph.data, analysis.functional_core);
            }
        }
        Mode::Explicit { style } => {
            let facts = Evidence::from_graph(&graph.data);
            let rules = rules::for_style(style).expect("inferred style has rules");
            let evaluation = rules.evaluate(style, &facts);
            report.candidates.push(evaluation.candidate.clone());
            describe(&mut report, &facts, mode, evaluation);
        }
        Mode::Auto if auto_available => evaluate_auto(&mut report, graph, filter),
        Mode::Auto => {
            report.message =
                "Auto requires a saved analysis of exactly one selected build source.".into();
        }
    }
    report
}

fn describe_inferred_functional_core(report: &mut Report, graph: &GraphIndex, mode: Mode) {
    let facts = Evidence::from_graph(&graph.data);
    let operations = operations::Operations::collect(&graph.data, &facts);
    let evaluation = functional_core::detection::evaluate(&facts, &operations);
    let assessment = evaluation
        .candidate
        .auto_assessment
        .as_ref()
        .expect("functional core assessment");
    report.candidates.push(evaluation.candidate.clone());
    if !assessment.signature_complete {
        report.gaps.extend(assessment.missing.iter().cloned());
        report.message = "C# effect evidence is incomplete. Showing call boundaries.".into();
        return;
    }
    describe(report, &facts, mode, evaluation);
    report.message = "Inferred roles · inspect C# effect evidence".into();
}

fn evaluate_auto(report: &mut Report, graph: &GraphIndex, filter: &Filter) {
    let facts = Evidence::from_graph(&graph.data);
    let operations = operations::Operations::collect(&graph.data, &facts);
    let (winner, reason) = rank_styles(report, &facts, &operations, &graph.data);
    let candidate = build_modules::candidate(&graph.data);
    let modules_available = candidate.distinguishing_evidence;
    report.candidates.push(candidate);
    if let Some(winner) = winner {
        describe(report, &facts, Mode::Auto, winner);
    } else if modules_available {
        build_modules::describe(report, &graph.data, filter);
        report.message = if report.groups.is_empty() {
            format!("{reason} {}", report.message)
        } else {
            format!("{reason} Showing Build Modules.")
        };
    } else {
        report.gaps = facts.gaps;
        report.message = format!("{reason} Showing call boundaries.");
    }
}

fn rank_styles(
    report: &mut Report,
    facts: &Evidence,
    operations: &operations::Operations,
    graph: &crate::model::GraphData,
) -> (Option<rules::Evaluation>, &'static str) {
    let evidence = rules::AutoEvidence::new(facts, operations);
    let mut matching = None;
    let evaluations = Style::ALL.into_iter().filter_map(|style| {
        rules::for_style(style).map(|rules| rules.evaluate_auto(style, &evidence))
    });
    let functional_core = functional_core::detection::applicable(graph)
        .then(|| functional_core::detection::evaluate(facts, operations));
    for evaluation in evaluations.chain(functional_core) {
        report.candidates.push(evaluation.candidate.clone());
        if matching.is_none()
            && evaluation
                .candidate
                .auto_assessment
                .as_ref()
                .is_some_and(AutoAssessment::eligible)
        {
            matching = Some(evaluation);
        }
    }
    report.candidates.sort_by_key(candidate_order);
    match select_winner(&report.candidates) {
        Ok(_) => (matching, ""),
        Err(reason) => (None, reason),
    }
}

fn candidate_order(
    candidate: &Candidate,
) -> (std::cmp::Reverse<bool>, std::cmp::Reverse<bool>, Style) {
    let assessment = candidate.auto_assessment.as_ref().expect("Auto evaluation");
    (
        std::cmp::Reverse(assessment.eligible()),
        std::cmp::Reverse(assessment.credible()),
        candidate.style,
    )
}

fn describe(report: &mut Report, facts: &Evidence, mode: Mode, evaluation: rules::Evaluation) {
    let style = evaluation.candidate.style;
    report.selected = Some(style);
    report.gaps.clone_from(&facts.gaps);
    report.groups = groups::collect(style, facts, &evaluation.placements);
    report.evidence = evaluation.explain(facts);
    if mode != Mode::Auto && !evaluation.candidate.distinguishing_evidence {
        report.gaps.push(format!(
            "{} has insufficient distinguishing evidence.",
            style.label()
        ));
    }
    report.gaps.extend(evaluation.gap().map(str::to_owned));
    report.message = match (mode, report.groups.is_empty()) {
        (_, true) => format!("{}: no groups could be inferred.", style.label()),
        (Mode::Auto, false) => {
            match evaluation
                .candidate
                .auto_assessment
                .as_ref()
                .and_then(|value| value.qualification.as_deref())
            {
                Some(qualification) => {
                    format!("Structural match: {}. {qualification}.", style.label())
                }
                None => format!("Best fit: {}.", style.label()),
            }
        }
        _ => format!("Evaluating {}.", style.label()),
    };
}

fn select_winner(candidates: &[Candidate]) -> Result<Style, &'static str> {
    let mut credible = candidates.iter().filter_map(|candidate| {
        candidate
            .auto_assessment
            .as_ref()
            .filter(|assessment| assessment.credible())
            .map(|assessment| (candidate.style, assessment))
    });
    let Some((style, assessment)) = credible.next() else {
        return Err("No architecture style has a complete, contradiction-free signature.");
    };
    if credible.next().is_some() {
        return Err("Multiple architecture styles have a credible signature.");
    }
    if !assessment.covered() {
        return Err(
            "Architecture evidence covers fewer than half of the recognized entry classes.",
        );
    }
    Ok(style)
}
