//! User-visible Rune Kit interactions, using the real runtime and production view.
#[path = "graph_studio_filters.rs"]
mod filters;
use super::{click, runtime};
use crate::{
    app::State,
    jobs,
    presentation::{Overlay, Section},
    scenes, view,
};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

fn settle(runtime: &mut Runtime<State>) {
    for _ in 0..60 {
        runtime.frame(1.0 / 60.0);
    }
}

fn press(runtime: &mut Runtime<State>, key: Key) {
    runtime.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(runtime);
}

fn narrow_runtime(max_panes: bool) -> Runtime<State> {
    let mut state = State::fixture();
    scenes::install(&mut state);
    if max_panes {
        state.ui.sidebar.set_width(400.0);
        state.ui.inspector.set_width(420.0);
    }
    let mut runtime = Runtime::new(state, view::view, (1050.0, 680.0), Env::new(true, 1.0));
    runtime.poll = Some(jobs::poll);
    runtime.on_key = Some(view::key);
    settle(&mut runtime);
    runtime
}

fn assert_visible(runtime: &Runtime<State>, key: &str) {
    let element = runtime
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("Missing {key}"));
    assert!(
        element.visible[2] >= element.rect[2] - 1.0 && element.visible[3] >= element.rect[3] - 1.0,
        "{key} is clipped: rect {:?}, visible {:?}",
        element.rect,
        element.visible
    );
    assert!(
        element.rect[0] >= 0.0 && element.rect[0] + element.rect[2] <= 1050.5,
        "{key} extends outside the window: {:?}",
        element.rect
    );
    assert!(
        element.visible[2] > 10.0 && element.visible[3] > 10.0,
        "{key} is not usable"
    );
}

#[test]
fn selected_relationship_shows_rule_source_construct_and_supporting_symbol() {
    use codecallnavigator::{
        flow::SourceSpan,
        graph::GraphIndex,
        model::{RelationshipEvidence, SourceSite},
    };
    use std::sync::Arc;
    let mut runtime = runtime();
    let mut data = runtime.state.graph.as_ref().unwrap().data.to_graph_data();
    let edge = &mut data.edges[0];
    let selected = edge.from;
    let supporting = data.nodes[edge.to as usize].id.clone();
    let signature = data.nodes[edge.to as usize].signature.clone();
    edge.evidence = vec![RelationshipEvidence {
        rule: "codecallnavigator.react.v1:react-event".into(),
        version: 1,
        semantics: "reference".into(),
        invocation: SourceSite {
            file: "/fixture/Page.tsx".into(),
            line: 12,
            column: Some(8),
            span: Some(SourceSpan { start: 40, end: 50 }),
        },
        registration: Some(SourceSite {
            file: "/fixture/Page.tsx".into(),
            line: 12,
            column: None,
            span: None,
        }),
        supporting_symbols: vec![supporting],
        channel: Some("onClick".into()),
        qualifiers: std::collections::BTreeMap::from([(
            "spring.condition".into(),
            "#event.enabled".into(),
        )]),
    }];
    runtime.state.graph = Some(Arc::new(GraphIndex::new(Arc::new(data)).unwrap()));
    runtime
        .state
        .select_method(selected, crate::graph_interaction::SelectionAction::Inspect);
    runtime.state.selected_edge = Some(0);
    settle(&mut runtime);
    if !runtime.state.ui.section_open(Section::Relationships) {
        click(&mut runtime, "relationships-section");
        settle(&mut runtime);
    }
    let elements = runtime.elements();
    for label in [
        "Rule: codecallnavigator.react.v1:react-event · v1".to_string(),
        "Semantics: reference".into(),
        "Evidence site: /fixture/Page.tsx:12:8 · bytes 40..50".into(),
        "Registration: /fixture/Page.tsx:12".into(),
        "Channel: onClick".into(),
        "spring.condition: #event.enabled".into(),
        format!("Supporting symbol: {signature}"),
    ] {
        assert!(
            elements
                .iter()
                .any(|element| element.text.as_deref() == Some(&label)),
            "Missing evidence detail: {label}"
        );
    }
}

