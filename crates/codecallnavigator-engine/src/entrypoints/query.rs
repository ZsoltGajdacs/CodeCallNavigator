//! Query lifecycle: load exactly one artifact generation, then dispatch shared semantics.
mod filesystem;
pub(super) mod freshness;
mod layers;
mod resources;
use codecallnavigator_core::{
    architecture::style,
    artifact::{self, Artifact, verification},
    graph::{Filter, GraphIndex},
    query::{self, Error, Request, Response},
};
use std::{
    io::{self, Read},
    sync::{Arc, OnceLock},
};

pub(super) struct Loaded {
    pub artifact: Artifact,
    captured: artifact::storage::Captured,
    flows: resources::Residency,
    graph: OnceLock<query::Result<GraphIndex>>,
    pub generation: String,
    pub freshness: serde_json::Value,
    pub effective_analysis: serde_json::Value,
    pub roots: Vec<(String, std::path::PathBuf)>,
    layers: std::sync::Mutex<Option<layers::Resolved>>,
    architecture_report: std::sync::Mutex<Option<CachedArchitecture>>,
}

struct CachedArchitecture {
    mode: style::Mode,
    filter: Filter,
    report: Arc<style::Report>,
}

pub(super) fn roots(request: &Request) -> query::Result<Vec<(String, std::path::PathBuf)>> {
    let project = request
        .project
        .canonicalize()
        .map_err(|e| Error::new("project_unavailable", e.to_string()))?;
    let mut roots = request
        .roots
        .iter()
        .map(|(name, path)| {
            if name == "repo" {
                return Err(Error::new(
                    "invalid_request",
                    "Root repo is reserved for project",
                ));
            }
            Ok((
                name.clone(),
                if path.is_absolute() {
                    path.clone()
                } else {
                    project.join(path)
                },
            ))
        })
        .collect::<query::Result<Vec<_>>>()?;
    roots.push(("repo".into(), project.clone()));
    artifact::validate_roots(&roots)
        .map_err(|e| Error::new("invalid_request", format!("{e:#}")))?;
    Ok(roots)
}

pub(super) fn load_captured(
    request: &Request,
    roots: Vec<(String, std::path::PathBuf)>,
    captured: artifact::storage::Captured,
    generation: String,
) -> query::Result<Loaded> {
    check_generation(request, &generation)?;
    let artifact = captured
        .structure()
        .map_err(|e| Error::new("invalid_graph", format!("{e:#}")))?;
    let effective_analysis = captured.analysis_metadata().clone();
    Ok(Loaded {
        artifact,
        captured,
        flows: Default::default(),
        graph: OnceLock::new(),
        generation,
        freshness: serde_json::Value::Null,
        effective_analysis,
        roots,
        layers: Default::default(),
        architecture_report: Default::default(),
    })
}

