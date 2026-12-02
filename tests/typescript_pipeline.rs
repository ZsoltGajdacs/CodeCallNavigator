//! Compiler-backed acceptance. No dependency installation or project build is performed.
//! Set CODECALLNAVIGATOR_TEST_TYPESCRIPT_ROOT to an installed TypeScript 5.9.x or 6.0.x package.
use codecallnavigator_engine::{
    analyzers::{AnalyzerRuntime, PreparedAnalysis, analyze},
    discovery::{BuildTarget, target_from_file},
    fingerprint,
    metrics::{Metrics, Report},
    model::GraphData,
    store::SqliteStore,
};
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

fn fixture() -> tempfile::TempDir {
    let temporary = tempfile::Builder::new()
        .prefix("CodeCallNavigator TypeScript acceptance ")
        .tempdir()
        .unwrap();
    let engine = std::env::var_os("CODECALLNAVIGATOR_TEST_TYPESCRIPT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/typescript-corpus/node_modules/typescript")
        })
        .canonicalize()
        .expect(
            "Set CODECALLNAVIGATOR_TEST_TYPESCRIPT_ROOT to installed TypeScript 5.9.x or 6.0.x",
        );
    fs::create_dir(temporary.path().join("node_modules")).unwrap();
    symlink(engine, temporary.path().join("node_modules/typescript")).unwrap();
    write(
        temporary.path(),
        "tsconfig.json",
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","module":"NodeNext","moduleResolution":"NodeNext","skipLibCheck":true},"include":["src/**/*.ts"]}"#,
    );
    temporary
}

