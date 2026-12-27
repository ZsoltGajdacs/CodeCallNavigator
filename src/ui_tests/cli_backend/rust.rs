//! Headless desktop views backed by a real Cargo graph and engine process.
use super::{State, desktop, settle};
use crate::{
    engine_client,
    graph_queries::{ConnectionCanvasScope, GraphQueries},
    navigation::ViewMode,
    projection::{
        GraphView,
        boundary_overview::{self, LayoutKind, MapEndpoint, call_map::Map},
    },
    runtime::Runtime,
};
use codecallnavigator::architecture::style::{Mode, Style};
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

const SAVED_OVERVIEW_VIEWPORT: (f32, f32) = (1920.0, 1024.0);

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
    for overview in [
        SavedOverview::Scale,
        SavedOverview::Auto,
        SavedOverview::CallMap,
    ] {
        if let Some(path) = std::env::var_os(overview.descriptor_var()) {
            capture_saved_overview(Path::new(&path), overview);
        }
    }
}

#[derive(Clone, Copy)]
enum SavedOverview {
    Scale,
    Auto,
    CallMap,
}

impl SavedOverview {
    fn mode(self) -> Mode {
        match self {
            Self::Scale => Mode::Explicit {
                style: Style::BuildModules,
            },
            Self::Auto => Mode::Auto,
            Self::CallMap => Mode::Calls,
        }
    }

    fn descriptor_var(self) -> &'static str {
        match self {
            Self::Scale => "CODECALLNAVIGATOR_BOUNDARY_SCALE_DESCRIPTOR",
            Self::Auto => "CODECALLNAVIGATOR_BOUNDARY_AUTO_DESCRIPTOR",
            Self::CallMap => "CODECALLNAVIGATOR_BOUNDARY_CALL_MAP_DESCRIPTOR",
        }
    }

    fn capture_var(self) -> &'static str {
        match self {
            Self::Scale => "CODECALLNAVIGATOR_BOUNDARY_SCALE_CAPTURE",
            Self::Auto => "CODECALLNAVIGATOR_BOUNDARY_AUTO_CAPTURE",
            Self::CallMap => "CODECALLNAVIGATOR_BOUNDARY_CALL_MAP_CAPTURE",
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
                if view.call_map().is_some() {
                    assert_call_map_fit(state);
                }
            }
            Self::CallMap => assert_call_map_fit(state),
        }
    }
}

/// Exercise the real saved graph only when an explicit descriptor is supplied.
/// The regular run uses the isolated Cargo fixture above.
fn capture_saved_overview(path: &Path, overview: SavedOverview) {
    let comparison = call_map_comparison_path(overview);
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
        if comparison.is_none() {
            let runtime = std::sync::Arc::make_mut(state.runtime.as_mut().unwrap());
            runtime.dot = project.join("unused-boundary-overview-dot");
        }
        state.ui.restore(crate::presentation::Preferences {
            sidebar_open: false,
            inspector_open: false,
            ..Default::default()
        });
        state.nav.view = ViewMode::Boundaries;
        state.nav.boundary_style = overview.mode();
    });
    let viewport = SAVED_OVERVIEW_VIEWPORT;
    if matches!(overview, SavedOverview::CallMap) {
        app.set_system_dark(false);
    }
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
    if let Some(candidate) = comparison {
        let baseline = std::env::var_os(overview.capture_var()).map_or_else(
            || candidate.with_extension("baseline.png"),
            std::path::PathBuf::from,
        );
        capture_call_map_comparison(
            &mut app,
            MapCaptures {
                baseline: &baseline,
                candidate: &candidate,
                generation: generation.as_deref(),
                viewport,
            },
        );
        return;
    }
    capture_saved_variant(&mut app, overview, generation.as_deref(), ready_after);
    if matches!(overview, SavedOverview::Scale) {
        super::boundary_trace::capture_dense_saved_trace(&mut app, viewport);
    }
}

fn capture_saved_variant(
    app: &mut rune::Runtime<State>,
    overview: SavedOverview,
    generation: Option<&str>,
    ready_after: Duration,
) {
    let Some(path) = std::env::var_os(overview.capture_var()) else {
        return;
    };
    let path = Path::new(&path);
    let viewport = SAVED_OVERVIEW_VIEWPORT;
    let view = &app.state.graph_view;
    let report = json!({
        "generation": generation,
        "mode": overview.mode(),
        "viewport": viewport,
        "size": view.size,
        "zoom": app.state.nav.camera.zoom,
        "ready_after_seconds": ready_after.as_secs_f64(),
        "geometry": overview_geometry(view),
    });
    super::capture(app, viewport, path);
    fs::write(path.with_extension("json"), report.to_string()).unwrap();
    match overview {
        SavedOverview::CallMap | SavedOverview::Auto
            if app.state.graph_view.call_map().is_some() =>
        {
            capture_call_map_detail(app, viewport, &path.with_extension("detail.png"));
        }
        SavedOverview::Auto => {
            super::boundary_trace::exercise_saved_gateway(app, viewport, path);
        }
        SavedOverview::CallMap => unreachable!("Call map was validated before capture"),
        SavedOverview::Scale => {}
    }
}

