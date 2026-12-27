//! A real compiler graph drives the production desktop CLI backend and Rune controls.
mod architecture;
mod boundary_filters;
mod boundary_selection;
mod boundary_trace;
mod rust;
mod within_class;

use super::{click, project_explorer::capture};
use crate::{
    app::State,
    connection_listing::{Preview, SCROLL_KEY, Target},
    engine_client, jobs,
    navigation::ViewMode,
    search,
    source_popup::Contents,
    view,
};
use boundary_selection::card_geometry as boundary_card_geometry;
use rune::{Env, Key, KeyEvent, Modifier, Mods, Runtime};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool},
    time::{Duration, Instant},
};

#[track_caller]
pub(super) fn settle(runtime: &mut Runtime<State>, ready: impl Fn(&State) -> bool) {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(30) {
        runtime.frame(1.0 / 60.0);
        if ready(&runtime.state) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!(
        "CLI-backed UI did not settle: view={:?} status={} warning={} catalog={}",
        runtime.state.nav.view,
        runtime.state.status,
        runtime.state.warning,
        runtime.state.connection_listing.message
    );
}

fn shift(runtime: &mut Runtime<State>) {
    for pressed in [true, false] {
        runtime.key(KeyEvent {
            key: Key::Modifier {
                modifier: Modifier::ShiftLeft,
                pressed,
            },
            mods: Mods {
                shift: pressed,
                ..Default::default()
            },
        });
        runtime.frame(0.025);
    }
}

pub(super) fn analyze(project: &Path) -> engine_client::Snapshot {
    configure_typescript_project(project);
    analyze_existing(project)
}

pub(super) fn configure_typescript_project(project: &Path) {
    fs::write(project.join("tsconfig.json"),r#"{"compilerOptions":{"strict":true,"target":"ES2022","types":[]},"include":["example.ts"]}"#).unwrap();
    fs::write(project.join("example.ts"),"export function leaf(): number { return 1; }\nexport function start(flag: boolean): number { if(flag) return leaf(); return 0; }\n").unwrap();
    let modules = std::env::var_os("CODECALLNAVIGATOR_TS_NODE_MODULES")
        .expect("Pinned TypeScript dependencies");
    std::os::unix::fs::symlink(modules, project.join("node_modules")).unwrap();
}

pub(super) fn analyze_existing(project: &Path) -> engine_client::Snapshot {
    let runtime = crate::runtime::Runtime::discover().unwrap();
    analyze_with_runtime(project, &runtime)
}

pub(super) fn analyze_with_runtime(
    project: &Path,
    runtime: &crate::runtime::Runtime,
) -> engine_client::Snapshot {
    let targets = engine_client::discover(runtime, project).unwrap().targets;
    engine_client::analyze_snapshot(
        runtime,
        engine_client::Analysis {
            project: project.into(),
            targets,
        },
        &AtomicBool::new(false),
        &|_| {},
    )
    .unwrap()
}

pub(super) fn desktop(snapshot: engine_client::Snapshot, pending: &Path) -> Runtime<State> {
    desktop_with(snapshot, pending, |_| {})
}

fn desktop_with(
    snapshot: engine_client::Snapshot,
    pending: &Path,
    configure: impl FnOnce(&mut State),
) -> Runtime<State> {
    let mut state = State::new();
    state.runtime = Some(Arc::new(crate::runtime::Runtime::discover().unwrap()));
    state.generation = snapshot.context.descriptor.generation.clone();
    state.graph = Some(snapshot.graph);
    state.query_context = Some(snapshot.context);
    state.root = rune::TextEdit::new(pending.to_string_lossy());
    state.root_edited();
    configure(&mut state);
    state.needs_layout = true;
    let mut runtime = Runtime::new(state, view::view, (1420.0, 900.0), Env::new(true, 1.0));
    runtime.poll = Some(jobs::poll);
    runtime.on_key = Some(view::key);
    runtime.on_key_activity = Some(search::key_activity);
    runtime.set_modifier_keys(true);
    settle(&mut runtime, |state| state.view_is_current());
    runtime
}

pub(super) fn search_start(runtime: &mut Runtime<State>) -> String {
    shift(runtime);
    shift(runtime);
    assert!(runtime.state.search.open);
    runtime.update(|state, _| {
        state.search.input = rune::TextEdit::new("start");
        state.request_search();
    });
    settle(runtime, |state| !state.search.hits().is_empty());
    click(runtime, "search-result-0");
    settle(runtime, |state| {
        state.view_is_current() && !state.neighbors.1.is_empty()
    });
    let selected = runtime.state.selected().unwrap();
    let node = &runtime.state.graph.as_ref().unwrap().data.nodes[selected as usize];
    assert_eq!(node.label, "start");
    node.id.clone()
}

fn preview_loaded_project_source(runtime: &mut Runtime<State>) {
    let selected = runtime.state.selected().unwrap();
    let node = runtime
        .state
        .graph_view
        .nodes
        .iter()
        .find(|node| node.member == Some(selected))
        .unwrap()
        .clone();
    runtime.update(|state, tx| state.hover_source(node, true, tx));
    settle(runtime, |state| {
        matches!(
            state
                .source_popup
                .active
                .as_ref()
                .map(|preview| &preview.contents),
            Some(Contents::Source(_))
        )
    });
    let Contents::Source(source) = &runtime.state.source_popup.active.as_ref().unwrap().contents
    else {
        unreachable!()
    };
    assert!(source.text.contains("function start"));
    runtime.update(|state, _| state.close_source());
}

fn open_flow(runtime: &mut Runtime<State>, symbol: &str) {
    click(runtime, "open-flowchart");
    settle(runtime, |state| {
        state
            .flow_workspace
            .current
            .as_ref()
            .is_some_and(|session| session.ready.is_some())
    });
    let ready = runtime
        .state
        .flow_workspace
        .current
        .as_ref()
        .unwrap()
        .ready
        .as_ref()
        .unwrap();
    assert_eq!(ready.chart.symbol, symbol);
    assert!(ready.chart.steps.iter().any(|step| step.kind == "decision"));
    assert!(ready.source.text.contains("function start"));
}

fn open_entry_point_through_search(runtime: &mut Runtime<State>) {
    click(runtime, "view-mode-trigger");
    click(runtime, "option1");
    check_complete_canvas(runtime, ViewMode::EntryPoints);
    click(runtime, "segment1");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    assert!(runtime.state.connection_listing.cards.len() > 50);
    assert_single_row(runtime, false, false);
    let graph = runtime.state.graph.as_ref().unwrap();
    let root = runtime
        .state
        .connection_listing
        .cards
        .iter()
        .find_map(|card| {
            let (Target::Entry(symbol), Preview::Ready(preview)) = (&card.target, &card.preview)
            else {
                return None;
            };
            let is_launch = graph
                .node_index(symbol)
                .is_some_and(|member| graph.data.nodes[member as usize].label == "launch");
            is_launch.then(|| {
                assert!(!preview.edges.is_empty());
                symbol.clone()
            })
        })
        .expect("The analyzed server action appears in Entry Points");
    capture_graph_view(runtime, "entry-points");

    browse_last_entry_point(runtime);

    shift(runtime);
    shift(runtime);
    assert!(runtime.state.search.open);
    click(runtime, "search-entry-points");
    runtime.update(|state, _| {
        state.search.input = rune::TextEdit::new("launch");
        state.request_search();
    });
    settle(runtime, |state| !state.search.entries().is_empty());
    assert_eq!(runtime.state.search.entries()[0].entry.symbol, root);
    click(runtime, "search-result-0");
    settle(runtime, |state| {
        state.view_is_current() && state.graph_view.horizontal
    });
    assert_eq!(runtime.state.nav.entry_point.as_ref(), Some(&root));
    assert_eq!(
        runtime.state.graph_view.focus_keys.as_slice(),
        std::slice::from_ref(&root)
    );
    assert!(!runtime.state.graph_view.edges.is_empty());
    capture_graph_view(runtime, "entry-point-focus");
    within_class::in_entry_focus(runtime);

    click(runtime, "overview");
    assert_overview_restored(runtime, &format!("overview-entry-{root}"));
    assert_eq!(runtime.state.nav.view, ViewMode::EntryPoints);
}

fn browse_last_entry_point(runtime: &mut Runtime<State>) {
    let last = last_overview_card(runtime);
    let Target::Entry(last_symbol) = &runtime
        .state
        .connection_listing
        .cards
        .last()
        .unwrap()
        .target
    else {
        panic!("Expected an entry point");
    };
    let last_symbol = last_symbol.clone();
    let (x, y) = runtime.find(SCROLL_KEY).expect("Overview scroll viewport");
    runtime.set_wheel_glide(false);
    runtime.wheel(x, y, -300.0);
    runtime.frame(1.0 / 60.0);
    assert!(
        !card_is_visible(
            runtime,
            &format!("open-{}", runtime.state.connection_listing.cards[0].key)
        ),
        "Wheel input must scroll the catalog"
    );
    reveal_overview_card(runtime, &last);
    click(runtime, &format!("open-{last}"));
    settle(runtime, |state| {
        state.view_is_current() && state.graph_view.horizontal
    });
    assert_eq!(runtime.state.nav.entry_point.as_ref(), Some(&last_symbol));
    assert_single_row(runtime, true, false);
    click(runtime, "overview");
    assert_overview_restored(runtime, &last);
    click(runtime, "segment0");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    click(runtime, "segment1");
    assert_overview_restored(runtime, &last);
    assert_listing_history_restores_rows(runtime, &last);
}

fn assert_listing_history_restores_rows(runtime: &mut Runtime<State>, last: &str) {
    let first = runtime.state.connection_listing.cards[0].key.clone();
    reveal_overview_card(runtime, &first);
    click(runtime, "segment0");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    click(runtime, "back");
    assert_overview_restored(runtime, &first);
    click(runtime, "back");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    click(runtime, "back");
    assert_overview_restored(runtime, last);
}

fn open_boundaries(runtime: &mut Runtime<State>) {
    click(runtime, "view-mode-trigger");
    click(runtime, "option2");
    architecture::verify_selector(runtime);
    check_complete_canvas(runtime, ViewMode::Boundaries);
    click(runtime, "segment1");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    assert!(runtime.state.connection_listing.cards.len() > 50);
    assert_single_row(runtime, false, false);
    let first = runtime.state.connection_listing.cards[0].key.clone();
    assert_overview_restored(runtime, &first);
    settle(runtime, |state| {
        match &state.connection_listing.cards[0].preview {
            Preview::Ready(_) => true,
            Preview::Failed(error) => panic!("Boundary preview failed: {error}"),
            Preview::Pending(_) => false,
        }
    });
    assert_boundary_preview(runtime);
    within_class::in_boundary_listing(runtime);
    capture_graph_view(runtime, "boundaries");

    let last = last_overview_card(runtime);
    reveal_overview_card(runtime, &last);
    click(runtime, &format!("open-{last}"));
    settle(runtime, |state| {
        state.view_is_current() && state.nav.boundary_gateway.is_some()
    });
    assert_single_row(runtime, true, false);
    click(runtime, "overview");
    assert_overview_restored(runtime, &last);
    reveal_overview_card(runtime, &first);
    click(runtime, &format!("open-{first}"));
    settle(runtime, |state| {
        state.view_is_current() && state.nav.boundary_gateway.is_some()
    });
    assert_boundary_members(runtime, 3);
    click(runtime, "depth-trigger");
    click(runtime, "option1");
    settle(runtime, |state| {
        state.view_is_current() && state.nav.depth == 2
    });
    assert_boundary_members(runtime, 13);
    assert!(runtime.state.graph_view.message.contains("15 of 15"));
    assert_single_row(runtime, true, true);
    capture_graph_view(runtime, "boundary-focus");
    within_class::in_graph(runtime, "boundary-focus-within-class");
    resize_canvas(runtime, (1050.0, 680.0));
    assert_single_row(runtime, true, true);
    capture_graph_view_at(runtime, "boundary-focus-narrow", (1050.0, 680.0));
    boundary_filters::verify(runtime, &first);
}

fn assert_boundary_preview(runtime: &Runtime<State>) {
    let Preview::Ready(view) = &runtime.state.connection_listing.cards[0].preview else {
        panic!("The largest DAO boundary should have a prepared preview");
    };
    let boundary = view
        .boundary_boxes
        .first()
        .expect("The analyzed DAO boundary is visible");
    assert!(boundary.name.contains("dbService"));
    assert!(boundary.size.iter().all(|extent| *extent > 0.0));
    assert!(
        view.edges
            .iter()
            .any(|edge| view.nodes[edge.from].detail == "Gateway")
    );
    assert!(view.nodes.iter().any(|node| {
        node.detail == "Gateway"
            && node
                .boundary_gateway
                .as_ref()
                .is_some_and(|gateway| gateway.container == "dbService.ts")
    }));
}

fn assert_boundary_members(runtime: &Runtime<State>, count: usize) {
    let region = runtime
        .state
        .graph_view
        .boundary_boxes
        .first()
        .expect("Focused boundary box");
    assert_eq!(region.members.len(), count);
    assert!(region.name.contains("dbService"));
}

fn check_complete_canvas(runtime: &mut Runtime<State>, mode: ViewMode) {
    settle(runtime, |state| {
        state.view_is_current() && state.nav.view == mode && state.in_connection_canvas()
    });
    let key = assert_complete_graph(&runtime.state, mode);
    let name = match mode {
        ViewMode::EntryPoints => "entry-points-overview",
        ViewMode::Boundaries => {
            assert_boundary_fit(&runtime.state);
            "boundaries-overview"
        }
        ViewMode::Project => unreachable!(),
    };
    capture_graph_view(runtime, name);
    if runtime.state.graph_view.call_map().is_none() {
        within_class::in_graph(runtime, &format!("{name}-within-class"));
    }
    resize_canvas(runtime, (1050.0, 680.0));
    assert_single_row(runtime, true, false);
    assert_overview_switch_row(runtime);
    exercise_overview_depth(runtime, mode);
    click(runtime, "fit");
    assert_overview_fits(&runtime.state);
    if mode == ViewMode::Boundaries {
        assert_boundary_fit(&runtime.state);
    }
    capture_graph_view_at(runtime, &format!("{name}-narrow"), (1050.0, 680.0));
    resize_canvas(runtime, (1420.0, 900.0));
    if runtime.state.graph_view.call_map().is_some() {
        boundary_selection::exercise_map(runtime);
    } else if mode == ViewMode::Boundaries {
        exercise_boundary_bundle(runtime);
        boundary_trace::exercise(runtime);
        let key = runtime
            .state
            .graph_view
            .boundary_boxes
            .iter()
            .find(|group| group.name.contains("dbService"))
            .unwrap()
            .key
            .clone();
        boundary_selection::exercise_box(runtime, &key);
    }
    exercise_overview_camera(runtime);
    exercise_overview_drill_down(runtime, &key);
}

fn resize_canvas(runtime: &mut Runtime<State>, viewport: (f32, f32)) {
    runtime.set_viewport(viewport, 1.0);
    runtime.frame(1.0 / 60.0);
    // The first layout measures the canvas. The following view and layout passes
    // use that width to set control density and measure the new footer inset.
    runtime.settle_all();
    for _ in 0..3 {
        runtime.frame(0.0);
    }
}

fn exercise_overview_drill_down(runtime: &mut Runtime<State>, key: &str) {
    super::reveal_graph_control(runtime, key);
    let camera = runtime.state.nav.camera.clone();
    click(runtime, key);
    settle(runtime, |state| {
        state.view_is_current() && state.has_graph_focus()
    });
    click(runtime, "back");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
    click(runtime, "forward");
    settle(runtime, |state| {
        state.view_is_current() && state.has_graph_focus()
    });
    click(runtime, "overview");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
}

fn assert_boundary_fit(state: &State) {
    let camera = &state.nav.camera;
    let viewport = state.graph_safe_viewport();
    let panel_bottom = state.ui.style_panel_inset;
    assert!(panel_bottom > 0.0, "Style panel inset was not measured");
    assert!(!state.graph_view.boundary_boxes.is_empty());
    for group in &state.graph_view.boundary_boxes {
        let start = camera.screen(group.position);
        for axis in 0..2 {
            assert!(start[axis] >= [0.0, panel_bottom][axis]);
            assert!(start[axis] + group.size[axis] * camera.zoom <= viewport[axis]);
        }
    }
}

fn exercise_boundary_bundle(runtime: &mut Runtime<State>) {
    let graph = &runtime.state.graph_view;
    let bundles = &graph.boundary_overview.as_ref().unwrap().bundles;
    let (index, bundle) = bundles
        .iter()
        .enumerate()
        .find(|(_, bundle)| {
            bundle.edges.iter().any(|&index| {
                let edge = &graph.edges[index];
                graph.nodes[edge.from].label.contains("dbService")
                    && graph.nodes[edge.to].label.contains("sharedLedger")
            })
        })
        .expect("The dbService boundary has a bundle to its shared dependency");
    let callers: Vec<_> = bundle
        .edges
        .iter()
        .map(|&index| {
            let edge = &graph.edges[index];
            assert!(graph.nodes[edge.to].label.contains("sharedLedger"));
            assert!(!edge.snapshot_edges.is_empty());
            graph.nodes[edge.from].label.as_str()
        })
        .collect();
    assert_eq!(callers.len(), 2);
    assert!(callers.iter().any(|caller| caller.contains("paymentDao")));
    let label = bundle.label;
    let geometry = boundary_card_geometry(&runtime.state);
    let revision = runtime.state.visible_revision;
    runtime.update(|state, _| {
        state.cancel_graph_camera();
        state.nav.camera.zoom = 1.0;
        state.nav.camera.pan = [420.0 - label[0], 280.0 - label[1]];
    });
    runtime.frame(1.0 / 60.0);
    let camera = runtime.state.nav.camera.clone();
    let key = format!("boundary-bundle-{index}");
    assert_bundle_button(runtime, &key, false);
    click(runtime, &key);
    assert_eq!(runtime.state.expanded_boundary_bundle(), Some(index));
    assert_bundle_button(runtime, &key, true);
    assert_eq!(runtime.state.visible_revision, revision);
    assert_eq!(boundary_card_geometry(&runtime.state), geometry);
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
    capture_graph_view(runtime, "boundaries-expanded-bundle");
    click(runtime, &key);
    assert_eq!(runtime.state.expanded_boundary_bundle(), None);
    assert_bundle_button(runtime, &key, false);
    boundary_selection::exercise_bundle_stroke(runtime, index);
}

fn assert_bundle_button(runtime: &Runtime<State>, key: &str, expanded: bool) {
    let control = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key) && !element.exiting)
        .expect("The bundle has a visible control after framing its route");
    assert_eq!(control.role, "button");
    assert_eq!(control.expanded, Some(expanded));
    assert!(
        control
            .label
            .expect("Accessible bundle label")
            .contains("2 crossing relationships")
    );
}

