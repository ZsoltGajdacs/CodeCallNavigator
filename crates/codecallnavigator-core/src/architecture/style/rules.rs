mod auto;
mod bounded_context;
mod clean;
mod hexagonal;
mod layered;
mod modular_monolith;
mod ownership;
mod rings;
mod vertical_slice;

use auto::{AutoInput, Shape};

use super::{
    Assessment, Candidate, Connection, ConnectionKind, Style,
    evidence::{Attribution, Evidence, Link},
    groups::{Placement, Placements},
    operations::Operations,
};
use crate::model::TargetResolution;
use std::collections::BTreeSet;

pub(super) type Verdict = (Assessment, &'static str);
type Judge = fn(&Placement, &Placement, ConnectionKind) -> Verdict;
type Place = fn(&Evidence) -> Placements;
type Signature = fn(&Evidence, &Placements) -> bool;
type AutoSignature = fn(&AutoInput<'_>) -> Shape;
type AutoConflict = fn(&AutoInput<'_>, &Link, Verdict) -> bool;

pub(super) struct Rules {
    place: Place,
    signature: Signature,
    judge: Judge,
    auto_signature: AutoSignature,
    auto_conflict: AutoConflict,
    gap: Option<&'static str>,
}

pub(super) fn for_style(style: Style) -> Option<Rules> {
    Some(match style {
        Style::Hexagonal => hexagonal::rules(),
        Style::CleanOnion => clean::rules(),
        Style::Layered => layered::rules(),
        Style::VerticalSlice => vertical_slice::rules(),
        Style::BoundedContext => bounded_context::rules(),
        Style::ModularMonolith => modular_monolith::rules(),
        Style::BuildModules | Style::FunctionalCoreImperativeShell => return None,
    })
}

pub(super) struct Evaluation {
    pub placements: Placements,
    pub candidate: Candidate,
    verdicts: Vec<Verdict>,
    gap: Option<&'static str>,
}

impl Evaluation {
    pub(super) fn explain(&self, facts: &Evidence) -> Vec<Connection> {
        let mut evidence: Vec<_> = facts
            .connections
            .iter()
            .zip(&self.verdicts)
            .map(|((link, attribution), &(assessment, reason))| {
                attribution.connection(link, assessment, reason)
            })
            .collect();
        evidence.sort_by_key(|connection| match connection.assessment {
            Assessment::Conflicting => 0,
            Assessment::Supporting => 1,
            Assessment::Unclassified => 2,
        });
        evidence
    }

    pub(super) fn gap(&self) -> Option<&'static str> {
        self.gap
    }
}

impl Rules {
    fn new(
        place: Place,
        signature: Signature,
        judge: Judge,
        auto_signature: AutoSignature,
    ) -> Self {
        Self {
            place,
            signature,
            judge,
            auto_signature,
            auto_conflict: |_, _, verdict| verdict.0 == Assessment::Conflicting,
            gap: None,
        }
    }

    fn with_gap(mut self, gap: &'static str) -> Self {
        self.gap = Some(gap);
        self
    }

    fn with_auto_conflict(mut self, conflict: AutoConflict) -> Self {
        self.auto_conflict = conflict;
        self
    }

    pub(super) fn evaluate_auto(&self, style: Style, evidence: &AutoEvidence<'_>) -> Evaluation {
        let mut evaluation = self.evaluate(style, evidence.facts);
        let input = AutoInput {
            facts: evidence.facts,
            operations: evidence.operations,
            placements: &evaluation.placements,
        };
        let shape = (self.auto_signature)(&input);
        let mut assessment = shape.assess(evidence.operations, self.gap);
        assessment.violations = evidence
            .resolved
            .iter()
            .filter_map(|link| {
                let from = input.placements.get(&link.from)?;
                let to = input.placements.get(&link.to)?;
                let verdict = (self.judge)(from, to, link.kind);
                (self.auto_conflict)(&input, link, verdict)
                    .then(|| format!("{} → {}", link.from.container, link.to.container))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(12)
            .collect();
        for ((link, attribution), verdict) in evidence
            .facts
            .connections
            .iter()
            .zip(&mut evaluation.verdicts)
        {
            *verdict = auto_verdict(
                *verdict,
                is_resolved(link, attribution),
                (self.auto_conflict)(&input, link, *verdict),
            );
        }
        evaluation.candidate.distinguishing_evidence = assessment.signature_complete;
        evaluation.candidate.auto_assessment = Some(assessment);
        evaluation
    }

    pub(super) fn evaluate(&self, style: Style, facts: &Evidence) -> Evaluation {
        let placements = (self.place)(facts);
        let distinguishing_evidence = (self.signature)(facts, &placements);
        let verdicts: Vec<_> = facts
            .connections
            .iter()
            .map(|(link, attribution)| assess_link(self.judge, &placements, link, attribution))
            .collect();
        let mut evaluation =
            Evaluation::from_verdicts(style, placements, verdicts, distinguishing_evidence);
        evaluation.gap = self.gap;
        evaluation
    }
}

impl Evaluation {
    pub(super) fn from_verdicts(
        style: Style,
        placements: Placements,
        verdicts: Vec<Verdict>,
        distinguishing_evidence: bool,
    ) -> Self {
        let (mut supporting, mut conflicting, mut unclassified) = (0, 0, 0);
        for (assessment, _) in &verdicts {
            match assessment {
                Assessment::Supporting => supporting += 1,
                Assessment::Conflicting => conflicting += 1,
                Assessment::Unclassified => unclassified += 1,
            }
        }
        let total = verdicts.len();
        let score = if total == 0 {
            0
        } else {
            ((supporting as i128 - conflicting as i128) * 10_000 / total as i128) as i32
        };
        Evaluation {
            placements,
            candidate: Candidate {
                style,
                score,
                supporting,
                conflicting,
                unclassified,
                distinguishing_evidence,
                auto_assessment: None,
            },
            verdicts,
            gap: None,
        }
    }
}

fn assess_link(
    judge: Judge,
    placements: &Placements,
    link: &Link,
    attribution: &Attribution,
) -> Verdict {
    let (Some(from), Some(to)) = (placements.get(&link.from), placements.get(&link.to)) else {
        return (
            Assessment::Unclassified,
            "One or both class roles are unresolved.",
        );
    };
    let verdict = judge(from, to, link.kind);
    let possible_call = !is_resolved(link, attribution);
    match (verdict.0, possible_call) {
        (Assessment::Conflicting, true) => (
            Assessment::Unclassified,
            "A possible runtime target alone does not establish this source dependency.",
        ),
        _ => verdict,
    }
}

pub(super) fn is_resolved(link: &Link, attribution: &Attribution) -> bool {
    link.kind != ConnectionKind::Call || attribution.resolutions.contains(&TargetResolution::Direct)
}

pub(super) fn resolved_dependencies(facts: &Evidence, operations: &Operations) -> BTreeSet<Link> {
    let mut resolved = facts
        .connections
        .iter()
        .filter(|(link, attribution)| is_resolved(link, attribution))
        .map(|(link, _)| link.clone())
        .collect::<BTreeSet<_>>();
    for (&id, operation) in &operations.operations {
        let targets = operation
            .called_types
            .iter()
            .chain(&operation.referenced_types)
            .chain(&operation.parameter_types)
            .chain(operation.return_type.iter())
            .chain(
                operations
                    .calls
                    .get(&id)
                    .into_iter()
                    .flatten()
                    .map(|target| &operations.operations[target].owner),
            );
        resolved.extend(
            targets
                .filter(|target| **target != operation.owner)
                .map(|target| Link {
                    from: operation.owner.clone(),
                    to: target.clone(),
                    kind: ConnectionKind::TypeDependency,
                }),
        );
    }
    resolved
}

pub(super) struct AutoEvidence<'a> {
    facts: &'a Evidence,
    operations: &'a Operations,
    resolved: BTreeSet<Link>,
}

impl<'a> AutoEvidence<'a> {
    pub(super) fn new(facts: &'a Evidence, operations: &'a Operations) -> Self {
        Self {
            facts,
            operations,
            resolved: resolved_dependencies(facts, operations),
        }
    }
}

fn auto_verdict(verdict: Verdict, resolved: bool, conflict: bool) -> Verdict {
    match (resolved, conflict, verdict.0) {
        (false, _, _) => (
            Assessment::Unclassified,
            "A possible runtime target cannot establish this architecture dependency.",
        ),
        (true, true, Assessment::Conflicting) => verdict,
        (true, true, _) => (
            Assessment::Conflicting,
            "The resolved dependency violates the style's boundary rule.",
        ),
        (true, false, Assessment::Conflicting) => (
            Assessment::Unclassified,
            "This dependency is permitted by the automatic recognition rule.",
        ),
        _ => verdict,
    }
}
