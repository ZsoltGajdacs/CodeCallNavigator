use crate::{FACTS_VERSION, Request, VERSION, extract};
use anyhow::{Context, Result, ensure};
use codecallnavigator_core::{
    fingerprint,
    model::{FileFingerprint, GraphData},
};
use ra_ap_ide_db::base_db::SourceDatabase;
use ra_ap_load_cargo::{LoadCargoConfig, ProcMacroServerChoice};
use ra_ap_project_model::{
    CargoConfig, CargoFeatures, CargoWorkspace, PackageData, ProjectManifest, ProjectWorkspace,
    ProjectWorkspaceKind, RustLibSource, TargetData, TargetDirectoryConfig, TargetKind,
};
use ra_ap_vfs::AbsPathBuf;
use serde::Serialize;
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub(crate) struct Owner {
    pub package: String,
    pub target: String,
    pub kind: TargetKind,
}

#[derive(Serialize)]
pub(crate) struct ResultData {
    version: u32,
    pub graph: GraphData,
    pub inputs: Vec<FileFingerprint>,
    pub watch_dirs: BTreeSet<PathBuf>,
    pub source_hashes: Vec<(String, String)>,
    pub toolchain: String,
    pub target_cfg: Vec<String>,
    pub attribution_limit: Option<String>,
}

// Both protocols use the same Cargo resolution, HIR and VFS observations.
// Only v1 asks this worker to apply presentation and cfg overlay policy.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum Response {
    Legacy(ResultData),
    Facts {
        version: u32,
        production: GraphData,
        tests: Option<Box<GraphData>>,
        toolchain: String,
        target_cfg: Vec<String>,
        inputs: Vec<FileFingerprint>,
        watch_dirs: BTreeSet<PathBuf>,
        source_hashes: Vec<(String, String)>,
        has_build_scripts: bool,
        has_proc_macros: bool,
        proc_macro_unavailable: bool,
    },
}

struct Contexts {
    production: ResultData,
    tests: Option<GraphData>,
    proc_macro_unavailable: bool,
}

pub(crate) fn analyze(request: Request) -> Result<Response> {
    let config = cargo_config(&request);
    let progress = |message: String| eprintln!("{message}");
    let (mut workspace, inputs, observed) = prepare_workspace(&request, &config, &progress)?;
    let scripts = workspace.run_build_scripts(&config, &progress)?;
    ensure!(
        scripts.error().is_none(),
        "Cargo preparation failed: {:?}",
        scripts.error()
    );
    workspace.set_build_scripts(scripts);
    fingerprint::require_unchanged(&observed, CARGO_INPUTS_CHANGED)?;
    let toolchain = workspace
        .toolchain
        .as_ref()
        .map(ToString::to_string)
        .context("Cannot identify the project Rust toolchain")?;
    let mut target_cfg = workspace
        .rustc_cfg
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    target_cfg.sort();
    let Contexts {
        production: mut result,
        mut tests,
        proc_macro_unavailable,
    } = extract_workspace(workspace, &inputs, &request.manifest, &config)?;
    if request.version == VERSION {
        publish_legacy(&mut result.graph, tests.take(), proc_macro_unavailable)?;
    }
    fingerprint::require_unchanged(&observed, CARGO_INPUTS_CHANGED)?;
    result.watch_dirs.extend(inputs.watch_dirs);
    if request.version == FACTS_VERSION {
        return Ok(Response::Facts {
            version: FACTS_VERSION,
            production: result.graph,
            tests: tests.map(Box::new),
            toolchain,
            target_cfg,
            inputs: observed,
            watch_dirs: result.watch_dirs,
            source_hashes: result.source_hashes,
            has_build_scripts: inputs.has_build_scripts,
            has_proc_macros: inputs.has_proc_macros,
            proc_macro_unavailable,
        });
    }
    result.inputs = observed;
    result.toolchain = toolchain;
    result.target_cfg = target_cfg;
    if inputs.has_build_scripts || inputs.has_proc_macros {
        result.attribution_limit =
            Some("Cargo build-script or procedural-macro inputs cannot be fully attributed".into());
    }
    Ok(Response::Legacy(result))
}

fn publish_legacy(
    graph: &mut GraphData,
    tests: Option<GraphData>,
    proc_macro_unavailable: bool,
) -> Result<()> {
    extract::publish_routes(graph);
    if proc_macro_unavailable {
        graph
            .diagnostics
            .push("Rust procedural macro expansion is unavailable for this toolchain".into());
    }
    if let Some(tests) = tests {
        extract::supplement_tests(graph, tests);
    }
    graph.validate()
}

