//! Trace a gateway from the real CLI-backed Overview without drilling down.
use super::{Key, KeyEvent, Mods, Path, Runtime, State, capture, click, settle};

pub(super) fn exercise(runtime: &mut Runtime<State>) {
    let index = runtime
        .state
        .graph_view
        .nodes
        .iter()
        .position(|node| {
            node.boundary_gateway
                .as_ref()
                .is_some_and(|gateway| gateway.container == "dbService.ts")
        })
        .expect("dbService boundary gateway");
    let node = &runtime.state.graph_view.nodes[index];
    let key = node.key.clone();
    let origin = node.position;
    frame_card(runtime, origin, [380.0, 260.0], 1.0);
    let camera = runtime.state.nav.camera.clone();
    let revision = runtime.state.visible_revision;

    click(runtime, &format!("boundary-trace-{index}"));
    assert_eq!(
        runtime.state.visual_selection.as_deref(),
        Some(key.as_str())
    );
    settle(runtime, |state| state.canvas_geometry().revision() != 0);
    assert_screen_anchor(&runtime.state, index, camera.screen(origin), camera.zoom);
    assert!(cards_moved(&runtime.state));
    assert_eq!(runtime.state.visible_revision, revision);
    if let Some(path) = std::env::var_os("CODECALLNAVIGATOR_BOUNDARY_TRACE_CAPTURE") {
        capture_settled(runtime, (1420.0, 900.0), Path::new(&path));
    }

    exercise_bundle(runtime);
    switch_trace(runtime, index);
    escape_trace(runtime);
    assert_eq!(runtime.state.visible_revision, revision);
    assert_screen_anchor(&runtime.state, index, camera.screen(origin), camera.zoom);
}

fn escape_trace(runtime: &mut Runtime<State>) {
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.canvas_geometry().revision(), 0);
    assert!(!cards_moved(&runtime.state));
    assert!(runtime.state.visual_selection.is_none());
}

fn cards_moved(state: &State) -> bool {
    let geometry = state.canvas_geometry();
    state
        .graph_view
        .nodes
        .iter()
        .enumerate()
        .any(|(index, node)| geometry.node_position(index) != node.position)
}

fn assert_screen_anchor(state: &State, index: usize, anchor: [f32; 2], zoom: f32) {
    let position = state.canvas_geometry().node_position(index);
    assert_eq!(state.nav.camera.zoom, zoom);
    assert_point(state.nav.camera.screen(position), anchor);
}

fn assert_point(actual: [f32; 2], expected: [f32; 2]) {
    assert!(
        actual
            .into_iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 0.1),
        "Expected {expected:?}, got {actual:?}"
    );
}

fn frame_card(runtime: &mut Runtime<State>, origin: [f32; 2], anchor: [f32; 2], zoom: f32) {
    runtime.update(|state, _| {
        state.cancel_graph_camera();
        state.nav.camera.zoom = zoom;
        state.nav.camera.pan = [anchor[0] - origin[0] * zoom, anchor[1] - origin[1] * zoom];
    });
    runtime.frame(1.0 / 60.0);
}

fn exercise_bundle(runtime: &mut Runtime<State>) {
    let geometry = runtime.state.canvas_geometry();
    let revision = geometry.revision();
    let bundles = &runtime
        .state
        .graph_view
        .boundary_overview
        .as_ref()
        .unwrap()
        .bundles;
    let index = bundles
        .iter()
        .position(|bundle| {
            bundle.edges.iter().any(|&edge| {
                geometry.edge_points(edge) != runtime.state.graph_view.edges[edge].points
            })
        })
        .expect("A crossing bundle has a moved class endpoint");
    let [x, y] = geometry.bundle_label(index);
    let traced_camera = runtime.state.nav.camera.clone();
    runtime.update(|state, _| state.nav.camera.pan = [420.0 - x, 280.0 - y]);
    runtime.frame(1.0 / 60.0);
    let control = format!("boundary-bundle-{index}");
    let (x, y) = runtime.find(&control).expect("Traced bundle control");
    let [left, top] = runtime.state.source_popup.canvas;
    assert_point([x, y], [left + 420.0, top + 280.0]);
    click(runtime, &control);
    assert_eq!(runtime.state.expanded_boundary_bundle(), Some(index));
    assert_eq!(runtime.state.canvas_geometry().revision(), revision);
    click(runtime, &control);
    assert_eq!(runtime.state.expanded_boundary_bundle(), None);
    runtime.update(|state, _| state.nav.camera = traced_camera);
    runtime.frame(1.0 / 60.0);
}

