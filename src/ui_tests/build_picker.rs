//! Build selection through the production Rune view, input and overlay runtime.
use super::{click, wait_for};
use crate::{
    app::{State, TargetChoice},
    build_discovery::{Discovered, Output, Phase},
    discovery::BuildTarget,
    presentation::{Drawer, Overlay},
    scenes, view,
};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use std::sync::Arc;

fn runtime(size: (f32, f32), dark: bool) -> Runtime<State> {
    let mut state = State::fixture();
    scenes::install(&mut state);
    state.root = rune::TextEdit::new("/repo");
    state.runtime = Some(Arc::new(crate::runtime::Runtime {
        engine: "/nonexistent/build-picker-test-engine".into(),
        resources: "/nonexistent/build-picker-test-resources".into(),
        dot: "/nonexistent/build-picker-test-dot".into(),
    }));
    let mut runtime = Runtime::new(state, view::view, size, Env::new(dark, 1.0));
    runtime.on_key = Some(view::key);
    settle(&mut runtime);
    runtime
}

fn settle(runtime: &mut Runtime<State>) {
    for _ in 0..30 {
        runtime.frame(1.0 / 60.0);
    }
}

fn rect(runtime: &Runtime<State>, key: &str) -> [f32; 4] {
    runtime
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("Missing {key}"))
        .rect
}

fn choices(count: usize) -> Vec<TargetChoice> {
    (0..count)
        .map(|index| TargetChoice {
            target: BuildTarget {
                cargo: None,
                path: format!("/repo/module-{index}/App.csproj").into(),
                kind: "project".into(),
                language: "csharp".into(),
                label: format!("module-{index} / Application {index} (C# project)"),
            },
            selected: index % 2 == 0,
        })
        .collect()
}

fn ready(runtime: &mut Runtime<State>, count: usize) {
    runtime.update(move |state, _| {
        state.jobs.discovery.cancel();
        state.build_discovery.phase = Phase::Ready;
        state.targets = choices(count);
        state.ui.overlay = Some(Overlay::Builds);
    });
    settle(runtime);
}

fn press(runtime: &mut Runtime<State>, key: Key) {
    runtime.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(runtime);
}

#[test]
fn clicking_find_builds_opens_loading_and_completion_does_not_reopen_dismissed_modal() {
    let mut runtime = runtime((1050.0, 680.0), true);
    assert!(runtime.find("builds-scroll").is_none());
    click(&mut runtime, "find-builds");
    assert_eq!(runtime.state.ui.overlay, Some(Overlay::Builds));
    assert!(matches!(
        runtime.state.build_discovery.phase,
        Phase::Loading
    ));
    assert!(
        runtime
            .elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("Looking for build files…"))
    );
    press(&mut runtime, Key::Escape);
    assert_eq!(runtime.state.ui.overlay, None);
    runtime.state.jobs.discovery.request((), |_| Output {
        root: "/repo".into(),
        result: Ok(Discovered {
            canonical_root: "/repo".into(),
            targets: vec![],
        }),
    });
    runtime.poll = Some(crate::jobs::poll);
    wait_for(&mut runtime, |state| {
        matches!(state.build_discovery.phase, Phase::Ready)
    });
    assert_eq!(runtime.state.ui.overlay, None);
    assert!(runtime.find("build-picker").is_none());
}

#[test]
fn modal_selection_is_immediate_and_escape_returns_focus_to_button() {
    let mut runtime = runtime((1050.0, 680.0), true);
    click(&mut runtime, "find-builds");
    ready(&mut runtime, 3);
    click(&mut runtime, "build-1");
    assert!(runtime.state.targets[1].selected);
    assert_eq!(runtime.state.ui.overlay, Some(Overlay::Builds));
    press(&mut runtime, Key::Text(" ".into()));
    assert!(
        !runtime.state.targets[1].selected,
        "focused checkbox must toggle with Space"
    );
    press(&mut runtime, Key::Tab);
    press(&mut runtime, Key::Text(" ".into()));
    assert!(
        !runtime.state.targets[2].selected,
        "Tab must navigate to the next build checkbox"
    );
    press(&mut runtime, Key::Escape);
    assert_eq!(runtime.state.ui.overlay, None);
    assert!(
        runtime
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("project-picker-trigger") && e.focused)
    );
}