fn write(root: &Path, name: &str, contents: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn target(root: &Path, name: &str) -> BuildTarget {
    target_from_file(&root.join(name)).unwrap()
}

fn run(targets: Vec<BuildTarget>) -> anyhow::Result<GraphData> {
    analyze(
        targets,
        &AnalyzerRuntime::discover()?,
        &AtomicBool::new(false),
        &|_| {},
    )
}

fn has_edge(graph: &GraphData, from: &str, to: &str) -> bool {
    graph.edges.iter().any(|edge| {
        graph.nodes[edge.from as usize].label == from && graph.nodes[edge.to as usize].label == to
    })
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn real_compiler_keeps_callback_calls_on_the_callback_and_roundtrips_provenance() {
    let fixture = fixture();
    write(
        fixture.path(),
        "src/main.ts",
        "export function leaf() { return 1; }\nexport function start() { const work = () => leaf(); return work(); }\nexport function disconnected() { return 2; }\n",
    );
    let graph = run(vec![target(fixture.path(), "tsconfig.json")]).unwrap();
    for (from, to, expected) in [
        ("start", "work", true),
        ("work", "leaf", true),
        ("start", "leaf", false),
    ] {
        assert_eq!(has_edge(&graph, from, to), expected, "{from} -> {to}");
    }
    assert!(graph.nodes.iter().any(|node| node.label == "disconnected"));
    assert!(graph.edges.iter().all(|edge| !edge.provenance.is_empty()
        && edge.classification().kind == codecallnavigator::model::RelationshipKind::Call));
    let compiler: serde_json::Value = serde_json::from_slice(
        &fs::read(fixture.path().join("node_modules/typescript/package.json")).unwrap(),
    )
    .unwrap();
    assert!(
        graph
            .engine_versions
            .contains(compiler["version"].as_str().unwrap())
    );
    let facts = graph.architecture.as_ref().unwrap();
    let source = facts
        .files
        .iter()
        .find(|file| file.file.ends_with("/src/main.ts"))
        .unwrap();
    assert_eq!(source.build, graph.nodes[0].build);
    assert!(source.content.contains("export function leaf()"));

    let cache = tempfile::tempdir().unwrap();
    let store = SqliteStore::open(cache.path()).unwrap();
    store.publish(&graph, &AtomicBool::new(false)).unwrap();
    let loaded = store.load_active().unwrap().unwrap();
    assert_eq!(loaded.edges.len(), graph.edges.len());
    assert_eq!(loaded.edges[0].provenance, graph.edges[0].provenance);
    assert_eq!(
        (loaded.entry_points, loaded.architecture),
        (graph.entry_points, graph.architecture)
    );
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn source_project_references_need_no_outputs_and_duplicate_selections_share_symbols() {
    let fixture = fixture();
    write(
        fixture.path(),
        "tsconfig.json",
        r#"{"files":[],"references":[{"path":"lib"},{"path":"app"}]}"#,
    );
    write(
        fixture.path(),
        "lib/tsconfig.json",
        r#"{"compilerOptions":{"composite":true,"strict":true,"target":"ES2022","module":"NodeNext","outDir":"../output/lib"},"include":["*.ts"]}"#,
    );
    write(
        fixture.path(),
        "lib/service.ts",
        "export function service() { return 42; }\n",
    );
    write(
        fixture.path(),
        "app/tsconfig.json",
        r#"{"compilerOptions":{"composite":true,"strict":true,"target":"ES2022","module":"NodeNext","outDir":"../output/app"},"references":[{"path":"../lib"}],"include":["*.ts"]}"#,
    );
    write(
        fixture.path(),
        "app/main.ts",
        "import { service } from '../lib/service'; export function main() { return service(); }\n",
    );
    let root = target(fixture.path(), "tsconfig.json");
    let selected = vec![root.clone()];
    let mut session =
        PreparedAnalysis::new(selected.clone(), AnalyzerRuntime::discover().unwrap()).unwrap();
    let (graph, _) = measured_prepared_graph(&mut session);
    assert!(has_edge(&graph, "main", "service"));
    assert!(
        !fixture.path().join("output").exists(),
        "analysis emitted files"
    );
    let combined = run(vec![root, target(fixture.path(), "lib/tsconfig.json")]).unwrap();
    assert_eq!(combined.nodes.len(), graph.nodes.len());
    assert_eq!(combined.edges.len(), graph.edges.len());
    assert_eq!(
        combined
            .nodes
            .iter()
            .map(|node| &node.id)
            .collect::<HashSet<_>>()
            .len(),
        combined.nodes.len()
    );
    change_project_reference(fixture.path());
    let (updated, warm) = measured_prepared_graph(&mut session);
    assert_eq!(counter(&warm, "worker_processes"), 0);
    assert!(has_edge(&updated, "main", "replacement"));
    assert!(updated.nodes.iter().all(|node| node.label != "service"));
    session.shutdown().unwrap();
    assert_complete_cold_equivalence(&updated, selected);
    assert!(!fixture.path().join("output").exists());
}

fn change_project_reference(root: &Path) {
    fs::rename(root.join("lib"), root.join("replacement")).unwrap();
    write(
        root,
        "replacement/service.ts",
        "export function replacement() { return 'new reference'; }",
    );
    write(
        root,
        "tsconfig.json",
        r#"{"files":[],"references":[{"path":"replacement"},{"path":"app"}]}"#,
    );
    write(
        root,
        "app/tsconfig.json",
        r#"{"compilerOptions":{"composite":true,"strict":true,"target":"ES2022","module":"NodeNext","outDir":"../output/app"},"references":[{"path":"../replacement"}],"include":["*.ts"]}"#,
    );
    write(
        root,
        "app/main.ts",
        "import { replacement } from '../replacement/service'; export function main() { return replacement(); }",
    );
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn overlapping_configs_are_rejected_before_graph_publication() {
    let fixture = fixture();
    write(
        fixture.path(),
        "src/main.ts",
        "export function main() { return 1; }\n",
    );
    fs::copy(
        fixture.path().join("tsconfig.json"),
        fixture.path().join("tsconfig.other.json"),
    )
    .unwrap();
    let error = run(vec![
        target(fixture.path(), "tsconfig.json"),
        target(fixture.path(), "tsconfig.other.json"),
    ])
    .unwrap_err();
    assert!(
        format!("{error:#}").to_lowercase().contains("overlap"),
        "{error:#}"
    );
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn type_errors_and_cancellation_preserve_the_previous_generation() {
    let fixture = fixture();
    write(
        fixture.path(),
        "tsconfig.json",
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","module":"NodeNext","types":[]},"include":["src/**/*.ts"]}"#,
    );
    write(
        fixture.path(),
        "src/main.ts",
        "export function main(): number { return 1; }\n",
    );
    let build = target(fixture.path(), "tsconfig.json");
    let cache = tempfile::tempdir().unwrap();
    let cli = || {
        std::process::Command::new(env!("CARGO_BIN_EXE_codecallnavigator"))
            .arg("analyze")
            .arg(&build.path)
            .env("CODECALLNAVIGATOR_DATA_DIR", cache.path())
            .output()
            .unwrap()
    };
    let success = cli();
    assert!(
        success.status.success(),
        "{}",
        String::from_utf8_lossy(&success.stderr)
    );
    let store = SqliteStore::open(cache.path()).unwrap();
    let published = published_cli_graph(fixture.path(), &store);
    write(
        fixture.path(),
        "src/main.ts",
        "import 'broken-dependency';\nexport function main(): number { return 'wrong'; }\n",
    );
    write(
        fixture.path(),
        "node_modules/broken-dependency/index.d.ts",
        "export declare const bad: MissingDependencyType;\n",
    );
    let failure = cli();
    assert!(!failure.status.success());
    let error = String::from_utf8_lossy(&failure.stderr);
    assert!(error.contains("TS2322"), "{error}");
    assert!(error.contains("TS2304"), "{error}");
    assert_cli_graph_preserved(fixture.path(), &store, &published);
    let result = analyze(
        vec![build],
        &AnalyzerRuntime::discover().unwrap(),
        &AtomicBool::new(true),
        &|_| {},
    );
    assert!(result.is_err());
    assert_cli_graph_preserved(fixture.path(), &store, &published);
}

#[test]
#[ignore = "requires built CLI, Node24 and installed TypeScript 5.9.x or 6.0.x"]
fn root_cli_retains_a_profiling_cache_for_a_fresh_metadata_only_store() {
    let fixture = fixture();
    write(
        fixture.path(),
        "src/main.ts",
        "export function leaf() { return 1; } export function main() { return leaf(); }\n",
    );
    let cache = tempfile::tempdir().unwrap();
    let store = SqliteStore::open(cache.path()).unwrap();
    store
        .save_session(&serde_json::json!({"root":fixture.path(),"navigation":{}}))
        .unwrap();
    assert!(store.active_generation().unwrap().is_none());
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_codecallnavigator"))
        .arg("analyze")
        .arg(fixture.path().join("tsconfig.json"))
        .env("CODECALLNAVIGATOR_DATA_DIR", cache.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let saved = store.load_session().unwrap().unwrap();
    let marker = &saved["presentation_cache"];
    assert_eq!(
        marker["source_generation"],
        saved["graph_context"]["generation"]
    );
    let cached = marker["cache_generation"]
        .as_str()
        .expect("Fresh CLI analysis did not retain a profiling cache");
    assert_eq!(store.active_generation().unwrap().as_deref(), Some(cached));
    let snapshot = query_cli_snapshot(&saved["graph_context"]);
    let presentation = store.load_generation(cached).unwrap();
    assert_eq!(
        presentation.nodes.len(),
        snapshot["result"]["nodes"].as_array().unwrap().len()
    );
    assert!(
        !presentation.edges.is_empty(),
        "Profiling cache must contain the analyzed relationships"
    );
}

struct PublishedCliGraph {
    bytes: Vec<u8>,
    context: serde_json::Value,
}

fn published_cli_graph(project: &Path, store: &SqliteStore) -> PublishedCliGraph {
    let bytes =
        fs::read(codecallnavigator::artifact::working_manifest_path(project).unwrap()).unwrap();
    let context = store.load_session().unwrap().unwrap()["graph_context"].clone();
    let response = query_cli_snapshot(&context);
    let published = PublishedCliGraph { bytes, context };
    published.assert_identity(project, &response);
    assert!(
        response["result"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|node| node["label"] == "main")
    );
    published
}

impl PublishedCliGraph {
    fn assert_identity(&self, project: &Path, response: &serde_json::Value) {
        assert_eq!(
            response["generation"],
            blake3::hash(&self.bytes).to_hex().to_string()
        );
        assert_eq!(self.context["generation"], response["generation"]);
        assert_eq!(
            Path::new(self.context["project"].as_str().unwrap()),
            project.canonicalize().unwrap()
        );
    }
}

fn assert_cli_graph_preserved(project: &Path, store: &SqliteStore, published: &PublishedCliGraph) {
    assert_eq!(
        fs::read(codecallnavigator::artifact::working_manifest_path(project).unwrap()).unwrap(),
        published.bytes
    );
    let context = store.load_session().unwrap().unwrap()["graph_context"].clone();
    assert_eq!(context, published.context);
    let response = query_cli_snapshot(&context);
    assert_eq!(response["generation"], context["generation"]);
}

fn query_cli_snapshot(context: &serde_json::Value) -> serde_json::Value {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let engine = std::env::var_os("CODECALLNAVIGATOR_TEST_ENGINE")
        .or_else(|| std::env::var_os("CODECALLNAVIGATOR_ENGINE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_BIN_EXE_codecallnavigator"))
                .with_file_name("codecallnavigator-engine")
        });
    let mut child = Command::new(engine)
        .arg("query")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let request = serde_json::json!({"version":codecallnavigator::query::VERSION,"project":context["project"],"roots":context["roots"],"expected_generation":context["generation"],"query":{"kind":"snapshot"}});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let response: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(response["error"].is_null(), "{response}");
    response
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn consumed_dependency_types_and_new_source_files_mark_graphs_stale() {
    let fixture = fixture();
    write(
        fixture.path(),
        "node_modules/local-service/package.json",
        r#"{"name":"local-service","version":"1.0.0","types":"index.d.ts"}"#,
    );
    write(
        fixture.path(),
        "node_modules/local-service/index.d.ts",
        "export declare function external(): number;\n",
    );
    write(
        fixture.path(),
        "src/main.ts",
        "import { external } from 'local-service'; export function main() { return external(); }\n",
    );
    fs::create_dir_all(fixture.path().join("src/spare/nested")).unwrap();
    let build = target(fixture.path(), "tsconfig.json");
    let graph = run(vec![build.clone()]).unwrap();
    assert!(
        !graph
            .nodes
            .iter()
            .any(|node| node.file.contains("node_modules"))
    );
    assert!(!fingerprint::is_stale(&graph.fingerprints).unwrap());
    write(
        fixture.path(),
        "node_modules/local-service/index.d.ts",
        "export declare function external(): number;\nexport declare function added(): void;\n",
    );
    assert!(fingerprint::is_stale(&graph.fingerprints).unwrap());
    let refreshed = run(vec![build]).unwrap();
    assert!(!fingerprint::is_stale(&refreshed.fingerprints).unwrap());
    write(
        fixture.path(),
        "src/spare/nested/new.ts",
        "export function newFunction() {}\n",
    );
    assert!(fingerprint::is_stale(&refreshed.fingerprints).unwrap());
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn framework_entries_and_render_edges_survive_the_production_pipeline() {
    let fixture = fixture();
    write(
        fixture.path(),
        "node_modules/react/package.json",
        r#"{"name":"react","version":"19.0.0","types":"index.d.ts"}"#,
    );
    write(
        fixture.path(),
        "node_modules/react/index.d.ts",
        "export declare function createElement(component: unknown, props: unknown): unknown;\nexport declare function useEffect(effect: () => void | (() => void), dependencies: unknown[]): void;\n",
    );
    write(
        fixture.path(),
        "node_modules/next/package.json",
        r#"{"name":"next","version":"16.4.2"}"#,
    );
    write(
        fixture.path(),
        "src/app/page.ts",
        "import {createElement, useEffect} from 'react';\nexport function effectLeaf() {}\nexport function Child() { return 1; }\nexport default function Page() { useEffect(() => {effectLeaf();}, []); return createElement(Child, null); }\n",
    );
    let graph = run(vec![target(fixture.path(), "tsconfig.json")]).unwrap();
    let page = graph
        .nodes
        .iter()
        .find(|node| node.label == "Page")
        .unwrap();
    let entries = graph.entry_points.as_ref().unwrap();
    assert!(entries.framework_entries.contains(&page.id));
    assert!(!entries.application_starts.contains(&page.id));
    let render = graph
        .edges
        .iter()
        .find(|edge| edge.kind == "react-render")
        .unwrap();
    assert_react_render(&graph, render);
    assert!(!has_edge(&graph, "Page", "effectLeaf"));
    let cache = tempfile::tempdir().unwrap();
    let store = SqliteStore::open(cache.path()).unwrap();
    store.publish(&graph, &AtomicBool::new(false)).unwrap();
    let loaded = store.load_active().unwrap().unwrap();
    assert_eq!(loaded.entry_points, graph.entry_points);
    assert_eq!(
        loaded
            .edges
            .iter()
            .find(|edge| edge.kind == "react-render")
            .unwrap()
            .provenance,
        render.provenance
    );
}

fn assert_react_render(graph: &GraphData, render: &codecallnavigator::model::Edge) {
    assert_eq!(
        (
            graph.nodes[render.from as usize].label.as_str(),
            graph.nodes[render.to as usize].label.as_str()
        ),
        ("Page", "Child")
    );
    assert_eq!(
        render.classification(),
        codecallnavigator::model::RelationshipClassification {
            kind: codecallnavigator::model::RelationshipKind::FrameworkLifecycle,
            resolution: codecallnavigator::model::TargetResolution::Possible,
        }
    );
    assert!(render.provenance.contains("react"));
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn packaged_resource_layout_runs_without_development_adapter_fallback() {
    let fixture = fixture();
    write(
        fixture.path(),
        "src/main.ts",
        "export function main() { return 1; }\n",
    );
    // Own the compiler copy: mutating shared installed dependencies would corrupt other runs.
    let compiler = fixture.path().join("node_modules/typescript");
    let installed = fs::canonicalize(&compiler).unwrap();
    fs::remove_file(&compiler).unwrap();
    assert!(
        std::process::Command::new("cp")
            .arg("-R")
            .arg(&installed)
            .arg(&compiler)
            .status()
            .unwrap()
            .success()
    );
    let bundle = tempfile::tempdir().unwrap();
    let resources = bundle
        .path()
        .join("CodeCallNavigator.app/Contents/Resources");
    let destination = resources.join("analyzers/typescript");
    fs::create_dir_all(&destination).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/typescript");
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            fs::copy(entry.path(), destination.join(entry.file_name())).unwrap();
        }
    }
    let mut runtime = AnalyzerRuntime::discover().unwrap();
    runtime.bundle_root = resources;
    let graph = analyze(
        vec![target(fixture.path(), "tsconfig.json")],
        &runtime,
        &AtomicBool::new(false),
        &|_| {},
    )
    .unwrap();
    assert!(graph.nodes.iter().any(|node| node.label == "main"));
    assert!(!fingerprint::is_stale(&graph.fingerprints).unwrap());
    // Shipped policy changes must invalidate a published graph, even if eligibility is unchanged.
    let entry = compiler.join("lib/typescript.js");
    let original = fs::read(&entry).unwrap();
    let modified = fs::metadata(&entry).unwrap().modified().unwrap();
    let mut changed = original.clone();
    changed.extend_from_slice(b"\n// compiler update\n");
    fs::write(&entry, changed).unwrap();
    assert!(fingerprint::is_stale(&graph.fingerprints).unwrap());
    fs::write(&entry, original).unwrap();
    fs::File::open(&entry)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    assert!(!fingerprint::is_stale(&graph.fingerprints).unwrap());
    let policy = destination.join("compatibility.json");
    let contents = fs::read_to_string(&policy).unwrap();
    fs::write(&policy, format!("{contents}\n")).unwrap();
    assert!(fingerprint::is_stale(&graph.fingerprints).unwrap());
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn source_method_policy_applies_before_storage_search_and_traversal() {
    let fixture = fixture();
    write(
        fixture.path(),
        "src/main.ts",
        r#"
function leaf() {}
export function toString() { leaf(); }
export class Base {
  constructor() { leaf(); }
  toString() { return ''; }
  valueOf() { return this; }
  hasOwnProperty(key: PropertyKey) { return false; }
}
export class Other {
  toString(value: string) { return value; }
  static toString() { return 'static'; }
  private hidden() { leaf(); }
  protected guarded() { leaf(); }
  shown() { leaf(); }
  get value() { leaf(); return 1; }
}
export class Implicit {
  instance = leaf();
  static field = leaf();
  static { leaf(); }
  callback = () => leaf();
}
export function start() { toString(); new Base(); new Implicit(); new Other().toString('x'); }
"#,
    );
    let graph = run(vec![target(fixture.path(), "tsconfig.json")]).unwrap();
    graph.validate().unwrap();
    assert!(graph.nodes.iter().all(|node| !matches!(
        node.kind.as_str(),
        "constructor" | "implicit-constructor" | "initializer"
    )));
    assert_eq!(
        graph
            .nodes
            .iter()
            .filter(|node| node.label == "toString")
            .count(),
        3
    );
    assert!(
        !graph
            .nodes
            .iter()
            .any(|node| matches!(node.label.as_str(), "valueOf" | "hasOwnProperty"))
    );
    for label in ["hidden", "guarded", "shown", "value", "callback"] {
        assert!(has_edge(&graph, label, "leaf"), "lost authored {label}");
    }
    assert!(!has_edge(&graph, "start", "leaf"));
    assert!(
        !graph
            .edges
            .iter()
            .any(|edge| graph.nodes[edge.from as usize].kind == "module"
                && graph.nodes[edge.to as usize].label == "leaf")
    );
    let cache = tempfile::tempdir().unwrap();
    let store = SqliteStore::open(cache.path()).unwrap();
    store.publish(&graph, &AtomicBool::new(false)).unwrap();
    let loaded = store.load_active().unwrap().unwrap();
    assert_eq!(loaded.nodes.len(), graph.nodes.len());
    assert_eq!(loaded.entry_points, graph.entry_points);
}

#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn multiple_selected_configs_bound_live_compiler_workers_and_preserve_graphs() {
    use std::{sync::atomic::Ordering, thread, time::Duration};
    let fixture = fixture();
    write(
        fixture.path(),
        "src/main.ts",
        "export function leafOne() {} export function startOne() { leafOne(); }",
    );
    write(
        fixture.path(),
        "other/tsconfig.json",
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","module":"NodeNext","moduleResolution":"NodeNext","skipLibCheck":true},"include":["*.ts"]}"#,
    );
    write(
        fixture.path(),
        "other/main.ts",
        "export function leafTwo() {} export function startTwo() { leafTwo(); }",
    );
    let scope = fixture
        .path()
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let done = std::sync::Arc::new(AtomicBool::new(false));
    let finished = done.clone();
    let sampler_scope = scope.clone();
    let sampler = thread::spawn(move || {
        let mut maximum = 0;
        while !finished.load(Ordering::Acquire) {
            maximum = maximum.max(live_typescript_workers(&sampler_scope));
            thread::sleep(Duration::from_millis(10));
        }
        maximum
    });
    let result = run(vec![
        target(fixture.path(), "tsconfig.json"),
        target(fixture.path(), "other/tsconfig.json"),
    ]);
    done.store(true, Ordering::Release);
    let maximum = sampler.join().unwrap();
    let graph = result.unwrap();
    for (from, to) in [("startOne", "leafOne"), ("startTwo", "leafTwo")] {
        assert!(has_edge(&graph, from, to));
    }
    assert_eq!(
        maximum, 1,
        "Expected exactly one live compiler worker to be observed"
    );
    assert_eq!(
        live_typescript_workers(&scope),
        0,
        "Compiler worker leaked after completion"
    );
}

fn live_typescript_workers(scope: &str) -> usize {
    let processes = std::process::Command::new("/bin/ps")
        .args(["-axo", "command="])
        .output()
        .unwrap();
    assert!(
        processes.status.success(),
        "Cannot inspect worker lifecycle"
    );
    String::from_utf8(processes.stdout)
        .unwrap()
        .lines()
        .filter(|line| line.contains("analyze.js worker ") && line.contains(scope))
        .count()
}

/// Risk: only the actual retained TypeScript builder can prove affected-file
/// diagnostics shrink while complete semantic output stays equal to cold analysis.
#[test]
#[ignore = "requires Node 24+ and installed TypeScript 5.9.x or 6.0.x"]
fn retained_builder_rechecks_affected_files_and_matches_cold_graph_without_emission() {
    let fixture = independent_builder_fixture();
    let root = fixture.path();
    let selected = vec![target(root, "tsconfig.json")];
    let mut session =
        PreparedAnalysis::new(selected.clone(), AnalyzerRuntime::discover().unwrap()).unwrap();
    let (_, cold) = measured_prepared_graph(&mut session);
    assert_eq!(counter(&cold, "worker_processes"), 1);
    let cold_affected = counter(&cold, "typescript.affected_diagnostics");
    assert!(
        cold_affected >= 10,
        "Cold compilation must check the independent authored sources: {cold_affected}"
    );

    write(
        root,
        "src/leaf.ts",
        "export function leaf(): number { return 2; }\n",
    );
    let (body, warm) = measured_prepared_graph(&mut session);
    let warm_affected = counter(&warm, "typescript.affected_diagnostics");
    assert!(
        warm_affected > 0 && warm_affected < cold_affected,
        "Native affected diagnostics did not shrink: cold={cold_affected}, warm={warm_affected}"
    );
    assert_eq!(
        counter(&warm, "worker_processes"),
        0,
        "A body edit restarted the retained Node worker"
    );
    assert_complete_cold_equivalence(&body, selected.clone());

    write(
        root,
        "src/leaf.ts",
        "export function leaf(): string { return 'changed'; }\n",
    );
    let (changed_type, updated) = measured_prepared_graph(&mut session);
    assert_eq!(counter(&updated, "worker_processes"), 0);
    assert!(counter(&updated, "typescript.affected_diagnostics") > 0);
    let start = changed_type
        .nodes
        .iter()
        .find(|node| node.label == "start")
        .unwrap();
    assert_eq!(
        start.signature, "(): string",
        "An exported type edit did not reach its consumer"
    );
    assert_complete_cold_equivalence(&changed_type, selected);
    assert!(
        !root.join("output").exists(),
        "Analysis emitted configured JavaScript/declaration output"
    );
    assert!(
        !root.join("tsconfig.tsbuildinfo").exists(),
        "Analysis emitted build metadata"
    );
    session.shutdown().unwrap();
}

fn independent_builder_fixture() -> tempfile::TempDir {
    let fixture = fixture();
    let root = fixture.path();
    write(
        root,
        "tsconfig.json",
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","module":"NodeNext","moduleResolution":"NodeNext","skipLibCheck":true,"declaration":true,"incremental":true,"outDir":"output"},"include":["src/**/*.ts"]}"#,
    );
    write(
        root,
        "src/leaf.ts",
        "export function leaf(): number { return 1; }\n",
    );
    write(
        root,
        "src/main.ts",
        "import {leaf} from './leaf.js'; export function start() { return leaf(); }\n",
    );
    for index in 0..8 {
        write(
            root,
            &format!("src/independent{index}.ts"),
            &format!("export function independent{index}(): number {{ return {index}; }}\n"),
        );
    }
    fixture
}

fn measured_prepared_graph(session: &mut PreparedAnalysis) -> (GraphData, Report) {
    let measurement = Metrics::default();
    let scope = measurement.enter();
    let graph = session.analyze(&AtomicBool::new(false), &|_| {}).unwrap();
    drop(scope);
    measurement.finish();
    (graph, measurement.report())
}

fn counter(report: &Report, name: &str) -> u64 {
    report.counters.get(name).copied().unwrap_or(0)
}

fn assert_complete_cold_equivalence(actual: &GraphData, selected: Vec<BuildTarget>) {
    let expected = run(selected).unwrap();
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::to_value(expected).unwrap(),
        "Retained builder changed the complete compiler-backed graph"
    );
}