fn extract_workspace(
    mut workspace: ProjectWorkspace,
    inputs: &CargoInputs,
    manifest: &Path,
    config: &CargoConfig,
) -> Result<Contexts> {
    let options = LoadCargoConfig {
        load_out_dirs_from_check: true,
        with_proc_macro_server: ProcMacroServerChoice::Sysroot,
        prefill_caches: false,
        num_worker_threads: std::thread::available_parallelism()
            .map_or(1, |count| (count.get() / 2).max(1)),
        proc_macro_processes: 1,
    };
    let (db, vfs, proc_macros) =
        ra_ap_load_cargo::load_workspace(workspace.clone(), &config.extra_env, &options)?;
    let mut result = extract::graph(&db, &vfs, manifest, &inputs.owners)?;
    let proc_macro_unavailable = inputs.has_proc_macros && proc_macros.is_none();
    extract::observe_sources(&db, &vfs, &inputs.local_roots, &mut result);
    let uses_test_cfg = uses_test_cfg(&db, &vfs, &inputs.local_roots);
    drop((db, vfs, proc_macros));
    let tests = if uses_test_cfg {
        workspace.set_test = true;
        let (db, vfs, _proc_macros) =
            ra_ap_load_cargo::load_workspace(workspace, &config.extra_env, &options)?;
        let tests = extract::graph(&db, &vfs, manifest, &inputs.owners)?;
        merge_test_hashes(&mut result, tests.source_hashes)?;
        Some(tests.graph)
    } else {
        None
    };
    Ok(Contexts {
        production: result,
        tests,
        proc_macro_unavailable,
    })
}

fn merge_test_hashes(result: &mut ResultData, tests: Vec<(String, String)>) -> Result<()> {
    let mut hashes: std::collections::BTreeMap<_, _> = std::mem::take(&mut result.source_hashes)
        .into_iter()
        .collect();
    for (file, hash) in tests {
        ensure!(
            hashes.get(&file).is_none_or(|previous| previous == &hash),
            "Rust source changed between cfg contexts: {file}"
        );
        hashes.insert(file, hash);
    }
    result.source_hashes = hashes.into_iter().collect();
    Ok(())
}

const CARGO_INPUTS_CHANGED: &str = "Cargo metadata inputs changed during Rust analysis.";

fn prepare_workspace(
    request: &Request,
    config: &CargoConfig,
    progress: &(dyn Fn(String) + Sync),
) -> Result<(ProjectWorkspace, CargoInputs, Vec<FileFingerprint>)> {
    let path = AbsPathBuf::assert_utf8(request.manifest.clone());
    let manifest = ProjectManifest::discover_single(&path)?;
    // The first resolution establishes membership and allows Cargo to update its
    // lockfile. The second resolution consumes the fingerprinted configuration.
    let initial = ProjectWorkspace::load(manifest.clone(), config, progress)?;
    let discovered = CargoInputs::capture(cargo_workspace(&initial)?, &request.manifest);
    drop(initial);
    let observed = fingerprint::capture_excluding(discovered.manifests.iter().cloned(), &[])?;
    let workspace = ProjectWorkspace::load(manifest, config, progress)?;
    let inputs = CargoInputs::capture(cargo_workspace(&workspace)?, &request.manifest);
    ensure!(
        inputs.manifests == discovered.manifests,
        "{CARGO_INPUTS_CHANGED} Cargo package membership changed."
    );
    fingerprint::require_unchanged(&observed, CARGO_INPUTS_CHANGED)?;
    Ok((workspace, inputs, observed))
}

fn cargo_workspace(workspace: &ProjectWorkspace) -> Result<&CargoWorkspace> {
    let ProjectWorkspaceKind::Cargo { cargo, error, .. } = &workspace.kind else {
        anyhow::bail!("Expected a Cargo project");
    };
    ensure!(
        error.is_none(),
        "Cargo dependency resolution failed: {error:?}"
    );
    Ok(cargo)
}

fn uses_test_cfg(
    db: &ra_ap_ide_db::RootDatabase,
    vfs: &ra_ap_vfs::Vfs,
    roots: &BTreeSet<PathBuf>,
) -> bool {
    vfs.iter().any(|(file, _)| {
        let Some(path) = local_path(vfs, file) else {
            return false;
        };
        if !path.extension().is_some_and(|extension| extension == "rs")
            || !roots.iter().any(|root| path.starts_with(root))
        {
            return false;
        }
        let source = db.file_text(file).text(db);
        source.contains("cfg") && source.contains("test")
    })
}