#[test]
fn manual_analysis_reviews_builds_without_committing_dismissed_edits() {
    let directory = tempfile::tempdir().unwrap();
    let mut runtime = runtime((1050.0, 680.0), true);
    runtime.state.store = Some(Arc::new(
        codecallnavigator::store::SqliteStore::open(directory.path()).unwrap(),
    ));
    runtime.state.project_open.folder = Some("/repo".into());
    ready(&mut runtime, 4);
    runtime.update(|state, _| {
        state.build_discovery.canonical_root = Some("/repo".into());
        state.targets[0].target.label = "Zulu".into();
        state.targets[0].selected = false;
        state.targets[1].target.label = "alpha".into();
        state.targets[2].target.path = "/repo/App.csproj".into();
        state.targets[3].target.path = "/repo/module-3/deeper/App.csproj".into();
        state.targets[3].target.label = "Aardvark".into();
    });
    press(&mut runtime, Key::Escape);
    let graph = runtime.state.graph.take();
    let committed = runtime.state.session().selected_targets;

    for (label, graph) in [("Generate graph", None), ("Refresh", graph)] {
        runtime.state.graph = graph;
        click(&mut runtime, "project-picker-trigger");
        settle(&mut runtime);
        assert!(runtime.elements().iter().any(|element| {
            element.key.as_deref() == Some("analyze") && element.label.as_deref() == Some(label)
        }));
        click(&mut runtime, "analyze");
        settle(&mut runtime);
        let [x, y, width, height] = rect(&runtime, "confirm-analysis");
        assert!(x >= 0.0 && y >= 0.0 && x + width <= 1050.0 && y + height <= 680.0);
        assert_manual_build_order(&runtime);
        assert!(!runtime.state.jobs.analysis.is_pending());
        replace_root_draft_selection(&mut runtime);
        assert_eq!(runtime.state.session().selected_targets, committed);
        if label == "Generate graph" {
            press(&mut runtime, Key::Escape);
        } else {
            click(&mut runtime, "cancel-analysis-confirmation");
            settle(&mut runtime);
        }
        assert!(runtime.find("confirm-analysis").is_none());
        assert!(runtime.elements().iter().any(|element| {
            element.key.as_deref() == Some("project-picker-trigger") && element.focused
        }));
        assert_eq!(runtime.state.session().selected_targets, committed);
        assert!(!runtime.state.jobs.analysis.is_pending());
    }
}

fn replace_root_draft_selection(runtime: &mut Runtime<State>) {
    click(runtime, "build-2");
    click(runtime, "confirm-analysis");
    assert!(runtime.find("confirm-analysis").is_some());
    assert!(!runtime.state.jobs.analysis.is_pending());
    click(runtime, "build-1");
    let Some(Overlay::ConfirmAnalysis(draft, _)) = &runtime.state.ui.overlay else {
        panic!("Expected analysis confirmation");
    };
    assert_eq!(draft.len(), 1);
    assert!(draft.contains(&runtime.state.targets[1].target.identity()));
}

fn assert_manual_build_order(runtime: &Runtime<State>) {
    let rows = ["build-2", "build-1", "build-0", "build-3"];
    assert!(
        rows.windows(2)
            .all(|pair| rect(runtime, pair[0])[1] < rect(runtime, pair[1])[1])
    );
}