fn call_map_comparison_path(overview: SavedOverview) -> Option<std::path::PathBuf> {
    matches!(overview, SavedOverview::CallMap)
        .then(|| std::env::var_os("CODECALLNAVIGATOR_BOUNDARY_CALL_MAP_COMPARE"))
        .flatten()
        .map(std::path::PathBuf::from)
}

struct MapCaptures<'a> {
    baseline: &'a Path,
    candidate: &'a Path,
    generation: Option<&'a str>,
    viewport: (f32, f32),
}

fn capture_call_map_comparison(runtime: &mut rune::Runtime<State>, captures: MapCaptures<'_>) {
    let cancel = AtomicBool::new(false);
    let input = GraphQueries::cli(
        runtime.state.graph.clone().unwrap(),
        runtime.state.query_context.clone().unwrap(),
    )
    .connection_canvas(
        ConnectionCanvasScope {
            view: ViewMode::Boundaries,
            depth: None,
            architecture_mode: Mode::Calls,
        },
        &runtime.state.nav.filter,
        &cancel,
    )
    .expect("Saved Call boundaries projection");
    let started = Instant::now();
    let baseline = boundary_overview::expanded_call_comparison(input.clone(), false, &cancel)
        .expect("Original Call boundaries geometry");
    let baseline_elapsed = started.elapsed();
    let started = Instant::now();
    let candidate = boundary_overview::expanded_call_comparison(input, true, &cancel)
        .expect("Connection-driven Call boundaries geometry");
    let candidate_elapsed = started.elapsed();
    assert_same_expanded_cards(&baseline, &candidate);
    let map = runtime.state.graph_view.call_map().unwrap();
    let anchor = shared_reciprocal_anchor(map, &baseline, &candidate);
    for (name, view, elapsed, path) in [
        ("baseline", baseline, baseline_elapsed, captures.baseline),
        (
            "candidate",
            candidate,
            candidate_elapsed,
            captures.candidate,
        ),
    ] {
        runtime.update(|state, _| {
            state.replace_graph_view(view);
            state.fit_graph();
        });
        runtime.settle_all();
        runtime.frame(1.0 / 60.0);
        super::assert_boundary_fit(&runtime.state);
        capture_map_variant(
            runtime,
            &captures,
            VariantCapture {
                name,
                elapsed,
                path,
                anchor,
            },
        );
    }
    exercise_candidate_interactions(runtime, anchor);
}

fn assert_same_expanded_cards(baseline: &GraphView, candidate: &GraphView) {
    let identities = |view: &GraphView| {
        let classes = view
            .nodes
            .iter()
            .map(|node| (node.key.clone(), node.size))
            .collect::<Vec<_>>();
        let boundaries = view
            .boundary_boxes
            .iter()
            .map(|area| (area.key.clone(), area.members.clone(), area.size))
            .collect::<Vec<_>>();
        let links = view
            .boundary_overview
            .as_ref()
            .unwrap()
            .bundles
            .iter()
            .map(|bundle| bundle.edges.clone())
            .collect::<Vec<_>>();
        (classes, boundaries, links)
    };
    assert_eq!(identities(baseline), identities(candidate));
}

#[derive(Clone, Copy)]
struct MapAnchor {
    class: usize,
    reciprocal_boundary: usize,
    shared_boundary: usize,
}

impl MapAnchor {
    fn endpoints(self) -> [MapEndpoint; 3] {
        [
            MapEndpoint::Class(self.class),
            MapEndpoint::Boundary(self.reciprocal_boundary),
            MapEndpoint::Boundary(self.shared_boundary),
        ]
    }

    fn bounds(self, view: &GraphView) -> [[f32; 2]; 2] {
        let mut low = [f32::INFINITY; 2];
        let mut high = [f32::NEG_INFINITY; 2];
        for endpoint in self.endpoints() {
            let (origin, size) = endpoint.rect(view);
            for axis in 0..2 {
                low[axis] = low[axis].min(origin[axis]);
                high[axis] = high[axis].max(origin[axis] + size[axis]);
            }
        }
        [low, high]
    }

    fn span(self, view: &GraphView) -> f32 {
        let [low, high] = self.bounds(view);
        (high[0] - low[0]).max((high[1] - low[1]) * 1.5)
    }
}