#[test]
fn minimum_window_keeps_graph_controls_visible_without_toolbar_scrolling() {
    for max_panes in [false, true] {
        let mut runtime = narrow_runtime(max_panes);
        runtime.update(|s, _| {
            s.graph_view.pages = 3;
            s.root = rune::TextEdit::new("LongProjectDirectoryName".repeat(8));
            let mut data = s.graph.as_ref().unwrap().data.to_graph_data();
            let node = &mut data.nodes[0];
            node.container = "LongContainerName".repeat(8);
            node.label = "LongFunctionName".repeat(8);
            s.nav.selected = Some(node.id.clone());
            s.graph = Some(std::sync::Arc::new(
                codecallnavigator::graph::GraphIndex::new(std::sync::Arc::new(data)).unwrap(),
            ));
        });
        settle(&mut runtime);
        for key in [
            "graph-filters",
            "overview",
            "compare-flows",
            "collapse-all",
            "open-search",
            "project-picker-trigger",
            "view-mode-trigger",
            "depth-trigger",
            "next-page",
            "zoom-out",
            "fit",
            "zoom-in",
        ] {
            assert_visible(&runtime, key);
        }
        assert!(
            runtime.find("direction").is_none(),
            "Focused neighborhoods show callers above and callees below without a direction choice"
        );
        assert_navigation_actions_in_one_row(&runtime);
        click(&mut runtime, "compare-flows");
        assert!(runtime.state.flow_comparison.controls.visible);
        click(&mut runtime, "comparison-close");
        click(&mut runtime, "overview");
        settle(&mut runtime);
        assert!(runtime.state.nav.focus.is_none());
        assert_visible(&runtime, "direction");
        runtime.update(|s, _| {
            s.nav.expanded.insert("fixture/project/Start".into());
        });
        click(&mut runtime, "collapse-all");
        assert!(runtime.state.nav.expanded.is_empty());
        let before = runtime.state.nav.camera.zoom;
        click(&mut runtime, "zoom-in");
        assert!(runtime.state.nav.camera.zoom > before);
    }
}

fn assert_navigation_actions_in_one_row(runtime: &Runtime<State>) {
    let actions = ["overview", "compare-flows", "collapse-all"];
    for pair in actions.windows(2) {
        let left = element(runtime, pair[0]).rect;
        let right = element(runtime, pair[1]).rect;
        assert_eq!(left[1], right[1], "{pair:?} must share a row");
        assert!(left[0] + left[2] <= right[0], "{pair:?} must not overlap");
    }
}

#[test]
fn repository_activity_rail_collapses_without_navigating_the_graph() {
    let mut runtime = runtime();
    let nav = serde_json::to_value(&runtime.state.nav).unwrap();
    let revision = runtime.state.revision;
    assert!(runtime.find("drawer-search").is_none());
    click(&mut runtime, "drawer-repository");
    settle(&mut runtime);
    assert!(!runtime.state.ui.sidebar.is_open());
    assert!(runtime.find("graph-filters").is_some());
    assert_eq!(serde_json::to_value(&runtime.state.nav).unwrap(), nav);
    assert_eq!(runtime.state.revision, revision);
}

#[test]
fn command_f_reopens_search_and_focuses_the_actual_editor() {
    let mut runtime = runtime();
    runtime.on_key = Some(view::key);
    click(&mut runtime, "drawer-repository");
    settle(&mut runtime);
    assert!(!runtime.state.ui.sidebar.is_open());
    runtime.key(KeyEvent {
        key: Key::Command('f'),
        mods: Mods {
            cmd: true,
            logo: true,
            ..Default::default()
        },
    });
    settle(&mut runtime);
    assert!(runtime.state.search.open);
    assert!(!runtime.state.ui.sidebar.is_open());
    let input = runtime
        .elements()
        .into_iter()
        .find(|e| {
            e.key.as_deref() == Some("input")
                && e.label.as_deref() == Some("Search classes and methods")
        })
        .unwrap();
    assert!(
        input.focused,
        "Cmd-F must focus the actual editor, not only its backing state"
    );
}

#[test]
fn kit_checkbox_changes_graph_filter_and_inspector_disclosure_hides_only_its_section() {
    let mut runtime = runtime();
    assert!(!runtime.state.nav.filter.include_tests);
    click(&mut runtime, "filter-tests");
    assert!(runtime.state.nav.filter.include_tests);
    runtime.update(|state, _| state.close_overlay());
    runtime.update(|state, _| {
        state.select_method(0, crate::graph_interaction::SelectionAction::Inspect);
    });
    settle(&mut runtime);
    assert!(runtime.find("path-from").is_none());
    click(&mut runtime, "path-section/trigger");
    settle(&mut runtime);
    assert!(runtime.find("path-from").is_some());
    click(&mut runtime, "path-section/trigger");
    settle(&mut runtime);
    assert!(!runtime.state.ui.section_open(Section::Path));
    assert!(runtime.find("path-from").is_none());
    assert!(runtime.find("view-selected-source").is_some());
    click(&mut runtime, "path-section/trigger");
    settle(&mut runtime);
    assert!(runtime.find("path-from").is_some());
}

