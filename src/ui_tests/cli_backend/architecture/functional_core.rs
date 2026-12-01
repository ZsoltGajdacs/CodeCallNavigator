//! Inspect declared roles with the compiler snapshot already used by the Orders journey.
use super::super::{
    Key, KeyEvent, Mods, Runtime, State, assert_overview_fits,
    assert_shell_frame_below_style_panel, boundary_card_geometry, capture_graph_view, click,
    settle,
};
use crate::projection::boundary_overview::LayoutKind;
use codecallnavigator::{
    architecture::style::{DECLARATION_PATH, IMPERATIVE_SHELL_ROLE, Mode, Style},
    model::RelationshipKind::Call,
};
use std::{fs, path::Path};

const STYLE: Style = Style::FunctionalCoreImperativeShell;

pub(super) fn declare_order_roles(root: &Path) {
    let declaration = root.join(DECLARATION_PATH);
    fs::create_dir_all(declaration.parent().unwrap()).unwrap();
    fs::write(
        declaration,
        "version: 1\ncore: [features]\nshell: [shared]\n",
    )
    .unwrap();
}

pub(super) fn verify(runtime: &mut Runtime<State>) {
    click(runtime, "graph-filters");
    click(runtime, "filter-calls");
    runtime.update(|state, _| state.close_overlay());
    settle(runtime, State::view_is_current);

    let auto_available = runtime
        .state
        .graph_view
        .architecture_summary
        .as_ref()
        .unwrap()
        .auto_available;
    let index = Style::ALL.iter().position(|&style| style == STYLE).unwrap();
    let option = index + 1 + usize::from(auto_available);
    click(runtime, "boundary-style-trigger");
    let (x, y) = runtime.find("boundary-style-scroll-area").unwrap();
    runtime.set_wheel_glide(false);
    runtime.wheel(x, y, -600.0);
    runtime.frame(1.0 / 60.0);
    click(runtime, &format!("option{option}"));
    settle(runtime, |state| {
        state.view_is_current() && state.nav.boundary_style == Mode::Explicit { style: STYLE }
    });
    let shell_key = assert_layout(runtime);
    click(runtime, "fit");
    assert_overview_fits(&runtime.state);
    assert_shell_frame_below_style_panel(runtime);
    capture_graph_view(runtime, "functional-core-declared");
    verify_trace(runtime);
    super::super::boundary_selection::exercise_box(runtime, &shell_key);

    click(runtime, "graph-filters");
    click(runtime, "filter-calls");
    runtime.update(|state, _| state.close_overlay());
    settle(runtime, State::view_is_current);
    assert!(
        runtime
            .state
            .graph_view
            .edges
            .iter()
            .all(|edge| edge.classification.kind != Call)
    );
    assert_eq!(
        runtime
            .state
            .graph_view
            .boundary_overview
            .as_ref()
            .unwrap()
            .layout,
        LayoutKind::FunctionalCoreImperativeShell
    );
}

fn assert_layout(runtime: &Runtime<State>) -> String {
    let view = &runtime.state.graph_view;
    let summary = view.architecture_summary.as_ref().unwrap();
    assert_eq!(summary.selected, Some(STYLE), "{summary:?}");
    assert!(summary.message.contains("purity unverified"), "{summary:?}");
    assert_eq!(
        view.boundary_overview.as_ref().unwrap().layout,
        LayoutKind::FunctionalCoreImperativeShell
    );
    let [first, second] = view.boundary_boxes.as_slice() else {
        panic!("Expected two roles");
    };
    let (shell, core) = if first.name == IMPERATIVE_SHELL_ROLE {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(shell.name, IMPERATIVE_SHELL_ROLE);
    assert!(shell.position[1] + shell.size[1] < core.position[1]);
    assert!(view.edges.iter().any(|edge| {
        core.members.contains(&edge.from)
            && shell.members.contains(&edge.to)
            && edge.classification.kind == Call
    }));
    shell.key.clone()
}

fn verify_trace(runtime: &mut Runtime<State>) {
    let base = boundary_card_geometry(&runtime.state);
    let frame = runtime.state.canvas_geometry().shell_frame();
    let index = runtime
        .state
        .graph_view
        .nodes
        .iter()
        .position(|node| node.label.ends_with("PlaceOrderHandler.ts"))
        .unwrap();
    click(runtime, &format!("graph-node-{index}"));
    settle(runtime, |state| state.canvas_geometry().revision() != 0);
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.canvas_geometry().revision(), 0);
    assert_eq!(runtime.state.canvas_geometry().shell_frame(), frame);
    assert_eq!(boundary_card_geometry(&runtime.state), base);
}