#[test]
fn cargo_settings_are_editable_and_dismissal_keeps_saved_options() {
    let directory = tempfile::tempdir().unwrap();
    let mut runtime = runtime((1050.0, 680.0), true);
    runtime.state.store = Some(Arc::new(
        codecallnavigator::store::SqliteStore::open(directory.path()).unwrap(),
    ));
    runtime.state.project_open.folder = Some("/repo".into());
    ready(&mut runtime, 1);
    runtime.update(|state, _| {
        state.targets[0].target = BuildTarget {
            cargo: None,
            path: "/repo/Cargo.toml".into(),
            kind: "cargo".into(),
            language: "rust".into(),
            label: "Cargo.toml".into(),
        };
        state.review_analysis_builds();
    });
    settle(&mut runtime);
    click(&mut runtime, "cargo-features");
    press(&mut runtime, Key::Text("web, web, server".into()));
    click(&mut runtime, "cargo-default-features");
    let settings = runtime.state.ui.cargo_draft.settings().unwrap().unwrap();
    assert_eq!(settings.features, ["server", "web"]);
    assert!(settings.no_default_features);
    click(&mut runtime, "cargo-target");
    press(&mut runtime, Key::Text("targets/custom.json".into()));
    assert!(!runtime.state.can_confirm_analysis());
    press(&mut runtime, Key::Escape);
    assert!(runtime.state.session().cargo_options.is_none());
    assert!(!runtime.state.jobs.analysis.is_pending());
}

#[test]
fn close_outside_search_and_sidebar_dismiss_the_picker() {
    let mut runtime = runtime((1050.0, 680.0), true);
    ready(&mut runtime, 2);
    click(&mut runtime, "close-builds");
    assert_eq!(runtime.state.ui.overlay, None);
    ready(&mut runtime, 2);
    runtime.pointer_down(1030.0, 660.0);
    runtime.pointer_up(1030.0, 660.0);
    settle(&mut runtime);
    assert_eq!(runtime.state.ui.overlay, None);
    ready(&mut runtime, 2);
    runtime.update(|state, _| state.open_search());
    settle(&mut runtime);
    assert_eq!(runtime.state.ui.overlay, None);
    assert!(runtime.find("build-picker").is_none());
    runtime.update(|state, _| state.close_search());
    ready(&mut runtime, 2);
    runtime.update(|state, _| state.toggle_drawer(Drawer::Repository));
    settle(&mut runtime);
    assert_eq!(runtime.state.ui.overlay, None);
    assert!(runtime.find("build-picker").is_none());
}

#[test]
fn hover_summary_lists_only_selected_compact_names_and_hides_when_open() {
    let mut runtime = runtime((1050.0, 680.0), true);
    runtime.update(|state, _| state.targets.clear());
    settle(&mut runtime);
    click(&mut runtime, "project-picker-trigger");
    let help = |runtime: &Runtime<State>| {
        runtime
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("find-builds"))
            .unwrap()
            .help
    };
    assert_eq!(help(&runtime).as_deref(), Some("No builds selected"));
    runtime.update(|state, _| state.targets = choices(3));
    settle(&mut runtime);
    assert_eq!(
        help(&runtime).as_deref(),
        Some(
            "Selected builds:\nmodule-0 / Application 0 (C# project)\nmodule-2 / Application 2 (C# project)"
        )
    );
    ready(&mut runtime, 3);
    assert!(runtime.find("find-builds").is_none());
}

