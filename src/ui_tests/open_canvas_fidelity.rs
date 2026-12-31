//! Native paint evidence and focused bounds checks for the Open Canvas workspace.
//!
//! Explicit visual inputs exercise production presentation, Graphviz, real temporary
//! source files and the explorer. They do not represent analyzer success. Metal
//! captures prove rendering; they do not certify physical-window presentation.
use super::{click, project_explorer::capture};
use crate::{app::State, freshness_workspace, jobs, source_popup::Contents, view};
use codecallnavigator::{artifact::verification::InputStatus, graph::GraphIndex};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use std::{fs, path::Path, sync::Arc, time::Duration};

#[test]
fn blood_palette_matches_light_and_dark_rune_roles() {
    use crate::theme;

    let mut expected = Vec::new();
    for dark in [false, true] {
        let kit = theme::kit(dark);
        let c = kit.c;
        let boundary = theme::BoundaryBoxColors::overview(&kit);
        let checked = kit
            .metrics
            .checkbox
            .unwrap_or_else(|| rune_kit::CheckboxColors::kit(&kit));
        assert_eq!(
            (checked.fill, checked.border, checked.mark),
            (c.layer_01, c.std_border, c.text_muted)
        );
        for (role, color) in [
            ("bg_base", c.bg_base),
            ("text_base", c.text_base),
            ("text_muted", c.text_muted),
            ("text_faint", c.text_faint),
            ("text_accent", c.text_accent),
            ("layer_01", c.layer_01),
            ("layer_02", c.layer_02),
            ("layer_03", c.layer_03),
            ("layer_04", c.layer_04),
            ("border_base", c.border_base),
            ("border_focus", c.border_focus),
            ("border_muted", c.border_muted),
            ("border_strong", c.border_strong),
            ("hover", c.hover),
            ("pressed", c.pressed),
            ("surface_raised", c.surface_raised),
            ("surface_raised_hover", c.surface_raised_hover),
            ("surface_disabled", c.surface_disabled),
            ("border_disabled", c.border_disabled),
            ("border_hover", c.border_hover),
            ("border_active", c.border_active),
            ("danger_fg", c.danger.fg),
            ("warning_fg", c.warning.fg),
            ("success_fg", c.success.fg),
            ("danger_bg", c.danger.bg),
            ("danger_border", c.danger.border),
            ("canvas", theme::canvas(&kit)),
            ("card", theme::card_surface(&kit, false, false)),
            ("selected_card", theme::card_surface(&kit, true, false)),
            ("boundary_outline", boundary.outline),
            ("boundary_fill", boundary.fill),
            ("boundary_connector", theme::boundary_connector(&kit)),
            ("uncertain", theme::uncertain(&kit)),
            ("callback", theme::callback(&kit)),
            ("scrim", c.scrim),
            ("border_weak", c.border_weak),
            ("std_border", c.std_border),
        ] {
            // Rune encodes linear RGB to sRGB and preserves straight alpha.
            expected.push(format!("        {role}: 0x{}", &color.hex()[1..]));
        }
    }

    let actual: Vec<_> = include_str!("../../blood/ui/palette.blood")
        .lines()
        .filter(|line| line.contains(": 0x"))
        .map(|line| line.strip_suffix(',').unwrap_or(line))
        .collect();
    assert!(
        actual == expected,
        "Expected Blood roles in light then dark order:\n{},",
        expected.join(",\n")
    );
}

struct Fixture {
    runtime: Runtime<State>,
    _directory: tempfile::TempDir,
}

