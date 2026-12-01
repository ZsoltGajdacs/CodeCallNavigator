//! Java state that spans native preparation attempts in a selected analysis job.
use super::{build, compiled, maven::MavenSources};
use crate::{
    analyzers::{AnalysisJob, CleanSnapshotCheckout},
    discovery::BuildTarget,
};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

#[derive(Default)]
pub(in crate::analyzers) struct TargetPreparation {
    preflight: Option<build::PreparedJava>,
    maven_sources: Option<MavenSources>,
}

impl TargetPreparation {
    pub(in crate::analyzers) fn require_newer_edits(&self, cancel: &AtomicBool) -> Result<()> {
        if let Some(sources) = &self.maven_sources {
            sources.require_newer_edits(cancel)?;
        }
        Ok(())
    }

    pub(in crate::analyzers) fn prepare(
        &mut self,
        target: &BuildTarget,
        job: &AnalysisJob<'_>,
    ) -> Result<()> {
        self.preflight = Some(build::prepare(target, job)?);
        Ok(())
    }

    pub(in crate::analyzers) fn preflight(&self) -> Option<&build::PreparedJava> {
        self.preflight.as_ref()
    }

    pub(in crate::analyzers) fn invalidate_preflight(&mut self) {
        self.preflight = None;
    }

    pub(in crate::analyzers) fn compile(
        &mut self,
        target: &BuildTarget,
        job: &AnalysisJob<'_>,
        checkout: Option<&CleanSnapshotCheckout>,
    ) -> Result<Option<compiled::CompiledJava>> {
        let Some(preflight) = self.preflight.take() else {
            return Ok(None);
        };
        let compiled = compiled::compile(target, job, preflight, checkout)?;
        if target.kind == "maven" {
            self.maven_sources = Some(compiled.maven_sources());
        }
        Ok(Some(compiled))
    }
}