pub(super) fn capture_dense_saved_trace(runtime: &mut Runtime<State>, viewport: (f32, f32)) {
    let Some(path) = std::env::var_os("CODECALLNAVIGATOR_BOUNDARY_SCALE_TRACE_CAPTURE") else {
        return;
    };
    let graph = &runtime.state.graph_view;
    let (index, neighbors) = densest_class(graph);
    let target = &graph.nodes[index];
    println!(
        "CodeGraph class trace: {} with {} neighbors",
        target.label, neighbors
    );
    let key = target.key.clone();
    let origin = target.position;
    let zoom = 0.55;
    let anchor = [viewport.0 / 2.0, viewport.1 / 2.0];
    frame_card(runtime, origin, anchor, zoom);
    runtime.update(|state, _| state.trace_boundary_class(key));
    settle(runtime, |state| state.canvas_geometry().revision() != 0);
    assert_screen_anchor(&runtime.state, index, anchor, zoom);
    capture_settled(runtime, viewport, Path::new(&path));
}

pub(super) fn exercise_saved_gateway(
    runtime: &mut Runtime<State>,
    viewport: (f32, f32),
    path: &Path,
) {
    let gateway_file = std::env::var("CODECALLNAVIGATOR_BOUNDARY_TRACE_GATEWAY")
        .expect("Set CODECALLNAVIGATOR_BOUNDARY_TRACE_GATEWAY to the gateway source filename");
    let graph = &runtime.state.graph_view;
    let hub = graph
        .nodes
        .iter()
        .position(|node| {
            node.boundary_gateway.as_ref().is_some_and(|gateway| {
                gateway.container.rsplit('/').next() == Some(gateway_file.as_str())
            })
        })
        .unwrap_or_else(|| panic!("No boundary gateway for {gateway_file}"));
    let hub_origin = graph.nodes[hub].position;
    let [outgoing, returning] = saved_gateway_bundles(graph, hub);
    let anchor = [viewport.0 / 3.0, viewport.1 / 3.0];
    let revision = runtime.state.visible_revision;

    exercise_saved_bundle(
        runtime,
        outgoing,
        viewport,
        &detail_path(path, "hub-bundle"),
    );
    exercise_saved_bundle(
        runtime,
        returning,
        viewport,
        &detail_path(path, "return-bundle"),
    );
    frame_card(runtime, hub_origin, anchor, 1.0);
    click(runtime, &format!("boundary-trace-{hub}"));
    settle(runtime, |state| state.canvas_geometry().revision() != 0);
    assert_screen_anchor(&runtime.state, hub, anchor, 1.0);
    assert!(cards_moved(&runtime.state));
    capture_settled(runtime, viewport, &detail_path(path, "trace"));
    escape_trace(runtime);
    assert_eq!(runtime.state.visible_revision, revision);
    assert_screen_anchor(&runtime.state, hub, anchor, 1.0);
}

