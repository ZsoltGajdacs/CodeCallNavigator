//! Exercise the vertical-slice canvas with a real compiler graph and architecture report.
use super::super::{
    Key, KeyEvent, Mods, Runtime, State, analyze_existing, assert_overview_fits,
    boundary_card_geometry, capture_graph_view, click, configure_typescript_project, desktop,
    settle,
};
use crate::projection::{GraphView, boundary_overview::LayoutKind};
use codecallnavigator::{
    architecture::style::{Mode, Style},
    model::RelationshipKind::Call,
};
use std::{fs, path::Path};

const VERTICAL_SLICE: Mode = Mode::Explicit {
    style: Style::VerticalSlice,
};
const FEATURES: [(&str, &str); 3] = [
    ("cancel order", "CancelOrder"),
    ("place order", "PlaceOrder"),
    ("track order", "TrackOrder"),
];

pub(in crate::ui_tests::cli_backend) fn verify_vertical_slice() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    configure_orders(&root);
    let snapshot = analyze_existing(&root);
    let mut runtime = desktop(snapshot, &root);
    click(&mut runtime, "view-mode-trigger");
    click(&mut runtime, "option2");
    settle(&mut runtime, State::view_is_current);
    assert_mode(&runtime.state, Mode::Auto);
    assert_slice_geometry(&runtime.state.graph_view, true);

    click(&mut runtime, "boundary-style-trigger");
    click(&mut runtime, "option6");
    settle(&mut runtime, State::view_is_current);
    assert_mode(&runtime.state, VERTICAL_SLICE);
    assert_slice_geometry(&runtime.state.graph_view, true);
    assert_eq!(runtime.state.graph_view.nodes.len(), 10);

    click(&mut runtime, "fit");
    assert_overview_fits(&runtime.state);
    assert!(runtime.state.nav.camera.zoom >= crate::camera::OVERVIEW_DETAIL_ZOOM);
    capture_graph_view(&mut runtime, "vertical-slice-orders");
    click(&mut runtime, "zoom-in");
    runtime.pointer_move(20.0, 20.0);
    capture_graph_view(&mut runtime, "vertical-slice-orders-detail");
    click(&mut runtime, "fit");
    verify_shared_bundle(&mut runtime);
    verify_trace(&mut runtime);
    let view = &runtime.state.graph_view;
    let entry = card(view, "PlaceOrderEndpoint.ts");
    let handler = card(view, "PlaceOrderHandler.ts");
    let edge = view
        .edges
        .iter()
        .position(|edge| edge.from == entry && edge.to == handler)
        .unwrap();
    let group = view
        .boundary_boxes
        .iter()
        .find(|group| group.members.contains(&entry))
        .unwrap()
        .key
        .clone();
    super::super::boundary_selection::exercise_slice_connector(&mut runtime, edge);
    click(&mut runtime, &format!("graph-node-{handler}"));
    settle(&mut runtime, |state| {
        state.canvas_geometry().revision() != 0
    });
    super::super::boundary_selection::exercise_box(&mut runtime, &group);
    verify_relationship_filter(&mut runtime);
    super::functional_core::verify(&mut runtime);
}

fn assert_mode(state: &State, mode: Mode) {
    let summary = state.graph_view.architecture_summary.as_ref().unwrap();
    assert_eq!(state.nav.boundary_style, mode);
    assert_eq!(summary.selected, Some(Style::VerticalSlice), "{summary:?}");
    assert_eq!(
        state.graph_view.boundary_overview.as_ref().unwrap().layout,
        LayoutKind::VerticalSlice
    );
}

fn configure_orders(root: &Path) {
    configure_typescript_project(root);
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","types":[]},"include":["features/**/*.ts","shared/**/*.ts"]}"#,
    )
    .unwrap();
    super::functional_core::declare_order_roles(root);
    let shared = root.join("shared");
    fs::create_dir(&shared).unwrap();
    fs::write(
        shared.join("OrderDbContext.ts"),
        "export class OrderDbContext { static load(orderId: string): number { return orderId.length; } }",
    )
    .unwrap();
    for (name, prefix) in FEATURES {
        let feature = root.join("features").join(name);
        fs::create_dir_all(&feature).unwrap();
        fs::write(
            feature.join(format!("{prefix}Endpoint.ts")),
            format!(
                "import {{ {prefix}Handler }} from './{prefix}Handler';\nexport class {prefix}Endpoint {{ static execute(orderId: string): number {{ return {prefix}Handler.handle(orderId); }} }}"
            ),
        )
        .unwrap();
        fs::write(
            feature.join(format!("{prefix}Handler.ts")),
            format!(
                "import {{ {prefix}Rules }} from './{prefix}Rules';\nexport class {prefix}Handler {{ static handle(orderId: string): number {{ return {prefix}Rules.apply(orderId); }} }}"
            ),
        )
        .unwrap();
        fs::write(
            feature.join(format!("{prefix}Rules.ts")),
            format!(
                "import {{ OrderDbContext }} from '../../shared/OrderDbContext';\nexport class {prefix}Rules {{ static apply(orderId: string): number {{ return OrderDbContext.load(orderId); }} }}"
            ),
        )
        .unwrap();
    }
}