fn assert_overview_switch_row(runtime: &Runtime<State>) {
    let mode = runtime.state.nav.view;
    let (selector, y) = runtime.find("view-mode-trigger").unwrap();
    let (fit, _) = runtime.find("fit").unwrap();
    let (overview, overview_y) = runtime.find("segment0").unwrap();
    let (listing, listing_y) = runtime.find("segment1").unwrap();
    let (depth, _) = runtime.find("depth-trigger").unwrap();
    assert!(
        selector < overview && overview < listing && listing < depth && depth < fit,
        "{mode:?} controls are out of order: {selector}, {overview}, {listing}, {depth}, {fit}"
    );
    assert!(
        (y - overview_y).abs() < 1.0 && (y - listing_y).abs() < 1.0,
        "{mode:?} controls wrapped: selector y={y}, overview y={overview_y}, listing y={listing_y}"
    );
    let elements = runtime.elements();
    let bounds = |key| {
        elements
            .iter()
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap()
            .rect
    };
    let canvas = bounds("graph-canvas");
    let pill = bounds("floating-graph-controls");
    assert!(
        pill[0] >= canvas[0] - 1.0 && pill[0] + pill[2] <= canvas[0] + canvas[2] + 1.0,
        "{mode:?} pill {pill:?} extends outside canvas {canvas:?} at measured viewport {:?}",
        runtime.state.viewport
    );
}