fn cargo_config(request: &Request) -> CargoConfig {
    let locked: Vec<String> = request
        .locked
        .then(|| "--locked".to_owned())
        .into_iter()
        .collect();
    CargoConfig {
        features: CargoFeatures::Selected {
            features: request.features.clone(),
            no_default_features: request.no_default_features,
        },
        target: request.target_triple.clone(),
        sysroot: Some(RustLibSource::Discover),
        all_targets: true,
        target_dir_config: TargetDirectoryConfig::UseSubdirectory,
        metadata_extra_args: locked.clone(),
        extra_args: locked,
        ..CargoConfig::default()
    }
}

#[derive(Default)]
struct CargoInputs {
    owners: HashMap<PathBuf, Vec<Owner>>,
    manifests: BTreeSet<PathBuf>,
    watch_dirs: BTreeSet<PathBuf>,
    local_roots: BTreeSet<PathBuf>,
    has_build_scripts: bool,
    has_proc_macros: bool,
}

impl CargoInputs {
    fn capture(cargo: &CargoWorkspace, selected: &Path) -> Self {
        let root: &Path = cargo.workspace_root().as_ref();
        let workspace_manifest = root.join("Cargo.toml");
        let full_workspace = workspace_manifest == selected;
        let mut result = Self {
            manifests: BTreeSet::from([
                selected.to_path_buf(),
                workspace_manifest,
                root.join("Cargo.lock"),
            ]),
            ..Self::default()
        };
        for package in cargo.packages().map(|index| &cargo[index]) {
            let manifest: &Path = package.manifest.as_ref();
            let selected_member = package.is_member && (full_workspace || manifest == selected);
            result.capture_package(cargo, package, selected_member);
        }
        result
    }

    fn capture_package(&mut self, cargo: &CargoWorkspace, package: &PackageData, selected: bool) {
        if package.is_local {
            self.local_package(package.manifest.as_ref());
        }
        for target in package.targets.iter().map(|&index| &cargo[index]) {
            self.has_build_scripts |= target.kind == TargetKind::BuildScript;
            self.has_proc_macros |= target.kind.is_proc_macro();
            if selected && target_enabled(package, target) {
                self.owners
                    .entry(AsRef::<Path>::as_ref(&target.root).to_path_buf())
                    .or_default()
                    .push(Owner {
                        package: package.name.clone(),
                        target: target.name.clone(),
                        kind: target.kind,
                    });
            }
        }
    }

    fn local_package(&mut self, manifest: &Path) {
        self.manifests.insert(manifest.to_path_buf());
        if let Some(root) = manifest.parent() {
            self.local_roots.insert(root.to_path_buf());
            self.watch_dirs.insert(root.join("src"));
            for directory in ["src/bin", "tests", "examples", "benches"].map(|name| root.join(name))
            {
                self.watch_dirs
                    .extend(implicit_target_directories(&directory));
                self.watch_dirs.insert(directory);
            }
        }
    }
}

fn target_enabled(package: &PackageData, target: &TargetData) -> bool {
    target
        .required_features
        .iter()
        .all(|feature| package.active_features.contains(feature))
}

fn implicit_target_directories(directory: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
}

impl ResultData {
    pub(crate) fn new(graph: GraphData, source_hashes: Vec<(String, String)>) -> Self {
        Self {
            version: VERSION,
            graph,
            inputs: Vec::new(),
            watch_dirs: BTreeSet::new(),
            source_hashes,
            toolchain: String::new(),
            target_cfg: Vec::new(),
            attribution_limit: None,
        }
    }
}

pub(crate) fn target_key(owner: &Owner) -> String {
    let kind = match owner.kind {
        TargetKind::Bin => "bin",
        TargetKind::Lib { .. } => "lib",
        TargetKind::Example => "example",
        TargetKind::Test => "test",
        TargetKind::Bench => "bench",
        TargetKind::BuildScript => "build",
        TargetKind::Other => "other",
    };
    format!("{kind}:{}", owner.target)
}

pub(crate) fn local_path(vfs: &ra_ap_vfs::Vfs, file: ra_ap_vfs::FileId) -> Option<&Path> {
    Some(vfs.file_path(file).as_path()?.as_ref())
}
