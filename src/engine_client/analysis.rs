//! Run an analysis and load the exact generation and outcome the engine published.
use super::{LocalFailureOrigin, QueryContext, Snapshot, exchange, require_running};
use crate::runtime::Runtime;
use anyhow::{Context, Result};
use codecallnavigator::{
    discovery::BuildTarget,
    protocol::{Event, Request, VERSION},
};
use std::{path::PathBuf, sync::atomic::AtomicBool};

#[derive(Clone)]
pub struct Analysis {
    pub project: PathBuf,
    pub targets: Vec<BuildTarget>,
}

pub fn analyze_snapshot(
    runtime: &Runtime,
    selection: Analysis,
    cancel: &AtomicBool,
    progress: &dyn Fn(String),
) -> Result<Snapshot> {
    let project = selection
        .project
        .canonicalize()
        .context("Cannot open analysis project")
        .map_err(|error| LocalFailureOrigin::Desktop.attribute(error))?;
    let mut context = QueryContext::for_project(runtime, project.clone());
    let request = Request::Analyze {
        version: VERSION,
        project: project.clone(),
        roots: Vec::new(),
        infer_linked_roots: true,
        failure_version: Some(context.client.analysis_failure_version(cancel)),
        expected_generation: None,
        targets: selection.targets,
        cargo: None,
    };
    let Event::Complete {
        roots,
        digest,
        metrics,
        engine_versions,
        retention,
        ..
    } = exchange(runtime, &request, cancel, progress)
        .map_err(|error| LocalFailureOrigin::EngineConnection.attribute(error))?
    else {
        return Err(
            LocalFailureOrigin::EngineConnection.attribute(anyhow::anyhow!(
                "Engine returned an unexpected result for analysis"
            )),
        );
    };
    require_running(cancel)?;
    codecallnavigator::metrics::absorb(&metrics)
        .map_err(|error| LocalFailureOrigin::EngineConnection.attribute(error))?;
    context.descriptor.roots = roots
        .into_iter()
        .filter(|(name, _)| name != "repo")
        .collect();
    context.descriptor.generation = Some(digest);
    let mut snapshot = context.snapshot_with_versions(cancel, Some(engine_versions))?;
    snapshot.retention = retention;
    Ok(snapshot)
}

#[cfg(test)]
pub(super) fn analyze(
    runtime: &Runtime,
    selection: Analysis,
    cancel: &AtomicBool,
    progress: &dyn Fn(String),
) -> Result<codecallnavigator::model::GraphData> {
    let snapshot = analyze_snapshot(runtime, selection, cancel, progress)?;
    Ok(snapshot.graph.data.to_graph_data())
}