fn exercise_overview_depth(runtime: &mut Runtime<State>, mode: ViewMode) {
    let full_nodes = runtime.state.graph_view.nodes.len();
    assert_eq!(runtime.state.nav.overview_depth(mode), None);
    click(runtime, "depth-trigger");
    click(runtime, "option1");
    settle(runtime, |state| state.view_is_current());
    assert_eq!(runtime.state.nav.overview_depth(mode), Some(1));
    assert!(runtime.state.graph_view.nodes.len() < full_nodes);
    if mode == ViewMode::Boundaries {
        let region = runtime
            .state
            .graph_view
            .boundary_boxes
            .iter()
            .find(|region| region.name.contains("dbService"))
            .unwrap();
        assert_eq!(region.members.len(), 3);
    }
    click(runtime, "depth-trigger");
    click(runtime, "option2");
    settle(runtime, |state| state.view_is_current());
    assert_eq!(runtime.state.nav.overview_depth(mode), Some(2));
    assert_eq!(
        runtime.state.nav.depth, 1,
        "Focused depth stays independent"
    );
    click(runtime, "segment1");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    assert!(runtime.find("depth-trigger").is_none());
    click(runtime, "segment0");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    assert_eq!(runtime.state.nav.overview_depth(mode), Some(2));
    click(runtime, "depth-trigger");
    click(runtime, "option0");
    settle(runtime, |state| state.view_is_current());
    assert_eq!(runtime.state.nav.overview_depth(mode), None);
    assert_eq!(runtime.state.graph_view.nodes.len(), full_nodes);
}