impl Loaded {
    pub(super) fn graph(&self) -> query::Result<&GraphIndex> {
        self.graph
            .get_or_init(|| {
                let mut data = self
                    .artifact
                    .hydrate(&self.roots)
                    .map_err(|error| Error::new("invalid_graph", format!("{error:#}")))?;
                data.engine_versions = self.artifact.graph["analysis"]["engine_versions"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                GraphIndex::new(Arc::new(data))
                    .map_err(|error| Error::new("invalid_graph", format!("{error:#}")))
            })
            .as_ref()
            .map_err(Clone::clone)
    }

    pub(super) fn matches_generation(
        &self,
        generation: &str,
        roots: &[(String, std::path::PathBuf)],
    ) -> bool {
        self.generation == generation && self.roots == roots
    }

    pub(super) fn refresh_freshness(&mut self) -> query::Result<()> {
        let report = verification::verify_artifact(&self.artifact, &self.generation, &self.roots)
            .map_err(|e| Error::new("verification_failed", format!("{e:#}")))?;
        self.freshness = freshness::summary(report)?;
        Ok(())
    }

    fn functional_core_roles(
        &self,
    ) -> query::Result<Option<(style::RoleDeclaration, &std::path::Path)>> {
        let Some(value) = self.artifact.graph["analysis"].get("functional_core") else {
            return Ok(None);
        };
        let roles = serde_json::from_value(value.clone()).map_err(|error| {
            Error::new("invalid_graph", format!("Functional core roles: {error}"))
        })?;
        let root = self
            .roots
            .iter()
            .find(|(name, _)| name == "repo")
            .ok_or_else(|| Error::new("invalid_graph", "Missing repository root"))?;
        Ok(Some((roles, root.1.as_path())))
    }

    fn architecture_report(
        &self,
        mode: style::Mode,
        filter: Option<&Filter>,
    ) -> query::Result<Arc<style::Report>> {
        let filter = Filter {
            include_tests: filter.is_some_and(|filter| filter.include_tests),
            include_generated: filter.is_some_and(|filter| filter.include_generated),
            include_unavailable: filter.is_some_and(|filter| filter.include_unavailable),
            ..Filter::default()
        };
        let mut cached = self
            .architecture_report
            .lock()
            .map_err(|error| Error::new("architecture_unavailable", error.to_string()))?;
        if let Some(previous) = cached
            .as_ref()
            .filter(|previous| previous.mode == mode && previous.filter == filter)
        {
            return Ok(Arc::clone(&previous.report));
        }
        let sources = selected_source_count(&self.artifact.graph["analysis"]["selection"]);
        let declarations = self.functional_core_roles()?;
        let report = Arc::new(style::evaluate_saved(
            self.graph()?,
            mode,
            &filter,
            style::SavedAnalysis {
                selected_sources: sources,
                functional_core: declarations.as_ref().map(|(roles, root)| (roles, *root)),
            },
        ));
        *cached = Some(CachedArchitecture {
            mode,
            filter,
            report: Arc::clone(&report),
        });
        Ok(report)
    }
}

pub(super) fn validate(request: &Request) -> query::Result<()> {
    if request.version != query::VERSION {
        return Err(Error::new(
            "unsupported_version",
            "Unsupported query contract version",
        ));
    }
    if let query::Query::Freshness {
        observation_version,
    } = request.query
        && observation_version != codecallnavigator_core::freshness::VERSION
    {
        return Err(Error::new(
            "unsupported_freshness_version",
            "Unsupported freshness observation version",
        ));
    }
    super::flow_expansion::validate(request)?;
    if matches!(request.query, query::Query::FlowResources { .. })
        && request.expected_generation.is_none()
    {
        return Err(Error::new(
            "invalid_request",
            "Flow resource operations require expected_generation",
        ));
    }
    if matches!(
        request.query,
        query::Query::RenderSelection { .. }
            | query::Query::Inspect { .. }
            | query::Query::EntryPoints { .. }
            | query::Query::InvocationBoundaries { .. }
            | query::Query::ArchitectureBoundaries { .. }
    ) && request.expected_generation.is_none()
    {
        return Err(Error::new(
            "invalid_request",
            "Render, inspector, entry-point and boundary queries require expected_generation",
        ));
    }
    Ok(())
}

pub(super) fn check_generation(request: &Request, generation: &str) -> query::Result<()> {
    validate(request)?;
    if request
        .expected_generation
        .as_deref()
        .is_some_and(|expected| expected != generation)
    {
        return Err(Error::new(
            "generation_mismatch",
            "The saved graph changed; reload before combining results",
        ));
    }
    Ok(())
}

fn selected_source_count(value: &serde_json::Value) -> Option<usize> {
    use artifact::selection::{Selection, VERSION};
    let selection: Selection = serde_json::from_value(value.clone()).ok()?;
    (selection.version == VERSION && selection.complete).then_some(selection.targets.len())
}

pub(super) fn respond(loaded: &Loaded, request: &Request) -> Response {
    let result = check_generation(request, &loaded.generation).and_then(|()| {
        if super::cancellation::CANCELLED.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Error::new("cancelled", "Query cancelled"));
        }
        match &request.query {
            query::Query::LiveSource { path } => filesystem::source_file(&loaded.roots, path),
            query::Query::Architecture {
                selection,
                configuration_root,
            } => layers::architecture(loaded, *selection, configuration_root.as_deref()),
            query::Query::ArchitectureBoundaries {
                mode,
                selection,
                filter,
            } => {
                let report = loaded.architecture_report(*mode, filter.as_ref())?;
                query::architecture_boundary_result(&report, selection)
            }
            query::Query::Source {
                symbol,
                origin: query::SourceOrigin::Live,
            } => filesystem::source(loaded, symbol),
            query::Query::Explorer {
                path,
                offset,
                limit,
            } => filesystem::directory(&loaded.roots, path, *offset, *limit),
            query::Query::Status => {
                let mut status = query::execute(loaded.graph()?, &request.query)?;
                if !loaded.effective_analysis.is_null() {
                    status["effective_analysis"] = loaded.effective_analysis.clone();
                }
                Ok(status)
            }
            query => query::execute(loaded.graph()?, query),
        }
    });
    envelope(Some(loaded), result)
}

/// Live directory navigation is available before a graph has been published.
/// An explicitly generation-bound request still follows the normal graph path.
pub(super) fn live_response(request: &Request) -> Option<Response> {
    if request.expected_generation.is_some() {
        return None;
    }
    if !matches!(
        request.query,
        query::Query::Explorer { .. } | query::Query::LiveSource { .. }
    ) {
        return None;
    }
    let result = check_generation(request, "").and_then(|()| {
        let roots = roots(request)?;
        match &request.query {
            query::Query::Explorer {
                path,
                offset,
                limit,
            } => filesystem::directory(&roots, path, *offset, *limit),
            query::Query::LiveSource { path } => filesystem::source_file(&roots, path),
            _ => unreachable!("only independent live operations reach this branch"),
        }
    });
    Some(envelope(None, result))
}

pub(super) fn envelope(
    loaded: Option<&Loaded>,
    result: query::Result<serde_json::Value>,
) -> Response {
    let (result, error) = match result {
        Ok(value) => (Some(value), None),
        Err(error) => (None, Some(error)),
    };
    Response {
        version: query::VERSION,
        generation: loaded.map(|l| l.generation.clone()),
        freshness: loaded.map(|l| l.freshness.clone()),
        result,
        error,
    }
}

pub fn run() -> anyhow::Result<i32> {
    let response = (|| {
        let mut bytes = Vec::new();
        io::stdin()
            .take(4 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| Error::new("invalid_request", e.to_string()))?;
        if bytes.len() > 4 * 1024 * 1024 {
            return Err(Error::new("invalid_request", "Query request exceeds 4 MiB"));
        }
        let request: Request = serde_json::from_slice(&bytes)
            .map_err(|e| Error::new("invalid_request", e.to_string()))?;
        validate(&request)?;
        Ok(super::query_executor::Executor::default().respond(&request))
    })()
    .unwrap_or_else(|error| envelope(None, Err(error)));
    let status = if response.error.is_some() { 2 } else { 0 };
    println!("{}", serde_json::to_string(&response)?);
    Ok(status)
}