#[test]
fn depth_select_changes_real_neighborhood_and_escape_dismisses_before_overview() {
    let mut runtime = runtime();
    runtime.on_key = Some(view::key);
    let focus = runtime.state.nav.focus.clone();
    click(&mut runtime, "depth-trigger");
    settle(&mut runtime);
    assert_eq!(runtime.state.ui.overlay, Some(Overlay::Depth));
    press(&mut runtime, Key::Escape);
    assert_eq!(runtime.state.ui.overlay, None);
    assert_eq!(runtime.state.nav.focus, focus);
    click(&mut runtime, "depth-trigger");
    settle(&mut runtime);
    click(&mut runtime, "option1");
    settle(&mut runtime);
    assert_eq!(runtime.state.nav.depth, 2);
    assert_eq!(runtime.state.ui.overlay, None);
    press(&mut runtime, Key::Escape);
    assert!(runtime.state.nav.focus.is_none());
}

#[test]
fn kit_pane_drag_and_visibility_preserve_camera_and_persist_preferences() {
    let mut runtime = runtime();
    let camera = runtime.state.nav.camera.clone();
    let revision = runtime.state.revision;
    let (x, y) = runtime.find("sidebar-grip").unwrap();
    runtime.pointer_down(x, y);
    runtime.pointer_move(x + 40.0, y);
    runtime.pointer_up(x + 40.0, y);
    settle(&mut runtime);
    assert_eq!(runtime.state.ui.sidebar.width(), 320.0);
    click(&mut runtime, "toggle-inspector");
    settle(&mut runtime);
    assert!(!runtime.state.ui.inspector.is_open());
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
    assert_eq!(runtime.state.revision, revision);
    let session: crate::navigation::SavedSession =
        serde_json::from_value(serde_json::to_value(runtime.state.session()).unwrap()).unwrap();
    assert_eq!(session.presentation.sidebar_width, 320.0);
    assert!(!session.presentation.inspector_open);
}

#[test]
fn disabled_kit_analysis_control_does_not_start_work() {
    let mut runtime = runtime();
    assert!(runtime.state.store.is_none());
    assert!(runtime.state.targets.is_empty());
    click(&mut runtime, "analyze");
    assert!(!runtime.state.analyzing);
    assert!(!runtime.state.jobs.analysis.is_pending());
}

#[test]
fn view_select_supports_keyboard_navigation_and_activation() {
    let mut runtime = runtime();
    runtime.on_key = Some(view::key);
    click(&mut runtime, "view-mode-trigger");
    press(&mut runtime, Key::Down);
    press(&mut runtime, Key::Down);
    press(&mut runtime, Key::Enter);
    assert_eq!(
        runtime.state.nav.view,
        crate::navigation::ViewMode::EntryPoints
    );
}

#[test]
fn a_search_result_reveals_a_method_hidden_by_graph_filters() {
    let mut runtime = runtime();
    runtime.update(|s, _| {
        s.open_search();
        s.search.input = rune::TextEdit::new("OrderTest");
        s.set_search_tab(crate::search::Tab::Symbols(
            codecallnavigator::search::SearchCategory::Methods,
        ));
        s.request_search();
    });
    super::wait_for(&mut runtime, |state| !state.search.hits().is_empty());
    assert!(!runtime.state.nav.filter.include_tests);
    let result = runtime
        .elements()
        .into_iter()
        .find(|e| {
            e.role == "option"
                && e.label
                    .as_deref()
                    .is_some_and(|label| label.starts_with("Method · "))
        })
        .unwrap();
    let (x, y) = (
        result.visible[0] + result.visible[2] / 2.0,
        result.visible[1] + result.visible[3] / 2.0,
    );
    runtime.pointer_down(x, y);
    runtime.pointer_up(x, y);
    settle(&mut runtime);
    assert!(runtime.state.nav.filter.include_tests);
    assert_eq!(runtime.state.selected(), Some(5));
    assert!(
        runtime
            .state
            .graph_view
            .nodes
            .iter()
            .any(|node| node.member == Some(5))
    );
}

fn drag_pane(runtime: &mut Runtime<State>, key: &str, delta: f32) {
    let (x, y) = runtime.find(key).unwrap();
    runtime.pointer_down(x, y);
    runtime.pointer_move(x + delta, y);
    runtime.pointer_up(x + delta, y);
    settle(runtime);
}

