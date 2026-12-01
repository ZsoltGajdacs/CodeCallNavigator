//! Cargo worker lifecycle, consumed-source validation, and build evidence.
use super::{
    AnalysisJob, AnalyzerRuntime, cargo_tool_command,
    evidence::{AnalyzerDescriptor, EvidenceInput, EvidenceRole},
    process::run_process,
};
use crate::{
    discovery::BuildTarget,
    fingerprint::{self, InputsChanged},
    model::{FileFingerprint, GraphData},
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

pub(super) const VERSION: u32 = 1;
const WORKER: &str = "codecallnavigator-rust-analyzer";
const CHANGED: &str = "Cargo inputs changed during Rust analysis.";

#[derive(Deserialize)]
struct WorkerResult {
    version: u32,
    graph: GraphData,
    inputs: Vec<FileFingerprint>,
    watch_dirs: BTreeSet<PathBuf>,
    source_hashes: Vec<(String, String)>,
    toolchain: String,
    target_cfg: Vec<String>,
    attribution_limit: Option<String>,
}

pub(super) struct PreparedRust {
    graph: Option<GraphData>,
    inputs: Vec<FileFingerprint>,
    watches: Vec<FileFingerprint>,
    toolchain: String,
    pub(super) attribution_limit: Option<String>,
}

pub(super) fn worker(runtime: &AnalyzerRuntime) -> Option<PathBuf> {
    let candidates = [
        runtime.bundle_root.join("analyzers/rust").join(WORKER),
        runtime.bundle_root.join("target/release").join(WORKER),
    ];
    std::env::var_os("CODECALLNAVIGATOR_RUST_WORKER")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .or_else(|| candidates.into_iter().find(|path| path.is_file()))
}

pub fn available() -> bool {
    AnalyzerRuntime::discover()
        .ok()
        .and_then(|runtime| worker(&runtime))
        .is_some()
}

pub(super) fn prepare(
    target: &BuildTarget,
    context: &AnalysisJob<'_>,
    locked: bool,
) -> Result<PreparedRust> {
    let project = target
        .path
        .parent()
        .context("Cargo manifest has no parent directory")?;
    let mut config_inputs = configuration_inputs(project);
    config_inputs.insert(target.path.clone());
    let before = fingerprint::capture_excluding(config_inputs.iter().cloned(), &[])?;
    let response = run_worker(target, context, project, locked)?;
    fingerprint::require_unchanged_cancellable(&before, CHANGED, context.cancel)?;
    let observed: BTreeSet<_> = response
        .inputs
        .iter()
        .map(|input| Path::new(&input.path))
        .collect();
    let paths = config_inputs
        .into_iter()
        .chain(
            response
                .source_hashes
                .iter()
                .map(|(path, _)| PathBuf::from(path)),
        )
        .filter(|path| !observed.contains(path.as_path()));
    let mut inputs = fingerprint::capture_excluding(paths, &[])?;
    fingerprint::require_unchanged_cancellable(&response.inputs, CHANGED, context.cancel)?;
    inputs.extend(response.inputs);
    validate_source_hashes(&inputs, &response.source_hashes)?;
    if locked {
        ensure!(
            inputs.iter().any(|input| !input.missing
                && Path::new(&input.path)
                    .file_name()
                    .is_some_and(|name| name == "Cargo.lock")),
            "A Rust snapshot requires a committed Cargo.lock",
        );
    }
    let watches = fingerprint::capture_excluding(response.watch_dirs, &[])?;
    let mut graph = response.graph;
    graph
        .fingerprints
        .extend(inputs.iter().chain(&watches).cloned());
    graph.engine_versions =
        serde_json::json!({"rust-analyzer":"0.0.358","rustc":response.toolchain,"rust_target_cfg":response.target_cfg}).to_string();
    Ok(PreparedRust {
        graph: Some(graph),
        inputs,
        watches,
        toolchain: response.toolchain,
        attribution_limit: response.attribution_limit,
    })
}

fn run_worker(
    target: &BuildTarget,
    context: &AnalysisJob<'_>,
    project: &Path,
    locked: bool,
) -> Result<WorkerResult> {
    let executable = worker(context.runtime).context(
        "Rust analyzer worker is missing. Install matching CodeCallNavigator analyzer resources.",
    )?;
    let options = target.cargo.clone().unwrap_or_default();
    let request = context.path.join("rust-request.json");
    fs::write(
        &request,
        serde_json::to_vec(&serde_json::json!({
            "version": VERSION, "manifest": target.path, "features": options.features,
            "no_default_features": options.no_default_features, "target_triple": options.target_triple,
            "locked": locked,
        }))?,
    )?;
    (context.progress)(format!("Analyzing Cargo source {}", target.label));
    let output = run_process(
        cargo_tool_command(executable)
            .current_dir(project)
            .arg(request),
        context.path,
        "rust-analyzer",
        context.cancel,
    )?;
    let response: WorkerResult = serde_json::from_reader(fs::File::open(output)?)
        .context("Cannot read Rust analyzer output")?;
    ensure!(
        response.version == VERSION,
        "Rust analyzer worker version mismatch"
    );
    response.graph.validate()?;
    Ok(response)
}

fn configuration_inputs(project: &Path) -> BTreeSet<PathBuf> {
    project
        .ancestors()
        .flat_map(|directory| {
            [
                ".cargo/config",
                ".cargo/config.toml",
                "rust-toolchain",
                "rust-toolchain.toml",
            ]
            .map(|name| directory.join(name))
        })
        .filter(|path| path.is_file() || path.starts_with(project))
        .collect()
}

fn validate_source_hashes(inputs: &[FileFingerprint], consumed: &[(String, String)]) -> Result<()> {
    let hashes: HashMap<&str, &str> = inputs
        .iter()
        .filter(|input| !input.missing)
        .map(|input| (input.path.as_str(), input.hash.as_str()))
        .collect();
    for (path, hash) in consumed {
        if hashes.get(path.as_str()) != Some(&hash.as_str()) {
            return Err(
                InputsChanged::new(CHANGED, path, "Rust analyzer source content changed").into(),
            );
        }
    }
    Ok(())
}

impl PreparedRust {
    pub(super) fn verify(&self, cancel: &AtomicBool) -> Result<()> {
        fingerprint::require_unchanged_cancellable(&self.inputs, CHANGED, cancel)?;
        fingerprint::require_unchanged_cancellable(&self.watches, CHANGED, cancel)
    }

    pub(super) fn take_graph(&mut self) -> Result<GraphData> {
        self.graph
            .take()
            .context("Rust graph has already been extracted")
    }

    pub(super) fn evidence(&self) -> Vec<EvidenceInput> {
        self.inputs
            .iter()
            .cloned()
            .map(|input| {
                let role = if Path::new(&input.path)
                    .file_name()
                    .is_some_and(|file| file == "Cargo.lock")
                {
                    EvidenceRole::Dependency
                } else {
                    EvidenceRole::Revision
                };
                EvidenceInput::new(input, role)
            })
            .chain(
                self.watches
                    .iter()
                    .cloned()
                    .map(|input| EvidenceInput::new(input, EvidenceRole::Watch)),
            )
            .collect()
    }

    pub(super) fn descriptor(&self) -> AnalyzerDescriptor {
        AnalyzerDescriptor {
            backend: "rust-analyzer",
            version: format!("0.0.358 / rustc {}", self.toolchain),
            mode: "cargo",
        }
    }
}