fn exercise_overview_camera(runtime: &mut Runtime<State>) {
    click(runtime, "fit");
    assert_overview_fits(&runtime.state);
    let zoom = runtime.state.nav.camera.zoom;
    click(runtime, "zoom-in");
    assert!(runtime.state.nav.camera.zoom > zoom);
    let (x, y) = runtime.find("graph-canvas").unwrap();
    let zoom = runtime.state.nav.camera.zoom;
    runtime.wheel_event(rune::WheelEvent::new(0.0, 60.0).at(x, y));
    runtime.frame(1.0 / 60.0);
    assert_ne!(runtime.state.nav.camera.zoom, zoom);
    let zoom = runtime.state.nav.camera.zoom;
    runtime.magnify_event(rune::MagnifyEvent::new(0.2).at(x, y));
    runtime.frame(1.0 / 60.0);
    assert!(runtime.state.nav.camera.zoom > zoom);
    let pan = runtime.state.nav.camera.pan;
    let (x, y) = boundary_selection::canvas_drag_origin(runtime, (x, y));
    runtime.pointer_down(x, y);
    runtime.pointer_move(x + 35.0, y + 8.0);
    runtime.pointer_up(x + 35.0, y + 8.0);
    runtime.frame(1.0 / 60.0);
    assert_ne!(runtime.state.nav.camera.pan, pan);
    let camera = runtime.state.nav.camera.clone();
    click(runtime, "segment1");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    click(runtime, "segment0");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    assert_eq!(runtime.state.nav.camera.zoom, camera.zoom);
    assert_eq!(runtime.state.nav.camera.pan, camera.pan);
    click(runtime, "fit");
}

