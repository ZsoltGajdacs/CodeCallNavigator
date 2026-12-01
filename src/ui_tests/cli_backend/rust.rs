//! Headless desktop views backed by a real Cargo graph and engine process.
use super::{State, desktop, settle};
use crate::{engine_client, navigation::ViewMode, projection::GraphView, runtime::Runtime};
use codecallnavigator::architecture::style::{Mode, Style};
use serde_json::json;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires the built CLI, Rust semantic worker, Cargo, and Graphviz"]
fn rust_workspace_drives_project_entries_boundaries_and_main_flow() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let project = root.join("project");
    write_workspace(&project);
    let cli = isolated_runtime(&root);
    let builds = engine_client::discover(&cli, &project).unwrap();
    let selected = builds
        .targets
        .into_iter()
        .filter(|target| builds.default_selection.contains(&target.identity()))
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    assert!(selected[0].is_cargo());
    assert_eq!(selected[0].path, project.join("Cargo.toml"));

    let snapshot = engine_client::analyze_snapshot(
        &cli,
        engine_client::Analysis {
            project: project.clone(),
            targets: selected,
        },
        &AtomicBool::new(false),
        &|_| {},
    )
    .unwrap();
    let main = snapshot
        .graph
        .data
        .nodes
        .iter()
        .find(|node| node.language == "rust" && node.label == "main")
        .expect("Rust executable main")
        .id
        .clone();
    let mut app = desktop(snapshot, &project);
    assert_eq!(app.state.nav.view, ViewMode::Project);
    assert!(
        !app.state.graph_view.edges.is_empty(),
        "Project shows the package dependency"
    );
    assert!(!app.state.uses_fixture_queries());
    assert_connection_views(&mut app);
    assert_main_flow(&mut app, main);
    capture_saved_boundaries();
}

fn capture_saved_boundaries() {
    if let Some(path) = std::env::var_os("CODECALLNAVIGATOR_BOUNDARY_SCALE_DESCRIPTOR") {
        capture_saved_overview(Path::new(&path), SavedOverview::Scale);
    }
    if let Some(path) = std::env::var_os("CODECALLNAVIGATOR_BOUNDARY_AUTO_DESCRIPTOR") {
        capture_saved_overview(Path::new(&path), SavedOverview::Auto);
    }
}

#[derive(Clone, Copy)]
enum SavedOverview {
    Scale,
    Auto,
}

impl SavedOverview {
    fn mode(self) -> Mode {
        match self {
            Self::Scale => Mode::Explicit {
                style: Style::BuildModules,
            },
            Self::Auto => Mode::Auto,
        }
    }

    fn capture_var(self) -> &'static str {
        match self {
            Self::Scale => "CODECALLNAVIGATOR_BOUNDARY_SCALE_CAPTURE",
            Self::Auto => "CODECALLNAVIGATOR_BOUNDARY_AUTO_CAPTURE",
        }
    }

    fn assert_expected_canvas(self, state: &State) {
        let view = &state.graph_view;
        assert!(!view.boundary_boxes.is_empty());
        match self {
            Self::Scale => {
                assert!(state.nav.camera.zoom < crate::camera::OVERVIEW_DETAIL_ZOOM);
                assert!(view.boundary_boxes.len() >= 4);
                assert!(view.nodes.len() >= 1_000);
                assert!(view.edges.len() >= 5_000);
            }
            Self::Auto => {
                assert!(view.architecture_summary.as_ref().unwrap().auto_available);
            }
        }
    }
}