fn saved_gateway_bundles(graph: &crate::projection::GraphView, hub: usize) -> [usize; 2] {
    let owners = boundary_membership(graph);
    let bundles = &graph.boundary_overview.as_ref().unwrap().bundles;
    [false, true].map(|returning| {
        bundles
            .iter()
            .enumerate()
            .filter(|(_, bundle)| {
                let edge = &graph.edges[bundle.edges[0]];
                let start = bundle.points.first().unwrap()[0];
                let end = bundle.points.last().unwrap()[0];
                if returning {
                    end < start
                } else {
                    end > start && owners[edge.from] == owners[hub]
                }
            })
            .max_by(|(first, _), (second, _)| {
                bundle_label_space(bundles, *first).total_cmp(&bundle_label_space(bundles, *second))
            })
            .expect("Visible forward hub bundle and backward return bundle")
            .0
    })
}

fn bundle_label_space(
    bundles: &[crate::projection::boundary_overview::Bundle],
    index: usize,
) -> f32 {
    let [x, y] = bundles[index].label;
    bundles
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != index)
        .map(|(_, other)| {
            ((other.label[0] - x).abs() / 54.0).max((other.label[1] - y).abs() / 22.0)
        })
        .fold(f32::INFINITY, f32::min)
}

fn exercise_saved_bundle(
    runtime: &mut Runtime<State>,
    index: usize,
    viewport: (f32, f32),
    path: &Path,
) {
    let label = runtime.state.canvas_geometry().bundle_label(index);
    frame_card(runtime, label, [420.0, 280.0], 1.0);
    let control = format!("boundary-bundle-{index}");
    click(runtime, &control);
    assert_eq!(runtime.state.expanded_boundary_bundle(), Some(index));
    assert_eq!(runtime.state.canvas_geometry().revision(), 0);
    assert!(!cards_moved(&runtime.state));
    capture_settled(runtime, viewport, path);
    click(runtime, &control);
    assert_eq!(runtime.state.expanded_boundary_bundle(), None);
}

fn detail_path(path: &Path, detail: &str) -> std::path::PathBuf {
    let stem = path.file_stem().unwrap().to_string_lossy();
    path.with_file_name(format!("{stem}-{detail}.png"))
}

fn capture_settled(runtime: &mut Runtime<State>, viewport: (f32, f32), path: &Path) {
    for _ in 0..30 {
        runtime.frame(1.0 / 60.0);
    }
    capture(runtime, viewport, path);
}

fn densest_class(graph: &crate::projection::GraphView) -> (usize, usize) {
    let owners = boundary_membership(graph);
    let mut neighbors = vec![std::collections::BTreeSet::new(); graph.nodes.len()];
    for edge in &graph.edges {
        if owners[edge.from].is_some() && owners[edge.from] == owners[edge.to] {
            neighbors[edge.from].insert(edge.to);
            neighbors[edge.to].insert(edge.from);
        }
    }
    let (index, related) = neighbors
        .iter()
        .enumerate()
        .max_by_key(|(_, set)| set.len())
        .unwrap();
    (index, related.len())
}

fn boundary_membership(graph: &crate::projection::GraphView) -> Vec<Option<usize>> {
    let mut owners = vec![None; graph.nodes.len()];
    for (index, boundary) in graph.boundary_boxes.iter().enumerate() {
        for &member in &boundary.members {
            owners[member] = Some(index);
        }
    }
    owners
}

fn switch_trace(runtime: &mut Runtime<State>, from: usize) {
    let state = &runtime.state;
    let graph = &state.graph_view;
    let owners = boundary_membership(graph);
    let neighbor = graph
        .edges
        .iter()
        .find_map(|edge| {
            (edge.from == from && edge.to != from && owners[edge.to] == owners[from])
                .then_some(edge.to)
        })
        .expect("The gateway calls a neighbor within the box");
    let key = graph.nodes[neighbor].key.clone();
    let geometry = state.canvas_geometry();
    let revision = geometry.revision();
    let anchor = state.nav.camera.screen(geometry.node_position(neighbor));
    let zoom = state.nav.camera.zoom;
    runtime.update(|state, _| state.trace_boundary_class(key));
    settle(runtime, |state| {
        let next = state.canvas_geometry().revision();
        next != 0 && next != revision
    });
    assert_screen_anchor(&runtime.state, neighbor, anchor, zoom);
}