fn assert_overview_fits(state: &State) {
    let viewport = state.graph_safe_viewport();
    let start = state.nav.camera.screen([0.0, 0.0]);
    let end = state.nav.camera.screen(state.graph_view.size);
    for axis in 0..2 {
        assert!(start[axis] >= 0.0);
        assert!(end[axis] <= viewport[axis] + 0.1);
    }
}

pub(super) fn assert_shell_frame_below_style_panel(runtime: &Runtime<State>) {
    let elements = runtime.elements();
    let rect = |key| {
        elements
            .iter()
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("Missing {key}"))
            .rect
    };
    let panel = rect("architecture-status");
    let frame = rect("imperative-shell-frame");
    assert!(
        frame[1] >= panel[1] + panel[3],
        "Frame {frame:?} overlaps panel {panel:?}"
    );
}

fn assert_complete_graph(state: &State, mode: ViewMode) -> String {
    let graph = &state.graph_view;
    assert!(graph.horizontal);
    assert_eq!(graph.pages, 1);
    assert_eq!((graph.omitted_nodes, graph.omitted_edges), (0, 0));
    if graph.call_map().is_some() {
        return boundary_selection::assert_map_complete(state);
    }
    assert!(
        graph
            .edges
            .iter()
            .all(|edge| !edge.points.is_empty() && !edge.snapshot_edges.is_empty())
    );
    assert!(
        graph
            .edges
            .iter()
            .any(|edge| graph.nodes[edge.from].position[0] < graph.nodes[edge.to].position[0])
    );
    let index = if mode == ViewMode::EntryPoints {
        let roots: Vec<_> = graph
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.entry_root)
            .collect();
        assert!(roots.len() > 50);
        assert!(
            roots
                .iter()
                .all(|(_, node)| (node.position[0] - roots[0].1.position[0]).abs() < 1.0)
        );
        roots
            .iter()
            .find(|(_, node)| node.label.contains("launch"))
            .unwrap()
            .0
    } else {
        assert!(graph.boundary_boxes.len() > 50);
        assert!(
            graph
                .boundary_boxes
                .iter()
                .any(|region| region.name.contains("dbService") && region.members.len() == 15)
        );
        graph
            .nodes
            .iter()
            .position(|node| {
                node.boundary_gateway
                    .as_ref()
                    .is_some_and(|gateway| gateway.container == "dbService.ts")
            })
            .unwrap()
    };
    format!("graph-node-{index}")
}