#[test]
fn live_pane_drags_keep_controls_inside_the_minimum_window() {
    let mut runtime = narrow_runtime(false);
    let camera = runtime.state.nav.camera.clone();
    let revision = runtime.state.revision;
    drag_pane(&mut runtime, "sidebar-grip", 180.0);
    drag_pane(&mut runtime, "inspector-grip", -180.0);
    let shown = runtime.state.ui.sidebar.shown_width() + runtime.state.ui.inspector.shown_width();
    assert!(
        shown <= 1050.0 - 48.0 - 448.0,
        "Live pane resizing consumed graph space: {shown}"
    );
    for key in ["view-mode-trigger", "depth-trigger", "zoom-in", "fit"] {
        assert_visible(&runtime, key);
    }
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
    assert_eq!(runtime.state.revision, revision);
    assert!(runtime.find("direction").is_none());
    click(&mut runtime, "overview");
    settle(&mut runtime);
    assert_visible(&runtime, "direction");
}

fn element(runtime: &Runtime<State>, key: &str) -> rune::ElementInfo {
    runtime
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("Missing {key}"))
}

fn assert_inside(inner: [f32; 4], outer: [f32; 4], padding: f32) {
    assert!(
        inner[0] >= outer[0] + padding - 0.5
            && inner[0] + inner[2] <= outer[0] + outer[2] - padding + 0.5,
        "Content {:?} exceeds pane {:?} padding {padding}",
        inner,
        outer
    );
}

#[test]
fn drawer_fields_and_long_inspector_signatures_stay_inside_their_panes() {
    let mut runtime = narrow_runtime(false);
    let drawer = element(&runtime, "drawer").rect;
    assert_inside(element(&runtime, "explorer-refresh").rect, drawer, 12.0);
    click(&mut runtime, "open-search");
    settle(&mut runtime);
    let modal = element(&runtime, "search-dialog").rect;
    assert_inside(element(&runtime, "search").rect, modal, 16.0);
    click(&mut runtime, "close-search");
    settle(&mut runtime);
    let signature = format!(
        "execute({}) -> reactor.core.publisher.Mono<Void>",
        "com.example.application.really.long.package.ExtractionContext".repeat(4)
    );
    runtime.update(|state, _| {
        let mut data = state.graph.as_ref().unwrap().data.to_graph_data();
        data.nodes[0].signature = signature.clone();
        state.graph = Some(std::sync::Arc::new(
            codecallnavigator::graph::GraphIndex::new(std::sync::Arc::new(data)).unwrap(),
        ));
        state.select_method(0, crate::graph_interaction::SelectionAction::Inspect);
    });
    settle(&mut runtime);
    let inspector = element(&runtime, "inspector-pane").rect;
    let signature_text = runtime
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some(&signature))
        .unwrap();
    assert_inside(signature_text.rect, inspector, 16.0);
    assert!(
        signature_text.rect[3] > 36.0,
        "Long signature should wrap into readable lines"
    );
}

#[test]
fn system_appearance_switch_rethemes_the_live_workspace_without_losing_search() {
    let mut runtime = narrow_runtime(false);
    click(&mut runtime, "open-search");
    settle(&mut runtime);
    let dark_canvas = element(&runtime, "graph-canvas").fill;
    runtime.set_system_dark(false);
    settle(&mut runtime);
    assert_ne!(element(&runtime, "graph-canvas").fill, dark_canvas);
    assert!(runtime.state.search.open);
    assert_visible(&runtime, "search");
    assert_visible(&runtime, "toggle-inspector");
    assert_visible(&runtime, "overview");
    runtime.set_system_dark(true);
    settle(&mut runtime);
    assert_eq!(element(&runtime, "graph-canvas").fill, dark_canvas);
    assert!(
        runtime
            .elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("CodeCallNavigator") && e.visible[2] > 10.0)
    );
}

#[test]
fn reduced_motion_pane_collapse_snaps_width_and_keeps_controls_reachable() {
    let mut runtime = narrow_runtime(false);
    runtime.set_system_reduced_motion(true);
    settle(&mut runtime);
    let camera = runtime.state.nav.camera.clone();
    click(&mut runtime, "drawer-repository");
    assert!(!runtime.state.ui.sidebar.is_open());
    assert!(
        element(&runtime, "sidebar-pane").rect[2] < 1.0,
        "Reduced motion should snap pane width instead of sliding it"
    );
    assert_visible(&runtime, "overview");
    assert_visible(&runtime, "toggle-inspector");
    click(&mut runtime, "open-search");
    settle(&mut runtime);
    assert!(!runtime.state.ui.sidebar.is_open());
    assert_visible(&runtime, "search");
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
}

