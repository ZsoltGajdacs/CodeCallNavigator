//! Analysis diagnostics and explicit recovery for the current build selection.
mod compiler;
use crate::{
    app::State,
    engine_client::{Analysis, AnalysisFailure, LocalFailureOrigin},
    freshness_workspace::Status,
};
use codecallnavigator::{
    discovery::{BuildIdentity, BuildTarget, CargoOptions},
    protocol::{
        AnalysisFailureCode, AnalysisPhase, FailureDetails, GraphRetention, TargetFailure,
        TypeScriptDiagnostics,
    },
    refresh::Phase,
};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    project: PathBuf,
    targets: Vec<(BuildIdentity, Option<CargoOptions>)>,
}

impl Selection {
    pub(crate) fn capture(project: &Path, targets: &[BuildTarget]) -> Self {
        let mut targets: Vec<_> = targets
            .iter()
            .map(|target| (target.identity(), target.cargo.clone()))
            .collect();
        targets.sort_unstable();
        Self {
            project: project.into(),
            targets,
        }
    }

    pub(crate) fn matches(&self, state: &State) -> bool {
        state
            .selected_analysis()
            .is_some_and(|selected| self == &Self::for_analysis(&selected))
    }

    pub(crate) fn for_analysis(analysis: &Analysis) -> Self {
        Self::capture(&analysis.project, &analysis.targets)
    }
}

pub(crate) struct FailedSelection {
    pub selection: Selection,
    pub error: AnalysisFailure,
}

#[derive(Default)]
pub(crate) struct Results {
    pub failure: Option<FailedSelection>,
    pub retention: Option<GraphRetention>,
}

#[derive(Default)]
struct Failure<'a> {
    diagnostic: &'a str,
    target: Option<&'a TargetFailure>,
    details: Option<&'a FailureDetails>,
    local_origin: Option<LocalFailureOrigin>,
}

pub(crate) struct Feedback<'a> {
    project: Option<&'a Path>,
    report: Failure<'a>,
    preserved_graph: bool,
}

impl<'a> Feedback<'a> {
    pub fn diagnostic(&self) -> &'a str {
        self.report.diagnostic
    }

    pub fn target(&self) -> Option<&'a TargetFailure> {
        self.report.target
    }

    pub fn summary(&self) -> String {
        let mut message = self.heading();
        if let Some(target) = self.report.target {
            let path = relative_path(&target.target.path, self.project).display();
            message.push_str(&format!(" for {path}"));
        }
        message.push('.');
        message.push_str(if self.preserved_graph {
            " Showing the last successful graph."
        } else {
            " No graph was created."
        });
        message
    }

    fn heading(&self) -> String {
        let label = match (self.report.details, self.report.local_origin) {
            (Some(FailureDetails::ProjectTypescript { .. }), _) => {
                "Project TypeScript check failed"
            }
            (Some(FailureDetails::AnalysisEngine), _) => "Analysis engine failed",
            (_, Some(origin)) => origin.label(),
            _ => {
                return self.report.target.map_or_else(
                    || "Analysis did not complete".into(),
                    |failure| {
                        let label = if failure.target.kind == "typescript"
                            && failure.phase == AnalysisPhase::Extraction
                        {
                            "TypeScript analysis"
                        } else {
                            phase_label(failure.phase)
                        };
                        format!("{label} failed")
                    },
                );
            }
        };
        label.into()
    }

    pub fn excerpt(&self) -> String {
        if let Some(diagnostics) = self.compiler_diagnostics() {
            return compiler::summary(diagnostics);
        }
        self.report
            .diagnostic
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| bounded(line.trim(), 240))
            .unwrap_or_default()
    }

    pub fn compiler_details(&self) -> Option<(String, Vec<String>)> {
        let diagnostics = self.compiler_diagnostics()?;
        Some((
            compiler::summary(diagnostics),
            compiler::examples(diagnostics, self.project),
        ))
    }

    fn compiler_diagnostics(&self) -> Option<&TypeScriptDiagnostics> {
        match self.report.details {
            Some(FailureDetails::ProjectTypescript { typescript }) => Some(typescript),
            _ => None,
        }
    }
}