fn last_overview_card(runtime: &Runtime<State>) -> String {
    runtime
        .state
        .connection_listing
        .cards
        .last()
        .expect("Overview card")
        .key
        .clone()
}

fn reveal_overview_card(runtime: &mut Runtime<State>, key: &str) {
    let toward_top = runtime.state.connection_listing.cards[0].key == key;
    let delta = if toward_top { 1_200.0 } else { -1_200.0 };
    let (x, y) = runtime.find(SCROLL_KEY).expect("Overview scroll viewport");
    runtime.set_wheel_glide(false);
    for _ in 0..60 {
        if card_is_visible(runtime, &format!("open-{key}")) {
            return;
        }
        runtime.wheel(x, y, delta);
        runtime.frame(1.0 / 60.0);
    }
    panic!("Scrolling should reveal {key}");
}

fn assert_overview_restored(runtime: &mut Runtime<State>, key: &str) {
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    for _ in 0..5 {
        runtime.frame(1.0 / 60.0);
    }
    assert!(
        card_is_visible(runtime, &format!("open-{key}")),
        "Overview should restore {key}"
    );
}

fn card_is_visible(runtime: &Runtime<State>, key: &str) -> bool {
    let Some((_, y)) = runtime.find(key) else {
        return false;
    };
    runtime.elements().iter().any(|element| {
        element.key.as_deref() == Some(SCROLL_KEY)
            && y >= element.rect[1]
            && y <= element.rect[1] + element.rect[3]
    })
}