fn shared_reciprocal_anchor(map: &Map, baseline: &GraphView, candidate: &GraphView) -> MapAnchor {
    let mut connections = BTreeMap::<usize, BTreeMap<usize, [bool; 2]>>::new();
    for route in &map.routes {
        let (class, boundary, direction) = match route.endpoints {
            [MapEndpoint::Class(class), MapEndpoint::Boundary(boundary)] => (class, boundary, 0),
            [MapEndpoint::Boundary(boundary), MapEndpoint::Class(class)] => (class, boundary, 1),
            _ => continue,
        };
        connections
            .entry(class)
            .or_default()
            .entry(boundary)
            .or_default()[direction] = true;
    }
    let score = |anchor: MapAnchor| anchor.span(baseline).max(anchor.span(candidate));
    connections
        .iter()
        .flat_map(|(&class, boundaries)| anchors(class, boundaries))
        .min_by(|&left, &right| score(left).total_cmp(&score(right)))
        .expect("A shared standalone class with a reciprocal boundary link")
}

fn anchors(
    class: usize,
    boundaries: &BTreeMap<usize, [bool; 2]>,
) -> impl Iterator<Item = MapAnchor> + '_ {
    boundaries
        .iter()
        .filter(|(_, directions)| **directions == [true, true])
        .flat_map(move |(&reciprocal_boundary, _)| {
            boundaries.keys().filter_map(move |&shared_boundary| {
                (shared_boundary != reciprocal_boundary).then_some(MapAnchor {
                    class,
                    reciprocal_boundary,
                    shared_boundary,
                })
            })
        })
}

struct VariantCapture<'a> {
    name: &'a str,
    elapsed: Duration,
    path: &'a Path,
    anchor: MapAnchor,
}

fn capture_map_variant(
    runtime: &mut rune::Runtime<State>,
    captures: &MapCaptures<'_>,
    variant: VariantCapture<'_>,
) {
    let view = &runtime.state.graph_view;
    let zoom = runtime.state.nav.camera.zoom;
    let detail = variant
        .anchor
        .endpoints()
        .map(|endpoint| endpoint.name(view));
    let report = json!({
        "generation": captures.generation,
        "variant": variant.name,
        "viewport": captures.viewport,
        "size": view.size,
        "zoom": zoom,
        "detail": detail,
        "detail_zoom": 0.7,
        "layout_seconds": variant.elapsed.as_secs_f64(),
        "minimum_boundary_height_at_fit_px": view.boundary_boxes.iter().map(|area| {
            area.size[1] * zoom
        }).min_by(f32::total_cmp),
        "metrics": boundary_overview::call_map_measure::measure(view, 0.7),
        "geometry": overview_geometry(view),
    });
    super::capture(runtime, captures.viewport, variant.path);
    fs::write(variant.path.with_extension("json"), report.to_string()).unwrap();

    let [low, high] = variant.anchor.bounds(&runtime.state.graph_view);
    let center = std::array::from_fn(|axis| (low[axis] + high[axis]) * 0.5);
    frame_call_map_detail(runtime, captures.viewport, center);
    super::capture(
        runtime,
        captures.viewport,
        &variant.path.with_extension("detail.png"),
    );

    frame_saved_detail(runtime, captures.viewport, center, 0.40);
    super::capture(
        runtime,
        captures.viewport,
        &variant.path.with_extension("context.png"),
    );
}

fn exercise_candidate_interactions(runtime: &mut rune::Runtime<State>, anchor: MapAnchor) {
    runtime.update(|state, _| {
        state.clear_boundary_trace();
    });
    runtime.frame(1.0 / 60.0);
    exercise_candidate_pan(runtime);
    let view = &runtime.state.graph_view;
    let boundary = &view.boundary_boxes[anchor.reciprocal_boundary];
    let (index, gateway) = boundary
        .members
        .iter()
        .find_map(|&node| Some((node, view.nodes[node].boundary_gateway.clone()?)))
        .expect("Candidate boundary has an invocation gateway");
    let control = format!("graph-node-{index}");
    let card = &view.nodes[index];
    let center = std::array::from_fn(|axis| card.position[axis] + card.size[axis] * 0.5);
    frame_call_map_detail(runtime, SAVED_OVERVIEW_VIEWPORT, center);
    super::click(runtime, &control);
    super::settle(runtime, |state| {
        state.view_is_current() && state.nav.boundary_gateway.as_ref() == Some(&gateway)
    });
}