impl Fixture {
    fn new(size: (f32, f32), dark: bool) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("Example-project");
        fs::create_dir_all(root.join("src")).unwrap();
        let source = root.join("src/ContractMigration.java");
        fs::write(
            &source,
            "class ContractMigration {\n    void submit(Request request) {\n        validate(request);\n        save(request);\n    }\n}\n",
        )
        .unwrap();
        fs::write(root.join("README.md"), "Explicit visual fixture\n").unwrap();
        let mut state = State::fixture();
        crate::traversal_scenes::methods(&mut state);
        assert!(state.warning.is_empty(), "{}", state.warning);
        state.scene = true;
        state.root = rune::TextEdit::new(root.to_string_lossy());
        let mut data = state.graph.as_ref().unwrap().data.to_graph_data();
        for node in &mut data.nodes {
            node.file = source.to_string_lossy().into_owned();
            node.line = 2;
        }
        state.graph = Some(Arc::new(GraphIndex::new(Arc::new(data)).unwrap()));
        state.status =
            "Explicit UI fixture · real files and Graphviz · no analyzer executed".into();
        state.refresh_neighbors();
        let mut runtime = Runtime::new(state, view::view, size, Env::new(dark, 1.0));
        runtime.poll = Some(jobs::poll);
        runtime.on_key = Some(view::key);
        let mut fixture = Self {
            runtime,
            _directory: directory,
        };
        fixture.settle();
        fixture
    }

    fn settle(&mut self) {
        for _ in 0..60 {
            self.runtime.frame(1.0 / 60.0);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn escape(&mut self) {
        self.runtime.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        self.settle();
    }

    fn save(&mut self, output: &Path, name: &str, size: (f32, f32)) {
        capture(&mut self.runtime, size, &output.join(format!("{name}.png")));
        let tree: Vec<_> = self
            .runtime
            .elements()
            .into_iter()
            .map(|element| {
                serde_json::json!({
                    "key": element.key,
                    "role": element.role,
                    "label": element.label,
                    "text": element.text,
                    "rect": element.rect,
                    "visible": element.visible,
                })
            })
            .collect();
        fs::write(
            output.join(format!("{name}.tree.json")),
            serde_json::to_vec_pretty(&tree).unwrap(),
        )
        .unwrap();
    }

    fn open_source(&mut self) {
        click(&mut self.runtime, "view-selected-source");
        self.wait_source();
        assert!(self.runtime.state.source_popup.interaction.pinned);
        self.assert_source_anchor();
    }

    fn hover_source(&mut self) {
        let selected = self.runtime.state.selected().unwrap();
        let index = self
            .runtime
            .state
            .graph_view
            .nodes
            .iter()
            .position(|node| node.member == Some(selected))
            .unwrap();
        let navigation = serde_json::to_value(&self.runtime.state.nav).unwrap();
        let history = self.runtime.state.back.len();
        let (x, y) = self.runtime.find(&format!("graph-node-{index}")).unwrap();
        self.runtime.pointer_move(x, y);
        self.wait_source();
        assert!(!self.runtime.state.source_popup.interaction.pinned);
        assert_eq!(
            serde_json::to_value(&self.runtime.state.nav).unwrap(),
            navigation
        );
        assert_eq!(self.runtime.state.back.len(), history);
        self.assert_source_anchor();
    }

    fn assert_source_anchor(&self) {
        let popup = rect(&self.runtime, "source-popup");
        let canvas = rect(&self.runtime, "graph-canvas");
        assert!(
            popup[1] >= canvas[1] - 0.5,
            "Preview covers toolbar: {popup:?}"
        );
        assert_inside(
            popup,
            [
                0.0,
                0.0,
                self.runtime.state.source_popup.interaction.window[0],
                self.runtime.state.source_popup.interaction.window[1],
            ],
            "Source preview",
        );
        match &self
            .runtime
            .state
            .source_popup
            .active
            .as_ref()
            .unwrap()
            .contents
        {
            Contents::Source(source) => assert!(source.text.contains("class ContractMigration")),
            _ => panic!("Preview must contain the actual temporary Java source"),
        }
    }

    fn wait_source(&mut self) {
        for _ in 0..200 {
            self.runtime.frame(1.0 / 60.0);
            if matches!(
                self.runtime
                    .state
                    .source_popup
                    .active
                    .as_ref()
                    .map(|p| &p.contents),
                Some(Contents::Source(_))
            ) {
                self.settle();
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("The production source loader did not read the temporary Java file");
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

fn assert_inside(inner: [f32; 4], outer: [f32; 4], description: &str) {
    assert!(
        inner[2] > 0.0
            && inner[3] > 0.0
            && inner[0] >= outer[0] - 0.5
            && inner[1] >= outer[1] - 0.5
            && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
            && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5,
        "{description}: {inner:?} outside {outer:?}"
    );
}

fn assert_workspace_bounds(runtime: &Runtime<State>, size: (f32, f32)) {
    let window = [0.0, 0.0, size.0, size.1];
    for key in [
        "workspace-action-band",
        "project-picker-trigger",
        "open-search",
        "graph-filters",
        "toggle-inspector",
        "status-bar",
        "graph-footer",
    ] {
        assert_inside(rect(runtime, key), window, key);
    }
    let activity = rect(runtime, "status-bar");
    let controls = rect(runtime, "graph-footer");
    assert!(
        activity[0] + activity[2] <= controls[0] + 0.5
            || controls[0] + controls[2] <= activity[0] + 0.5
            || activity[1] + activity[3] <= controls[1] + 0.5
            || controls[1] + controls[3] <= activity[1] + 0.5,
        "Floating surfaces overlap: {activity:?}, {controls:?}"
    );
    let inspector = rect(runtime, "inspector-scroll");
    let source = rect(runtime, "view-selected-source");
    let flow = rect(runtime, "open-flowchart");
    assert_inside(source, inspector, "View source");
    assert_inside(flow, inspector, "Open flowchart");
    assert!(
        (source[1] - flow[1]).abs() < 0.5,
        "Primary source/flow actions must share a row: {source:?}, {flow:?}"
    );
    assert_inside(
        rect(runtime, "selected-source-location"),
        inspector,
        "Source location",
    );
}

fn assert_activity_title(runtime: &Runtime<State>, expected: &str) {
    let title = runtime
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("activity-title"))
        .and_then(|e| e.text);
    assert_eq!(title.as_deref(), Some(expected));
}

#[test]
fn long_source_title_keeps_pin_and_close_inside_minimum_preview() {
    let mut runtime = super::runtime();
    runtime.state.source_popup.interaction.size = [360.0, 240.0];
    runtime.state.source_popup.interaction.pinned = true;
    runtime.state.source_popup.active = Some(crate::source_popup::Preview {
        node: crate::projection::ViewNode {
            label: "veryLongSourceMethodNameWithManyParameters".repeat(12),
            ..runtime.state.graph_view.nodes[0].clone()
        },
        contents: Contents::Loading,
        path: Some("/temporary/VeryLongSourceFilename.java".into()),
        requested_line: 1,
        target: 0,
        location_warning: None,
    });
    runtime.invalidate();
    for _ in 0..10 {
        runtime.frame(1.0 / 60.0);
    }
    let popup = rect(&runtime, "source-popup");
    for key in ["source-pin", "source-close"] {
        assert_inside(rect(&runtime, key), popup, key);
    }
    click(&mut runtime, "source-close");
    assert!(runtime.state.source_popup.active.is_none());
}

fn reference_controls(state: &State, cx: &mut rune::Cx<State>) -> rune::El {
    use crate::{
        icons,
        presentation::{Drawer, FilterKind},
        projection::FlowDirection,
        theme,
    };
    use rune_kit::{
        Checkbox, ControlSize, IconButton, IconButtonVariant, SegmentedControl, TextInput,
    };

    let k = &theme::kit(cx.system_dark());
    let refresh = IconButton::new(&icons::REFRESH)
        .label("Refresh files")
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .on_press(|s: &mut State| s.explorer.refresh())
        .build(k);
    let files = IconButton::new(&icons::LAYOUT_LEFT)
        .label("Files")
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::ExtraLarge)
        .on_press(|s: &mut State| s.toggle_drawer(Drawer::Repository))
        .build(k);
    let inspector = IconButton::new(&icons::LAYOUT_RIGHT)
        .label("Inspector")
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::ExtraLarge)
        .on_press(State::toggle_inspector)
        .build(k);
    let tests = Checkbox::new(true)
        .label("Tests")
        .on_toggle(|s: &mut State| s.toggle_filter(FilterKind::Tests))
        .build(k);
    let direction = SegmentedControl::new(&["Callers", "Callees"], Some(0))
        .label("Relationship direction")
        .width(Some(166.0))
        .on_pick(|s: &mut State, i, _| {
            s.set_direction([FlowDirection::Callers, FlowDirection::Callees][i])
        })
        .build(k);
    let depth = view::depth_select("depth", 1, 3)
        .on_toggle(State::toggle_depth)
        .build(k, &mut Vec::new());
    let field = TextInput::new(&state.root)
        .width(Some(240.0))
        .label("Project folder")
        .on_edit(|s: &mut State| &mut s.root)
        .build(k);
    let label = |style| rune::text("Graph 0123").font(style).color(k.c.text_base);
    rune::col()
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .child(view::comparison_button(k).absolute(24.0, 24.0))
        .child(refresh.key("refresh").absolute(192.0, 24.0))
        .child(files.key("files").absolute(252.0, 24.0))
        .child(inspector.key("inspector").absolute(312.0, 24.0))
        .child(tests.key("tests").absolute(24.0, 96.0))
        .child(direction.key("direction").absolute(144.0, 96.0))
        .child(depth.absolute(344.0, 96.0))
        .child(field.key("field").absolute(24.0, 168.0))
        .child(label(k.ty.ui).key("ui").absolute(24.0, 240.0))
        .child(
            label(theme::mono(14.0, 400.0).lh(20.0))
                .key("mono")
                .absolute(24.0, 288.0),
        )
}

fn reference_metrics(runtime: &mut Runtime<State>, dark: bool, scale: f32) -> serde_json::Value {
    let mut bounds = serde_json::Map::new();
    for key in [
        "compare-flows",
        "refresh",
        "files",
        "inspector",
        "tests",
        "direction",
        "depth-trigger",
        "field",
        "ui",
        "mono",
    ] {
        let frame = rect(runtime, key);
        assert_inside(frame, [0.0, 0.0, 640.0, 360.0], key);
        bounds.insert(key.to_owned(), serde_json::json!(frame));
    }
    let ty = crate::theme::kit(dark).ty;
    let mut labels = serde_json::Map::new();
    for (key, text, style) in [
        ("compare-flows", "Compare flows", ty.ui_medium),
        ("tests", "Tests", ty.text_small.lh(24.0)),
        ("callers", "Callers", ty.ui.lh(13.0)),
        ("callees", "Callees", ty.ui.lh(13.0)),
        ("depth-trigger", "1", ty.ui_medium.lh(16.0)),
        ("field", "Café", ty.ui_compact),
        ("ui", "Graph 0123", ty.ui),
        (
            "mono",
            "Graph 0123",
            crate::theme::mono(14.0, 400.0).lh(20.0),
        ),
    ] {
        // TextSystem::measure returns logical points. Parley's line metrics
        // and glyph advances are in device pixels relative to the text origin.
        let (width, height) = runtime.text.measure(text, style, scale);
        let layout = runtime.text.layout_rich(text, &[], style, scale, None);
        let line = layout.get(0).expect("reference text shapes to a line");
        let m = line.metrics();
        assert!(width > 0.0 && height > 0.0 && m.advance > 0.0);
        labels.insert(
            key.to_owned(),
            serde_json::json!({
                "text": text, "width": width, "height": height,
                "advance": m.advance / scale, "baseline": m.baseline / scale,
                "ascent": (m.baseline - m.content_block_min_coord) / scale,
                "descent": (m.content_block_max_coord - m.baseline) / scale,
            }),
        );
    }
    serde_json::json!({"dark": dark, "scale": scale, "bounds": bounds, "labels": labels})
}

fn blood_control_capture(
    output: &Path,
    theme: &str,
    scale: u32,
    window: Option<(u32, u32)>,
) -> serde_json::Value {
    let binary =
        std::path::PathBuf::from(std::env::var_os("CARGO_TARGET_DIR").unwrap()).join("ui-controls");
    let (width, height) = window.unwrap_or((640, 360));
    let base = output.join(match window {
        Some(_) => format!("blood-empty-{theme}-{width}x{height}-{scale}x"),
        None => format!("blood-controls-{theme}-{scale}x"),
    });
    let image = base.with_extension("png");
    let mut command = std::process::Command::new(binary);
    command
        .arg(&image)
        .arg(scale.to_string())
        .arg(theme)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/rune/crates/rune/assets"));
    if window.is_some() {
        command.arg(width.to_string()).arg(height.to_string());
    }
    let run = command.output().unwrap();
    assert!(
        run.status.success(),
        "Blood offscreen capture {theme} {width}×{height} {scale}x: {} {} {}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let bytes = fs::read(image).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&bytes[16..20], &(width * scale).to_be_bytes());
    assert_eq!(&bytes[20..24], &(height * scale).to_be_bytes());
    let report: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
    fs::write(
        base.with_extension("json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    report
}

/// Real Metal frames expose differences in glyph rasterization, icon coverage
/// and compositing at each device scale that token comparisons cannot detect.
#[test]
#[ignore = "requires Metal; CODECALLNAVIGATOR_FIDELITY_CAPTURES optionally retains captures"]
fn native_metal_control_fidelity_captures() {
    let temporary = tempfile::tempdir().unwrap();
    let output = std::env::var_os("CODECALLNAVIGATOR_FIDELITY_CAPTURES")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| temporary.path().to_owned());
    for (dark, theme) in [(false, "light"), (true, "dark")] {
        for scale in [1.0, 2.0] {
            let mut state = State::fixture();
            state.root = rune::TextEdit::new("Café");
            let mut runtime = Runtime::new(
                state,
                reference_controls,
                (640.0, 360.0),
                Env::new(dark, scale),
            );
            runtime.settle_all();
            runtime.frame(0.0);
            let base = output.join(format!("rune-controls-{theme}-{scale}x"));
            let metrics = reference_metrics(&mut runtime, dark, scale);
            capture(
                &mut runtime,
                (640.0 * scale, 360.0 * scale),
                &base.with_extension("png"),
            );
            fs::write(
                base.with_extension("json"),
                serde_json::to_vec_pretty(&metrics).unwrap(),
            )
            .unwrap();
            let blood = blood_control_capture(&output, theme, scale as u32, None);
            for (key, rect) in metrics["bounds"].as_object().unwrap() {
                let actual = &blood["bounds"][key];
                assert_eq!(actual.as_array().unwrap().len(), 4);
                // Rune rounds text advances to its 1/64 physical pixel grid.
                for axis in 0..4 {
                    let delta =
                        (actual[axis].as_f64().unwrap() - rect[axis].as_f64().unwrap()).abs();
                    let tolerance = if axis == 2 {
                        1.0 / (64.0 * scale as f64)
                    } else {
                        0.0
                    };
                    assert!(
                        delta <= tolerance,
                        "{key} axis {axis} at {scale}x: {actual} vs {rect}"
                    );
                }
            }
            for key in metrics["labels"].as_object().unwrap().keys() {
                let measured = &blood["labels"][key];
                let reference = &metrics["labels"][key];
                for metric in ["width", "ascent", "descent"] {
                    let delta = (measured[metric].as_f64().unwrap()
                        - reference[metric].as_f64().unwrap())
                    .abs();
                    let allowed = if metric == "width" { 1.0 / 64.0 } else { 0.5 };
                    assert!(
                        delta <= allowed,
                        "{key} {metric} at {scale}x: {measured} vs {reference}"
                    );
                }
            }
        }
    }
    empty_workspace_captures(&output);
}

// Use the production initial state before jobs::setup opens the user's session.
// The first layout feeds the actual split width and canvas viewport back into
// the app, which can constrain the panes and change the footer's row count.
fn empty_workspace_bounds(
    output: &Path,
    theme: &str,
    (width, height): (u32, u32),
    scale: u32,
) -> serde_json::Value {
    let size = (width as f32, height as f32);
    let dark = theme == "dark";
    let mut runtime = Runtime::new(State::new(), view::view, size, Env::new(dark, scale as f32));
    for _ in 0..4 {
        runtime.frame(1.0 / 60.0);
        runtime.settle_all();
    }
    runtime.frame(0.0);
    let base = output.join(format!("rune-empty-{theme}-{width}x{height}-{scale}x"));
    capture(
        &mut runtime,
        ((width * scale) as f32, (height * scale) as f32),
        &base.with_extension("png"),
    );
    let mut bounds = serde_json::Map::new();
    for key in [
        "workspace-identity-band",
        "workspace-action-band",
        "project-picker-trigger",
        "workspace-identity",
        "drawer-repository",
        "graph-toolbar",
        "back",
        "forward",
        "workspace-breadcrumb",
        "overview",
        "compare-flows",
        "collapse-all",
        "open-search",
        "graph-filters",
        "toggle-inspector",
        "drawer",
        "close-files",
        "explorer-refresh",
        "drawer-scroll",
        "explorer-filter",
        "close-inspector",
        "inspector-scroll",
        "graph-canvas",
        "empty-canvas",
        "floating-controls",
        "floating-graph-controls",
        "graph-footer",
        "status-bar",
        "activity-details",
        "view-mode-trigger",
        "depth-trigger",
        "direction",
        "fit",
        "zoom-in",
        "zoom-out",
    ] {
        let frame = rect(&runtime, key);
        // The flexible breadcrumb can collapse completely at the minimum width.
        if key != "workspace-breadcrumb" || frame[2] > 0.0 {
            assert_inside(frame, [0.0, 0.0, size.0, size.1], key);
        }
        bounds.insert(key.to_owned(), serde_json::json!(frame));
    }
    if scale == 1 && matches!(width, 1050 | 1420) {
        workflow_frames(&mut runtime, size, &base, &mut bounds);
    }
    let report = serde_json::json!({"dark":dark,"scale":scale,"bounds":bounds});
    fs::write(
        base.with_extension("json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    report
}

// A presentation fixture only. DesktopObserve verifies real generation changes
// on both CLI implementations without relying on fabricated analyzer output.
fn freshness_frame(state: &mut State, name: &str) {
    use crate::engine_client::{Descriptor, QueryContext};
    use codecallnavigator::artifact::verification::Reason;
    let descriptor = Descriptor {
        project: "/workspace/example".into(),
        ..Default::default()
    };
    let backend = crate::runtime::Runtime {
        engine: "/unused".into(),
        resources: "/".into(),
        dot: "/unused".into(),
    };
    state.query_context = Some(QueryContext::new(&backend, descriptor));
    state.generation = Some("a".repeat(64));
    let digest = if name == "replacement" { "b" } else { "a" }.repeat(64);
    let mut observation = freshness_workspace::fixture(InputStatus::Stale, &digest);
    if name == "blockers" {
        observation.coverage.complete = false;
        for i in 0..8 {
            observation.reasons.push(Reason::new(
                "unreadable_input",
                Some(format!(
                    "@repo/required/{}Input{i}.java",
                    "long-directory/".repeat(8)
                )),
            ));
        }
        observation.reasons_total = 11;
        observation.omitted_reasons = 3;
    }
    state.freshness.accept(observation);
    state.ui.overlay = Some(crate::presentation::Overlay::Activity);
}

fn workflow_frames(
    runtime: &mut Runtime<State>,
    size: (f32, f32),
    base: &Path,
    bounds: &mut serde_json::Map<String, serde_json::Value>,
) {
    use crate::presentation::Overlay;
    for name in [
        "picker",
        "no-builds",
        "running",
        "details",
        "cancelled",
        "failure",
        "completion",
        "stale",
        "replacement",
        "blockers",
    ] {
        runtime.update(|state, _| {
            state.ui.overlay = match name {
                "picker" => Some(Overlay::Projects),
                "no-builds" => Some(Overlay::Builds),
                "details" => Some(Overlay::Activity),
                _ => None,
            };
            state.analyzing = matches!(name, "running" | "details");
            state.warning = if name == "failure" {
                "Analysis failed".into()
            } else {
                String::new()
            };
            match name {
                "running" => state.status = "Analyzing project".into(),
                "cancelled" => state.status = "Cancelled".into(),
                "completion" => state.status = "Discovery complete".into(),
                "stale" | "replacement" | "blockers" => freshness_frame(state, name),
                _ => {}
            }
        });
        for _ in 0..4 {
            runtime.frame(1.0 / 60.0);
            runtime.settle_all();
        }
        runtime.frame(0.0);
        capture(
            runtime,
            size,
            &base.with_extension(format!("png-{name}.png")),
        );
        if name == "picker" {
            for key in [
                "root-path",
                "clear-cache",
                "analyze",
                "choose-folder",
                "find-builds",
            ] {
                bounds.insert(key.to_owned(), serde_json::json!(rect(runtime, key)));
            }
        }
        if let Some(key) = match name {
            "picker" => Some("project-picker"),
            "no-builds" => Some("build-picker"),
            "details" | "stale" | "replacement" | "blockers" => Some("activity-popover-content"),
            _ => None,
        } {
            let panel = rect(runtime, key);
            assert_inside(panel, [0.0, 0.0, size.0, size.1], key);
            bounds.insert(name.to_owned(), serde_json::json!(panel));
        }
    }
}

fn empty_workspace_captures(output: &Path) {
    let mut differences = Vec::new();
    for theme in ["light", "dark"] {
        for (width, height, scale) in [
            (1050, 680, 1),
            (1420, 900, 1),
            (1717, 1341, 1),
            (2100, 900, 1),
            (1050, 680, 2),
        ] {
            if theme == "light" && scale == 2 {
                continue;
            }
            let size = (width, height);
            let reference = empty_workspace_bounds(output, theme, size, scale);
            let blood = blood_control_capture(output, theme, scale, Some(size));
            for (key, rect) in reference["bounds"].as_object().unwrap() {
                let expected: [f32; 4] = serde_json::from_value(rect.clone()).unwrap();
                let actual: [f32; 4] = serde_json::from_value(blood["bounds"][key].clone())
                    .unwrap_or_else(|e| panic!("Invalid Blood shell bounds for {key}: {e}"));
                // Allow half a device pixel of layout rounding. A misplaced
                // control must fail independently of glyph antialiasing.
                if expected
                    .iter()
                    .zip(actual)
                    .any(|(a, b)| (a - b).abs() > 0.5 / scale as f32)
                {
                    differences.push(format!("{theme} {width}×{height} {scale}x {key}: Rune {expected:?}, Blood {actual:?}"));
                }
            }
        }
    }
    assert!(
        differences.is_empty(),
        "Workspace layout differences:\n{}",
        differences.join("\n")
    );
}

/// Risk: clipping, compositing and pixel output cannot be proved by view-tree tests.
/// This opt-in journey uses the actual Metal renderer with real filesystem/source
/// boundaries, while explicitly remaining offscreen integration evidence.
#[test]
#[ignore = "requires Metal; CODECALLNAVIGATOR_FIDELITY_CAPTURES optionally retains captures"]
fn native_metal_workspace_fidelity_captures() {
    let temporary = tempfile::tempdir().unwrap();
    let output = std::env::var_os("CODECALLNAVIGATOR_FIDELITY_CAPTURES")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| temporary.path().to_owned());
    fs::create_dir_all(&output).unwrap();
    for (dark, size, name) in [
        (false, (1420.0, 900.0), "light-1420"),
        (true, (1420.0, 900.0), "dark-1420"),
        (false, (1050.0, 680.0), "light-1050"),
        (true, (1050.0, 680.0), "dark-1050"),
        (false, (1128.0, 952.0), "light-reference-1128"),
    ] {
        let mut fixture = Fixture::new(size, dark);
        assert_workspace_bounds(&fixture.runtime, size);
        assert_activity_title(&fixture.runtime, "Graph ready");
        assert!(fixture.runtime.elements().iter().any(|e| {
            e.key
                .as_deref()
                .is_some_and(|key| key.starts_with("explorer-icon-"))
        }));
        fixture.save(&output, name, size);
        click(&mut fixture.runtime, "graph-filters");
        fixture.settle();
        fixture.save(&output, &format!("{name}-filters"), size);
        fixture.escape();
        fixture.hover_source();
        fixture.save(&output, &format!("{name}-source"), size);
        fixture.escape();
        fixture.open_source();
        fixture.save(&output, &format!("{name}-pinned-source"), size);
        fixture.escape();
        capture_activity_states(&mut fixture, &output, name, size);
    }
}

fn capture_activity_states(fixture: &mut Fixture, output: &Path, name: &str, size: (f32, f32)) {
    fixture.runtime.update(|state, _| {
        state.analyzing = true;
        state.status = format!(
            "Compiling Java source sets for {}",
            "long-module-name/".repeat(18)
        );
    });
    fixture.settle();
    assert_workspace_bounds(&fixture.runtime, size);
    assert_activity_title(&fixture.runtime, "Updating graph");
    assert_inside(
        rect(&fixture.runtime, "activity-cancel"),
        rect(&fixture.runtime, "status-bar"),
        "Cancel analysis",
    );
    fixture.save(output, &format!("{name}-busy-long-message"), size);
    click(&mut fixture.runtime, "activity-details");
    fixture.settle();
    assert_eq!(
        fixture.runtime.state.ui.overlay,
        Some(crate::presentation::Overlay::Activity)
    );
    fixture.save(output, &format!("{name}-busy-details"), size);
    fixture.escape();
    fixture.runtime.update(|state, _| {
        state.analyzing = false;
        state.warning = "Analysis failed · the previous successful graph is preserved".into();
    });
    fixture.settle();
    assert_activity_title(&fixture.runtime, "Graph needs attention");
    fixture.save(output, &format!("{name}-failure"), size);
    fixture.runtime.update(|state, _| {
        state.warning.clear();
        state.freshness.status = freshness_workspace::Status::Observed(InputStatus::Stale);
    });
    fixture.settle();
    assert_activity_title(&fixture.runtime, "Graph out of date");
    fixture.save(output, &format!("{name}-stale"), size);
    click(&mut fixture.runtime, "activity-details");
    fixture.settle();
    assert_eq!(
        fixture.runtime.state.ui.overlay,
        Some(crate::presentation::Overlay::Activity)
    );
    fixture.save(output, &format!("{name}-details"), size);
}