fn assert_single_row(runtime: &Runtime<State>, depth: bool, page: bool) {
    let (x, y) = runtime.find("view-mode-trigger").expect("View selector");
    for key in ["fit", "zoom-in", "zoom-out"] {
        let (control_x, control_y) = runtime.find(key).unwrap_or_else(|| panic!("Missing {key}"));
        assert!(
            control_x > x && (control_y - y).abs() < 1.0,
            "Pill wrapped at {key}"
        );
    }
    for (key, present) in [("depth-trigger", depth), ("next-page", page)] {
        let control = runtime.find(key);
        assert_eq!(control.is_some(), present, "Unexpected visibility of {key}");
        if let Some((control_x, control_y)) = control {
            assert!(
                control_x > x && (control_y - y).abs() < 1.0,
                "Pill wrapped at {key}"
            );
        }
    }
}

pub(super) fn capture_graph_view(runtime: &mut Runtime<State>, name: &str) {
    capture_graph_view_at(runtime, name, (1420.0, 900.0));
}

fn capture_graph_view_at(runtime: &mut Runtime<State>, name: &str, size: (f32, f32)) {
    let Some(output) = std::env::var_os("CODECALLNAVIGATOR_CLI_UI_CAPTURES") else {
        return;
    };
    let output = PathBuf::from(output);
    for (dark, appearance) in [(true, "dark"), (false, "light")] {
        runtime.set_system_dark(dark);
        for _ in 0..30 {
            runtime.frame(1.0 / 60.0);
        }
        let path = output.join(format!("{name}-{appearance}.png"));
        capture(runtime, size, &path);
    }
}

fn optional_captures(runtime: &mut Runtime<State>) {
    let Some(output) = std::env::var_os("CODECALLNAVIGATOR_CLI_UI_CAPTURES") else {
        return;
    };
    let output = PathBuf::from(output);
    for _ in 0..30 {
        runtime.frame(1.0 / 60.0);
    }
    capture(runtime, (1420.0, 900.0), &output.join("dark-flow.png"));
    runtime.set_system_dark(false);
    for _ in 0..30 {
        runtime.frame(1.0 / 60.0);
    }
    capture(runtime, (1420.0, 900.0), &output.join("light-flow.png"));
}