#[test]
fn empty_workspace_shows_discovery_progress_and_a_real_directory_error() {
    let directory = tempfile::tempdir().unwrap();
    let mut runtime = Runtime::new(
        State::fixture(),
        view::view,
        (1050.0, 680.0),
        Env::new(true, 1.0),
    );
    settle(&mut runtime);
    assert!(runtime.elements().iter().any(|e| e.text.as_deref()
        == Some("See how your application connects")
        && e.visible[2] > 10.0));
    runtime.update(|state, _| {
        state.root =
            rune::TextEdit::new(directory.path().join("missing-project").to_string_lossy());
        state.open_project(state.root.text.clone());
    });
    // Render the actual queued discovery's progress before polling its result.
    settle(&mut runtime);
    assert_eq!(
        element(&runtime, "status-message").text.as_deref(),
        Some("Finding build targets…")
    );
    runtime.poll = Some(jobs::poll);
    super::wait_for(&mut runtime, |state| !state.warning.is_empty());
    settle(&mut runtime);
    let error = element(&runtime, "status-message");
    assert_eq!(error.text.as_deref(), Some(runtime.state.warning.as_str()));
    assert!(error.visible[2] > 10.0 && error.visible[3] > 10.0);
    click(&mut runtime, "project-picker-trigger");
    assert_visible(&runtime, "choose-folder");
    assert_visible(&runtime, "find-builds");
}

#[test]
fn long_project_titles_keep_toolbar_controls_visible_at_minimum_width() {
    let mut runtime = narrow_runtime(false);
    let title = "long-project-name-".repeat(12);
    let path = format!("/projects/{title}");
    let mut data = runtime.state.graph.as_ref().unwrap().data.to_graph_data();
    data.roots = vec![path.clone()];
    runtime.state.graph = Some(std::sync::Arc::new(
        codecallnavigator::graph::GraphIndex::new(std::sync::Arc::new(data)).unwrap(),
    ));
    runtime.state.root = rune::TextEdit::new(&path);
    runtime.invalidate();
    settle(&mut runtime);
    let picker = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("project-picker-trigger"))
        .unwrap();
    assert_eq!(picker.label.as_deref(), Some(title.as_str()));
    assert!(
        picker.rect[2] <= 245.0,
        "Project picker must bound its visible title: {:?}",
        picker.rect
    );
    for key in [
        "project-picker-trigger",
        "drawer-repository",
        "open-search",
        "graph-filters",
        "toggle-inspector",
    ] {
        assert_visible(&runtime, key);
    }
}

// The real runtime is required to prove listbox arrow routing and clipped layout,
// which pure presentation tests cannot observe.
#[test]
fn neighbor_rows_preserve_keyboard_navigation_and_bound_long_labels() {
    let mut runtime = narrow_runtime(false);
    let name = "veryLongCallerMethodName".repeat(12);
    runtime.update(|state, _| {
        let mut data = state.graph.as_ref().unwrap().data.to_graph_data();
        data.nodes[1].label = name.clone();
        state.graph = Some(std::sync::Arc::new(
            codecallnavigator::graph::GraphIndex::new(std::sync::Arc::new(data)).unwrap(),
        ));
        state.select_method(2, crate::graph_interaction::SelectionAction::Inspect);
    });
    settle(&mut runtime);
    let callers = runtime.state.neighbors.0.clone();
    assert!(callers.len() >= 2);
    let first = format!("neighbor-true-{}", callers[0]);
    let second = format!("neighbor-true-{}", callers[1]);
    assert_eq!(element(&runtime, "neighbor-list-true").role, "listbox");
    let row = element(&runtime, &first);
    assert_eq!(row.role, "option");
    assert!(
        row.label
            .as_deref()
            .unwrap()
            .contains("fixture/LoadOrder.cs:1")
    );
    let title = runtime
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some(&name))
        .unwrap();
    assert_inside(title.rect, row.rect, 8.0);
    let focus_key = first.clone();
    runtime.update(move |_, tx| tx.focus(focus_key, false));
    settle(&mut runtime);
    assert!(element(&runtime, &first).focused);
    // Rune first reveals the highlight on pointer-focused rows, then traverses.
    press(&mut runtime, Key::Down);
    assert!(element(&runtime, &first).focused);
    press(&mut runtime, Key::Down);
    assert!(
        element(&runtime, &second).focused,
        "Arrow keys traverse the neighbor list after revealing its keyboard highlight"
    );
    press(&mut runtime, Key::Enter);
    assert_eq!(runtime.state.selected(), Some(callers[1]));
}