/// Exercise the real saved graph only when an explicit descriptor is supplied.
/// The regular run uses the isolated Cargo fixture above.
fn capture_saved_overview(path: &Path, overview: SavedOverview) {
    let descriptor: engine_client::Descriptor =
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let project = descriptor.project.clone();
    let generation = descriptor.generation.clone();
    let directory = tempfile::tempdir().unwrap();
    let runtime = saved_graph_runtime(directory.path());
    let snapshot = engine_client::QueryContext::new(&runtime, descriptor)
        .snapshot(&AtomicBool::new(false))
        .unwrap();
    let started = Instant::now();
    let mut app = super::desktop_with(snapshot, &project, |state| {
        let runtime = std::sync::Arc::make_mut(state.runtime.as_mut().unwrap());
        runtime.dot = project.join("unused-boundary-overview-dot");
        state.ui.restore(crate::presentation::Preferences {
            sidebar_open: false,
            inspector_open: false,
            ..Default::default()
        });
        state.nav.view = ViewMode::Boundaries;
        state.nav.boundary_style = overview.mode();
    });
    let viewport = (1920.0, 1024.0);
    super::resize_canvas(&mut app, viewport);
    super::click(&mut app, "fit");
    settle(&mut app, |state| state.view_is_current());
    let ready_after = started.elapsed();
    for _ in 0..30 {
        app.frame(1.0 / 60.0);
    }
    assert!(app.state.view_is_current());
    overview.assert_expected_canvas(&app.state);
    super::assert_boundary_fit(&app.state);
    log_saved_overview(&app.state, &project, ready_after);
    if let Some(path) = std::env::var_os(overview.capture_var()) {
        let view = &app.state.graph_view;
        let geometry = overview_geometry(view);
        let report = json!({
            "generation": generation,
            "mode": overview.mode(),
            "viewport": viewport,
            "size": view.size,
            "zoom": app.state.nav.camera.zoom,
            "ready_after_seconds": ready_after.as_secs_f64(),
            "geometry": geometry,
        });
        fs::write(Path::new(&path).with_extension("json"), report.to_string()).unwrap();
        super::capture(&mut app, viewport, Path::new(&path));
        if matches!(overview, SavedOverview::Auto) {
            super::boundary_trace::exercise_saved_gateway(&mut app, viewport, Path::new(&path));
        }
    }
    if matches!(overview, SavedOverview::Scale) {
        super::boundary_trace::capture_dense_saved_trace(&mut app, viewport);
    }
}

fn log_saved_overview(state: &State, project: &Path, ready_after: Duration) {
    let view = &state.graph_view;
    let counts = view.boundary_overview.as_ref().unwrap().crossing_counts;
    if let [Some(before), Some(after)] = counts {
        assert!(after <= before);
    }
    println!("Overview bundle crossings before and after refinement: {counts:?}");
    println!(
        "{} Overview: {} boxes, {} cards, {} links, size {:?}, zoom {:.3}, ready after {:?}",
        project.file_name().unwrap().to_string_lossy(),
        view.boundary_boxes.len(),
        view.nodes.len(),
        view.edges.len(),
        view.size,
        state.nav.camera.zoom,
        ready_after,
    );
}

fn overview_geometry(view: &GraphView) -> serde_json::Value {
    let cards: Vec<_> = view
        .nodes
        .iter()
        .map(|card| json!({"key": card.key, "position": card.position, "size": card.size}))
        .collect();
    let boxes: Vec<_> = view
        .boundary_boxes
        .iter()
        .map(|area| {
            json!({
                "key": area.key,
                "name": area.name,
                "members": area.members,
                "position": area.position,
                "size": area.size,
            })
        })
        .collect();
    let overview = view.boundary_overview.as_ref().unwrap();
    let bundles: Vec<_> = overview
        .bundles
        .iter()
        .map(|bundle| {
            json!({
                "edges": bundle.edges,
                "cubic_points": bundle.points,
            })
        })
        .collect();
    let edges: Vec<_> = view
        .edges
        .iter()
        .map(|edge| {
            json!({
                "from": edge.from,
                "to": edge.to,
                "count": edge.count,
                "classification": edge.classification,
                "evidence": edge.snapshot_edges,
            })
        })
        .collect();
    json!({ "cards": cards, "boxes": boxes, "bundles": bundles, "edges": edges })
}