fn assert_flow_residency(runtime: &Runtime<State>, expected: bool) {
    let status: codecallnavigator::query::FlowResourceStatus = runtime
        .state
        .query_context
        .as_ref()
        .unwrap()
        .request(
            codecallnavigator::query::Query::FlowResources {
                action: codecallnavigator::query::FlowResourceAction::Status,
            },
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(status.loaded, expected);
    if !expected {
        assert_eq!(status.retained_bytes, 0);
    }
}

fn configure_connection_views_project(project: &Path) {
    configure_typescript_project(project);
    fs::write(
        project.join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","types":[]},"include":["*.ts"]}"#,
    )
    .unwrap();
    write_db_service_boundary(project);
    let mut actions = String::from(
        "\nimport { dbService } from './dbService';\nimport { sharedLedger } from './sharedLedger';\nexport async function launch() { 'use server'; return start(true) + dbService() + sharedLedger(); }\n",
    );
    write_browse_boundaries(project, &mut actions);
    fs::OpenOptions::new()
        .append(true)
        .open(project.join("example.ts"))
        .unwrap()
        .write_all(actions.as_bytes())
        .unwrap();
}

fn write_db_service_boundary(project: &Path) {
    for (file, source) in [
        (
            "dbService.ts",
            "import { orderDao } from './orderDao'; import { paymentDao } from './paymentDao'; import { sharedLedger } from './sharedLedger'; export function dbService() { return orderDao() + paymentDao() + sharedLedger() + internalAdjustment() + internalAdjustment(); } function internalAdjustment() { return 1; }",
        ),
        (
            "paymentDao.ts",
            "import { sharedLedger } from './sharedLedger'; export function paymentDao() { return sharedLedger(); }",
        ),
        (
            "sharedLedger.ts",
            "export function sharedLedger() { return 3; }",
        ),
    ] {
        fs::write(project.join(file), source).unwrap();
    }
    let mut daos = String::new();
    let mut calls = Vec::new();
    for index in 0..12 {
        let name = format!("inventoryDao{index:02}");
        daos.push_str(&format!("import {{ {name} }} from './{name}';\n"));
        calls.push(format!("{name}()"));
        fs::write(
            project.join(format!("{name}.ts")),
            format!("export function {name}() {{ return 1; }}"),
        )
        .unwrap();
    }
    daos.push_str(&format!(
        "export function orderDao() {{ return {}; }}",
        calls.join(" + ")
    ));
    fs::write(project.join("orderDao.ts"), daos).unwrap();
}

fn write_browse_boundaries(project: &Path, actions: &mut String) {
    // Each framework entry calls its own gateway with two contained classes.
    // Both real CLI catalogs therefore exceed their 50-item request batch.
    for index in 0..51 {
        let service = format!("browseService{index:02}");
        let first = format!("firstDao{index:02}");
        let second = format!("secondDao{index:02}");
        actions.push_str(&format!(
            "import {{ {service} }} from './{service}'; export async function browse{index:02}() {{ 'use server'; return {service}(); }}\n"
        ));
        fs::write(
            project.join(format!("{service}.ts")),
            format!("import {{ {first} }} from './{first}'; import {{ {second} }} from './{second}'; export function {service}() {{ return {first}() + {second}(); }}"),
        )
        .unwrap();
        for dao in [first, second] {
            fs::write(
                project.join(format!("{dao}.ts")),
                format!("export function {dao}() {{ return 1; }}"),
            )
            .unwrap();
        }
    }
}

fn refresh_with_pending_overview(runtime: &mut Runtime<State>, project: &Path) {
    use crate::{graph_install, navigation::ConnectionMode, workspace};
    runtime.update(|state, _| {
        state.set_view_mode(ViewMode::EntryPoints);
        state.set_connection_mode(ConnectionMode::Overview);
        state.request_layout();
        assert!(state.jobs.layout.is_pending());
    });
    fs::OpenOptions::new()
        .append(true)
        .open(project.join("example.ts"))
        .unwrap()
        .write_all(
            b"\nexport async function afterRefresh() { 'use server'; return start(true); }\n",
        )
        .unwrap();
    let refreshed = workspace::from_snapshot(analyze_existing(project));
    let generation = refreshed.generation.clone();
    assert_ne!(
        runtime.state.generation.as_deref(),
        Some(generation.as_str())
    );
    runtime.update(|state, _| graph_install::install(state, refreshed, graph_install::Mode::Adopt));
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    assert_eq!(
        runtime.state.generation.as_deref(),
        Some(generation.as_str())
    );
    assert!(
        runtime
            .state
            .graph_view
            .nodes
            .iter()
            .any(|node| node.entry_root && node.label.contains("afterRefresh"))
    );
}

#[test]
#[ignore = "requires built CLI, Node24/TypeScript5.9-or-6.0; optional captures require Metal"]
fn actual_cli_keeps_graph_context_across_edited_root_and_drives_search_source_flow() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().canonicalize().unwrap();
    let other = tempfile::tempdir().unwrap();
    fs::write(other.path().join("other.txt"), "another selected folder").unwrap();
    configure_connection_views_project(&project);
    let snapshot = analyze_existing(&project);
    let generation = snapshot.context.descriptor.generation.clone();
    let mut runtime = desktop(snapshot, other.path());
    let symbol = search_start(&mut runtime);
    assert!(!runtime.state.uses_fixture_queries());
    assert_eq!(
        runtime
            .state
            .query_context
            .as_ref()
            .unwrap()
            .descriptor
            .project,
        project
    );
    assert_eq!(runtime.state.generation, generation);
    settle(&mut runtime, |state| {
        state
            .explorer
            .rows
            .iter()
            .any(|row| row.label == "other.txt")
    });
    preview_loaded_project_source(&mut runtime);
    assert_flow_residency(&runtime, false);
    open_flow(&mut runtime, &symbol);
    assert_flow_residency(&runtime, true);
    optional_captures(&mut runtime);
    // Rune's explicit frame clock proves the actual controller wiring without
    // adding a minute-long native test or another compiler-backed journey.
    runtime.frame(61.0);
    assert_flow_residency(&runtime, true);
    click(&mut runtime, "flow-close");
    assert!(runtime.state.flow_workspace.current.is_none());
    assert_eq!(runtime.state.nav.selected.as_deref(), Some(symbol.as_str()));
    runtime.frame(60.1);
    settle(&mut runtime, |state| state.flow_residency.stopped());
    assert_flow_residency(&runtime, false);
    open_flow(&mut runtime, &symbol);
    assert_flow_residency(&runtime, true);
    click(&mut runtime, "flow-close");
    capture_graph_view(&mut runtime, "project-reference");
    within_class::in_project(&mut runtime);
    open_entry_point_through_search(&mut runtime);
    open_boundaries(&mut runtime);
    refresh_with_pending_overview(&mut runtime, &project);
    architecture::verify_structural_match();
    architecture::verify_vertical_slice();
}