fn assert_slice_geometry(view: &GraphView, calls_visible: bool) {
    assert_eq!(view.boundary_boxes.len(), FEATURES.len());
    let mut right = 0.0;
    let shared = view
        .nodes
        .iter()
        .position(|node| node.label.ends_with("OrderDbContext.ts"));
    for (name, prefix) in FEATURES {
        let group = view
            .boundary_boxes
            .iter()
            .find(|group| group.name == name)
            .expect("The CLI recognized an Orders feature group");
        assert!(group.position[0] >= right);
        right = group.position[0] + group.size[0];
        let [entry, handler, member] =
            ["Endpoint", "Handler", "Rules"].map(|role| card(view, &format!("{prefix}{role}.ts")));
        assert_eq!(group.members.len(), 3);
        assert!(
            [entry, handler, member]
                .iter()
                .all(|node| group.members.contains(node))
        );
        assert!(view.nodes[entry].position[1] < view.nodes[handler].position[1]);
        assert!(view.nodes[entry].position[1] < view.nodes[member].position[1]);
        if calls_visible {
            assert!(view.nodes[handler].position[1] < view.nodes[member].position[1]);
        }
        if let Some(shared) = shared {
            assert!(!group.members.contains(&shared));
            assert!(view.nodes[shared].position[1] >= group.position[1] + group.size[1]);
        }
    }
}

fn card(view: &GraphView, filename: &str) -> usize {
    view.nodes
        .iter()
        .position(|node| node.label.ends_with(filename))
        .unwrap_or_else(|| panic!("Missing class card for {filename}"))
}

fn verify_shared_bundle(runtime: &mut Runtime<State>) {
    let view = &runtime.state.graph_view;
    let shared = card(view, "OrderDbContext.ts");
    let overview = view.boundary_overview.as_ref().unwrap();
    let index = overview
        .bundles
        .iter()
        .position(|bundle| {
            bundle.edges.iter().any(|&index| {
                let edge = &view.edges[index];
                edge.to == shared
                    && view.nodes[edge.from].label.ends_with("PlaceOrderRules.ts")
                    && edge.classification.kind == Call
                    && !edge.points.is_empty()
                    && !edge.snapshot_edges.is_empty()
            })
        })
        .expect("The compiler-backed call to shared storage has a routed bundle");
    let geometry = boundary_card_geometry(&runtime.state);
    let key = format!("boundary-bundle-{index}");
    click(runtime, &key);
    assert_eq!(runtime.state.expanded_boundary_bundle(), Some(index));
    assert_eq!(boundary_card_geometry(&runtime.state), geometry);
    click(runtime, &key);
    assert_eq!(runtime.state.expanded_boundary_bundle(), None);
}

fn verify_trace(runtime: &mut Runtime<State>) {
    let index = card(&runtime.state.graph_view, "PlaceOrderHandler.ts");
    let base = boundary_card_geometry(&runtime.state);
    let key = runtime.state.graph_view.nodes[index].key.clone();
    click(runtime, &format!("graph-node-{index}"));
    settle(runtime, |state| state.canvas_geometry().revision() != 0);
    assert_eq!(
        runtime.state.visual_selection.as_deref(),
        Some(key.as_str())
    );
    runtime.pointer_move(20.0, 20.0);
    capture_graph_view(runtime, "vertical-slice-orders-trace");
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.canvas_geometry().revision(), 0);
    assert!(runtime.state.visual_selection.is_none());
    for (index, (position, _)) in base
        .iter()
        .take(runtime.state.graph_view.nodes.len())
        .enumerate()
    {
        assert_eq!(
            runtime.state.canvas_geometry().node_position(index),
            *position
        );
    }
    assert_eq!(boundary_card_geometry(&runtime.state), base);
}

fn verify_relationship_filter(runtime: &mut Runtime<State>) {
    click(runtime, "graph-filters");
    click(runtime, "filter-calls");
    runtime.update(|state, _| state.close_overlay());
    settle(runtime, State::view_is_current);
    assert_mode(&runtime.state, VERTICAL_SLICE);
    assert_slice_geometry(&runtime.state.graph_view, false);
    assert!(
        runtime
            .state
            .graph_view
            .edges
            .iter()
            .all(|edge| edge.classification.kind != Call)
    );
}