fn saved_graph_runtime(root: &Path) -> Runtime {
    let mut runtime = Runtime::discover().unwrap();
    symlink(&runtime.engine, root.join("engine")).unwrap();
    let launcher = root.join("read-saved-graph");
    fs::write(
        &launcher,
        concat!(
            "#!/bin/sh\n",
            "unset CODECALLNAVIGATOR_GRAPH_LIBRARY\n",
            "exec \"$(dirname \"$0\")/engine\" \"$@\"\n",
        ),
    )
    .unwrap();
    fs::set_permissions(&launcher, fs::Permissions::from_mode(0o700)).unwrap();
    runtime.engine = launcher;
    runtime
}

fn assert_connection_views(app: &mut rune::Runtime<crate::app::State>) {
    app.update(|state, _| state.set_view_mode(ViewMode::EntryPoints));
    settle(app, |state| {
        state.view_is_current()
            && state
                .graph_view
                .nodes
                .iter()
                .any(|node| node.application_start)
    });
    assert!(
        app.state
            .graph_view
            .nodes
            .iter()
            .any(|node| node.application_start && node.label.contains("main"))
    );

    app.update(|state, _| {
        state.set_view_mode(ViewMode::Boundaries);
        state.set_boundary_style(Mode::Explicit {
            style: Style::BuildModules,
        });
    });
    settle(app, |state| {
        state.view_is_current()
            && state
                .graph_view
                .architecture_summary
                .as_ref()
                .is_some_and(|summary| summary.selected == Some(Style::BuildModules))
    });
    assert_eq!(app.state.graph_view.boundary_boxes.len(), 2);
}

fn assert_main_flow(app: &mut rune::Runtime<crate::app::State>, main: String) {
    app.update(|state, _| state.open_flow(main.clone()));
    settle(app, |state| {
        state
            .flow_workspace
            .current
            .as_ref()
            .is_some_and(|session| session.ready.is_some())
    });
    let flow = app
        .state
        .flow_workspace
        .current
        .as_ref()
        .unwrap()
        .ready
        .as_ref()
        .unwrap();
    assert_eq!(flow.chart.symbol, main);
    assert!(flow.chart.steps.iter().any(|step| step.kind == "decision"));
    assert!(flow.source.text.contains("backend::start()"));
}

fn write_workspace(project: &Path) {
    for (file, content) in [
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"frontend\", \"backend\"]\nresolver = \"3\"\n",
        ),
        (
            "frontend/Cargo.toml",
            "[package]\nname = \"frontend\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nbackend = { path = \"../backend\" }\n",
        ),
        (
            "frontend/src/main.rs",
            "fn main() { if std::env::args().len() > 1 { backend::start(); } }\n",
        ),
        (
            "backend/Cargo.toml",
            "[package]\nname = \"backend\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        ),
        ("backend/src/lib.rs", "pub fn start() -> u32 { 42 }\n"),
    ] {
        let path = project.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

fn isolated_runtime(root: &Path) -> Runtime {
    let mut runtime = Runtime::discover().unwrap();
    let rust_resources = root.join("resources/analyzers/rust");
    fs::create_dir_all(&rust_resources).unwrap();
    symlink(
        std::env::var_os("CODECALLNAVIGATOR_TEST_RUST_WORKER").expect("Built Rust worker"),
        rust_resources.join("codecallnavigator-rust-analyzer"),
    )
    .unwrap();
    symlink(&runtime.engine, root.join("engine")).unwrap();
    // The runner's build target directory belongs to the verification binaries.
    // The analyzed Cargo workspace and graph library stay owned by this test.
    let launcher = root.join("launch-engine");
    fs::write(&launcher, "#!/bin/sh\nunset CARGO_TARGET_DIR CARGO_BUILD_BUILD_DIR\nexport CODECALLNAVIGATOR_GRAPH_LIBRARY=\"${0%/*}/graphs\"\nexec \"${0%/*}/engine\" \"$@\"\n").unwrap();
    fs::set_permissions(&launcher, fs::Permissions::from_mode(0o700)).unwrap();
    runtime.engine = launcher;
    runtime.resources = root.join("resources");
    runtime
}