#[test]
fn scrollable_modal_fits_windows_and_leaves_explorer_space() {
    let output = std::env::var_os("CODECALLNAVIGATOR_BUILD_CAPTURES").map(std::path::PathBuf::from);
    for (size, dark, name) in [
        ((1420.0, 900.0), true, "builds-dark-1420.png"),
        ((1050.0, 680.0), false, "builds-light-1050.png"),
    ] {
        let mut runtime = runtime(size, dark);
        let button = rect(&runtime, "project-picker-trigger");
        let explorer = rect(&runtime, "explorer-refresh");
        assert!(
            explorer[1] < button[1] + 130.0,
            "inline builds still reserve sidebar height"
        );
        ready(&mut runtime, 60);
        let panel = rect(&runtime, "build-picker");
        assert!((panel[0] - button[0]).abs() < 1.0);
        assert!(panel[1] >= button[1] + button[3]);
        assert!(panel[2] <= 421.0 && panel[3] <= 481.0, "{panel:?}");
        assert!(
            panel[0] >= 0.0
                && panel[1] >= 0.0
                && panel[0] + panel[2] <= size.0
                && panel[1] + panel[3] <= size.1
        );
        let viewport = rect(&runtime, "builds-scroll");
        let first = rect(&runtime, "build-0");
        runtime.wheel(viewport[0] + 60.0, viewport[1] + 60.0, -400.0);
        settle(&mut runtime);
        assert!(rect(&runtime, "build-0")[1] < first[1]);
        assert_eq!(rect(&runtime, "builds-scroll"), viewport);
        assert_eq!(rect(&runtime, "build-picker"), panel);
        if let Some(output) = &output {
            super::project_explorer::capture(&mut runtime, size, &output.join(name));
        }
    }
}

#[test]
fn empty_and_failure_states_are_visible_inside_modal() {
    let mut runtime = runtime((1050.0, 680.0), true);
    ready(&mut runtime, 0);
    assert!(runtime.elements().iter().any(|e| {
        e.text
            .as_deref()
            .is_some_and(|t| t.starts_with("No builds found."))
    }));
    runtime.update(|state, _| {
        state.build_discovery.phase = Phase::Failed("Cannot inspect /repo".into())
    });
    settle(&mut runtime);
    assert!(
        runtime
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("build-picker-message")
                && e.text.as_deref() == Some("Cannot inspect /repo"))
    );
}

#[test]
fn resized_modal_stays_within_a_constrained_window() {
    let mut runtime = runtime((1050.0, 680.0), true);
    ready(&mut runtime, 50);
    runtime.set_viewport((600.0, 360.0), 1.0);
    settle(&mut runtime);
    let panel = rect(&runtime, "build-picker");
    assert!(panel[0] >= 0.0 && panel[1] >= 0.0, "{panel:?}");
    assert!(
        panel[0] + panel[2] <= 600.0 && panel[1] + panel[3] <= 360.0,
        "{panel:?}"
    );
    assert!(rect(&runtime, "builds-scroll")[3] > 40.0);
}

#[test]
fn keyboard_navigation_reveals_offscreen_builds_and_blocks_background_shortcuts() {
    let mut runtime = runtime((1050.0, 680.0), true);
    ready(&mut runtime, 60);
    click(&mut runtime, "build-0");
    for _ in 0..25 {
        press(&mut runtime, Key::Tab);
    }
    let focused = runtime
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("build-25"))
        .unwrap();
    assert!(focused.focused, "Tab must reach offscreen builds");
    assert!(
        focused.visible[3] >= focused.rect[3] - 1.0,
        "focused build must scroll into view: {:?} {:?}",
        focused.rect,
        focused.visible
    );
    press(&mut runtime, Key::Text(" ".into()));
    assert!(runtime.state.targets[25].selected);
    let navigation = serde_json::to_value(&runtime.state.nav).unwrap();
    runtime.state.back.push(Default::default());
    runtime.key(KeyEvent {
        key: Key::Left,
        mods: Mods {
            alt: true,
            ..Default::default()
        },
    });
    runtime.key(KeyEvent {
        key: Key::Command('f'),
        mods: Mods {
            cmd: true,
            logo: true,
            ..Default::default()
        },
    });
    settle(&mut runtime);
    assert_eq!(runtime.state.back.len(), 1);
    assert_eq!(
        serde_json::to_value(&runtime.state.nav).unwrap(),
        navigation
    );
    assert!(!runtime.state.search.open);
    assert_eq!(runtime.state.ui.overlay, Some(Overlay::Builds));
}