fn relative_path<'a>(path: &'a Path, project: Option<&Path>) -> &'a Path {
    project
        .and_then(|root| path.strip_prefix(root).ok())
        .filter(|relative| !relative.as_os_str().is_empty())
        .unwrap_or(path)
}

pub(crate) fn phase_label(phase: AnalysisPhase) -> &'static str {
    match phase {
        AnalysisPhase::Preparation => "Preparation",
        AnalysisPhase::Compilation => "Compilation",
        AnalysisPhase::Extraction => "Analysis",
        AnalysisPhase::Validation => "Validation",
    }
}

pub(super) fn bounded(message: &str, limit: usize) -> String {
    let mut chars = message.chars();
    let mut excerpt: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        excerpt.push('…');
    }
    excerpt
}

pub(crate) fn retention_message(retention: &GraphRetention) -> String {
    match retention {
        GraphRetention::Verified { commit, .. } => {
            format!("Saved a verified snapshot for {commit}.")
        }
        GraphRetention::WorkingOnly { reason } => format!("Saved working graph only. {reason}"),
    }
}

pub(crate) struct Retry {
    pub target: BuildIdentity,
    pub label: &'static str,
}

impl State {
    pub(crate) fn feedback(&self) -> Option<Feedback<'_>> {
        let manual = self
            .analysis_feedback
            .failure
            .as_ref()
            .filter(|failure| failure.selection.matches(self));
        let report = if let Some(manual) = manual {
            let operational = manual.error.code == Some(AnalysisFailureCode::Failed);
            Failure {
                diagnostic: &manual.error.message,
                target: manual.error.target.as_ref().filter(|_| operational),
                details: manual.error.details.as_ref().filter(|_| operational),
                local_origin: manual.error.local_origin,
            }
        } else {
            self.automatic_failure_feedback()?
        };
        Some(Feedback {
            project: self.project_open.folder.as_deref().map(Path::new),
            report,
            preserved_graph: self.graph.is_some(),
        })
    }

    fn automatic_failure_feedback(&self) -> Option<Failure<'_>> {
        if !self.automatic_refresh_enabled() {
            return None;
        }
        if let Status::Failed(failure) = &self.freshness.status
            && failure.origin.is_some()
        {
            return Some(Failure {
                diagnostic: &failure.message,
                local_origin: failure.origin,
                ..Failure::default()
            });
        }
        let Phase::Failed {
            error,
            target,
            details,
            ..
        } = &self.freshness.automatic.activity.as_ref()?.phase
        else {
            return None;
        };
        let operational = error.code == AnalysisFailureCode::Failed.as_str();
        Some(Failure {
            diagnostic: &error.message,
            target: target.as_ref().filter(|_| operational),
            details: details.as_ref().filter(|_| operational),
            ..Failure::default()
        })
    }

    pub(crate) fn retry_analysis(&self) -> Option<Retry> {
        if self.analysis_job_busy() || self.jobs.discovery.is_pending() {
            return None;
        }
        if self.freshness.automatic.can_cancel() {
            return None;
        }
        self.runtime.as_ref()?;
        let target = &self.feedback()?.target()?.target;
        let selection = self.selected_analysis()?;
        let matching_manual = self
            .analysis_feedback
            .failure
            .as_ref()
            .is_some_and(|failure| failure.selection == Selection::for_analysis(&selection));
        if !matching_manual && !self.freshness.matches_selected_session(&selection) {
            return None;
        }
        let mut remaining = selection
            .targets
            .iter()
            .filter(|build| build.identity() != *target);
        let first = remaining.next()?;
        let label = if remaining.next().is_none() && first.language == "java" {
            "Analyze Java only"
        } else {
            "Retry without this build"
        };
        (selection
            .targets
            .iter()
            .filter(|build| build.identity() == *target)
            .count()
            == 1)
            .then(|| Retry {
                target: target.clone(),
                label,
            })
    }

    pub(crate) fn retry_without_build(&mut self, expected: &BuildIdentity) {
        if !self
            .retry_analysis()
            .is_some_and(|retry| retry.target == *expected)
        {
            return;
        }
        if let Some(index) = self
            .targets
            .iter()
            .position(|choice| choice.selected && choice.target.identity() == *expected)
        {
            self.close_overlay();
            self.toggle_build(index);
            self.analyze_selected();
        }
    }
}