fn exercise_candidate_pan(runtime: &mut rune::Runtime<State>) {
    let (x, y) = unoccupied_canvas_point(runtime);
    let geometry = super::boundary_selection::card_geometry(&runtime.state);
    let camera = runtime.state.nav.camera.clone();
    runtime.pointer_down(x, y);
    runtime.pointer_move(x + 35.0, y + 8.0);
    runtime.pointer_up(x + 35.0, y + 8.0);
    runtime.frame(1.0 / 60.0);
    assert_ne!(
        runtime.state.nav.camera.pan, camera.pan,
        "Candidate did not pan"
    );
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
    assert_eq!(
        super::boundary_selection::card_geometry(&runtime.state),
        geometry
    );
}

fn unoccupied_canvas_point(runtime: &rune::Runtime<State>) -> (f32, f32) {
    let elements = runtime.elements();
    let [x, y, w, h] = elements
        .iter()
        .find(|element| element.key.as_deref() == Some("graph-canvas"))
        .expect("Candidate graph canvas")
        .visible;
    [0.12, 0.26, 0.42, 0.54, 0.68]
        .into_iter()
        .flat_map(|row| [0.76, 0.86, 0.64, 0.52, 0.40].map(move |col| (x + w * col, y + h * row)))
        .find(|&(x, y)| {
            elements
                .iter()
                .filter(|element| {
                    element.focusable
                        && !element.exiting
                        && element.key.as_deref() != Some("graph-canvas")
                })
                .all(|element| {
                    let [left, top, width, height] = element.visible;
                    x < left || x > left + width || y < top || y > top + height
                })
        })
        .expect("Unoccupied candidate canvas point")
}

fn assert_call_map_fit(state: &State) {
    let view = &state.graph_view;
    let overview = view.boundary_overview.as_ref().unwrap();
    assert_eq!(overview.layout, LayoutKind::CallMap);
    let map = view.call_map().expect("Call map");
    let visible_members: usize = view
        .boundary_boxes
        .iter()
        .map(|area| area.members.len())
        .sum();
    assert_eq!(
        map.endpoints.len(),
        view.nodes.len() - visible_members + view.boundary_boxes.len()
    );
    assert_eq!(map.routes.len(), overview.bundles.len());
    assert!(
        map.routes
            .iter()
            .any(|route| standalone_crossing(route.endpoints)),
        "Expected a displayed crossing between a standalone class and a boundary"
    );
    let fit = |point| {
        let [x, y] = state.nav.camera.screen(point);
        let [width, height] = state.graph_safe_viewport();
        assert!(x >= 0.0 && x <= width && y >= state.ui.style_panel_inset && y <= height);
    };
    for &endpoint in &map.endpoints {
        let (origin, size) = endpoint.rect(view);
        fit(origin);
        fit(std::array::from_fn(|axis| origin[axis] + size[axis]));
    }
    for bundle in &overview.bundles {
        bundle.points.iter().copied().for_each(fit);
    }
}

fn capture_call_map_detail(runtime: &mut rune::Runtime<State>, viewport: (f32, f32), path: &Path) {
    let view = &runtime.state.graph_view;
    let overview = view.boundary_overview.as_ref().unwrap();
    let map = view.call_map().unwrap();
    let points = map
        .routes
        .iter()
        .zip(&overview.bundles)
        .filter(|(route, _)| standalone_crossing(route.endpoints))
        .map(|(_, bundle)| &bundle.points)
        .min_by(|left, right| route_span(left).total_cmp(&route_span(right)))
        .expect("Visible standalone-class crossing");
    let [first, last] = [points.first().unwrap(), points.last().unwrap()];
    let center: [f32; 2] = std::array::from_fn(|axis| (first[axis] + last[axis]) * 0.5);
    frame_call_map_detail(runtime, viewport, center);
    super::capture(runtime, viewport, path);
}

fn frame_call_map_detail(
    runtime: &mut rune::Runtime<State>,
    viewport: (f32, f32),
    center: [f32; 2],
) {
    frame_saved_detail(runtime, viewport, center, 0.7);
}

fn frame_saved_detail(
    runtime: &mut rune::Runtime<State>,
    viewport: (f32, f32),
    center: [f32; 2],
    zoom: f32,
) {
    runtime.update(|state, _| {
        state.nav.camera.zoom = zoom;
        state.nav.camera.pan = [
            viewport.0 * 0.4 - center[0] * zoom,
            viewport.1 * 0.5 - center[1] * zoom,
        ];
    });
    runtime.settle_all();
    runtime.frame(1.0 / 60.0);
}

fn route_span(points: &[[f32; 2]]) -> f32 {
    let [first, last] = [points.first().unwrap(), points.last().unwrap()];
    (first[0] - last[0]).abs() + (first[1] - last[1]).abs()
}

fn standalone_crossing(endpoints: [MapEndpoint; 2]) -> bool {
    matches!(
        endpoints,
        [MapEndpoint::Boundary(_), MapEndpoint::Class(_)]
            | [MapEndpoint::Class(_), MapEndpoint::Boundary(_)]
    )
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
