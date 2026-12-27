//! Exercise pointer dispatch on the real Overview canvas in both templates.
use super::{Key, KeyEvent, Mods, Runtime, State, capture_graph_view, click, settle};
use crate::{
    boundary_selection::MapSelection,
    camera::OVERVIEW_DETAIL_ZOOM,
    edges::{self, OverviewRoute},
    projection::boundary_overview::MapEndpoint,
};

pub(super) fn canvas_drag_origin(runtime: &Runtime<State>, (x, y): (f32, f32)) -> (f32, f32) {
    if runtime.state.graph_view.call_map().is_some() {
        let rect = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("graph-canvas"))
            .unwrap()
            .rect;
        (rect[0] + rect[2] * 0.80, rect[1] + 30.0)
    } else {
        (x, y)
    }
}

pub(super) fn exercise_map(runtime: &mut Runtime<State>) {
    let view = &runtime.state.graph_view;
    let map = view.call_map().unwrap();
    let (route, destination) = map
        .routes
        .iter()
        .enumerate()
        .find_map(|(index, route)| {
            let [MapEndpoint::Boundary(group), MapEndpoint::Class(class)] = route.endpoints else {
                return None;
            };
            (view.boundary_boxes[group].name.contains("dbService")
                && view.nodes[class].label.contains("sharedLedger"))
            .then_some((index, class))
        })
        .expect("dbService reaches the shared ledger");
    assert_eq!(map.routes[route].class_pairs.len(), 2);
    let label = view.boundary_overview.as_ref().unwrap().bundles[route].label;
    let class_key = format!("call-map-class-{}", view.nodes[destination].key);
    let [x, y] = view.nodes[destination].position;
    let initial = runtime.state.nav.camera.clone();
    let geometry = card_geometry(&runtime.state);
    runtime.update(|state, _| {
        state.cancel_graph_camera();
        state.nav.camera.zoom = 1.0;
        state.nav.camera.pan = [420.0 - label[0], 280.0 - label[1]];
    });
    runtime.frame(1.0 / 60.0);
    exercise_map_count(runtime, route);
    exercise_map_stroke(runtime, route);
    runtime.state.nav.camera.zoom = 1.0;
    runtime.update(|state, _| state.nav.camera.pan = [380.0 - x, 280.0 - y]);
    runtime.frame(1.0 / 60.0);
    click(runtime, &class_key);
    assert_eq!(
        runtime.state.map_selection(),
        Some(MapSelection::Class(destination))
    );
    assert!(runtime.find("call-map-inspector").is_some());
    let emphasis = runtime.state.canvas_emphasis();
    for (index, edge) in runtime.state.graph_view.edges.iter().enumerate() {
        assert_eq!(
            emphasis.edge_incident(index),
            [edge.from, edge.to].contains(&destination)
        );
    }
    assert_eq!(card_geometry(&runtime.state), geometry);
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.update(|state, _| state.nav.camera = initial);
    runtime.frame(1.0 / 60.0);
}

fn exercise_map_count(runtime: &mut Runtime<State>, route: usize) {
    let route_camera = runtime.state.nav.camera.clone();
    click(runtime, &format!("call-map-route-{route}"));
    assert_eq!(
        runtime.state.map_selection(),
        Some(MapSelection::Route(route))
    );
    assert!(runtime.find("call-map-inspector").is_some());
    assert!(runtime.elements().iter().any(|element| {
        element.label.as_deref().is_some_and(|label| {
            label.starts_with("Open a linked method in ") && label.contains("paymentDao")
        })
    }));
    assert_eq!(runtime.state.nav.camera.pan, route_camera.pan);
    assert_eq!(runtime.state.nav.camera.zoom, route_camera.zoom);
    capture_graph_view(runtime, "call-map-route-selected");
    escape(runtime);
}

pub(super) fn card_geometry(state: &State) -> Vec<([f32; 2], [f32; 2])> {
    let graph = &state.graph_view;
    graph
        .nodes
        .iter()
        .map(|card| (card.position, card.size))
        .chain(
            graph
                .boundary_boxes
                .iter()
                .map(|boundary| (boundary.position, boundary.size)),
        )
        .collect()
}

pub(super) fn assert_map_complete(state: &State) -> String {
    let graph = &state.graph_view;
    let map = graph.call_map().unwrap();
    assert!(graph.boundary_boxes.len() > 50);
    assert!(!map.routes.is_empty());
    assert!(
        graph
            .edges
            .iter()
            .all(|edge| !edge.snapshot_edges.is_empty())
    );
    let boundary = graph
        .boundary_boxes
        .iter()
        .find(|region| region.name.contains("dbService") && region.members.len() == 15)
        .expect("dbService boundary summary");
    format!("call-map-boundary-{}", boundary.key)
}

pub(super) fn exercise_map_stroke(runtime: &mut Runtime<State>, index: usize) {
    let point = frame_stroke(runtime, OverviewRoute::Bundle(index), 0.35);
    press(runtime, point);
    assert_eq!(
        runtime.state.map_selection(),
        Some(MapSelection::Route(index))
    );
    escape(runtime);
}

pub(super) fn exercise_bundle_stroke(runtime: &mut Runtime<State>, bundle: usize) {
    let base = runtime.state.nav.camera.clone();
    let route = OverviewRoute::Bundle(bundle);
    let point = frame_stroke(runtime, route, OVERVIEW_DETAIL_ZOOM - 0.05);
    press(runtime, point);
    assert_eq!(runtime.state.expanded_boundary_bundle(), Some(bundle));

    let edges = runtime
        .state
        .graph_view
        .boundary_overview
        .as_ref()
        .unwrap()
        .bundles[bundle]
        .edges
        .clone();
    let (edge, point) = edges
        .into_iter()
        .find_map(|edge| {
            try_frame_stroke(
                runtime,
                OverviewRoute::Edge(edge),
                OVERVIEW_DETAIL_ZOOM - 0.05,
            )
            .map(|point| (edge, point))
        })
        .expect("A rendered bundled connector can be clicked at Fit zoom");
    press(runtime, point);
    assert_connector(&runtime.state, edge);

    let pan = runtime.state.nav.camera.pan;
    let [x, y] = window_point(runtime, point);
    runtime.pointer_down(x, y);
    runtime.pointer_move(x + 34.0, y + 20.0);
    runtime.pointer_up(x + 34.0, y + 20.0);
    runtime.frame(1.0 / 60.0);
    assert_ne!(runtime.state.nav.camera.pan, pan);
    assert_connector(&runtime.state, edge);
    escape(runtime);
    let label = runtime.state.canvas_geometry().bundle_label(bundle);
    let zoom = runtime.state.nav.camera.zoom;
    center_world_point(runtime, label, zoom);
    click(runtime, &format!("boundary-bundle-{bundle}"));
    assert_eq!(runtime.state.expanded_boundary_bundle(), None);
    runtime.update(|state, _| state.nav.camera = base);
    runtime.frame(1.0 / 60.0);
}

pub(super) fn exercise_slice_connector(runtime: &mut Runtime<State>, edge: usize) {
    let base = runtime.state.nav.camera.clone();
    let point = frame_stroke(runtime, OverviewRoute::Edge(edge), 1.0);
    press(runtime, point);
    assert_connector(&runtime.state, edge);
    capture_graph_view(runtime, "vertical-slice-call-selected");
    press(runtime, point);
    assert!(!runtime.state.overview_has_selection());
    runtime.update(|state, _| state.nav.camera = base);
    runtime.frame(1.0 / 60.0);
}

pub(super) fn exercise_box(runtime: &mut Runtime<State>, group_key: &str) {
    let index = box_index(&runtime.state, group_key);
    let (origin, _) = runtime.state.canvas_geometry().boundary_rect(index);
    let point = center_world_point(runtime, [origin[0] + 24.0, origin[1] + 12.0], 1.0);
    press(runtime, point);
    assert!(runtime.state.overview_boundary_selected(index));
    assert_eq!(runtime.state.canvas_geometry().revision(), 0);
    assert_incident_members(&runtime.state, index);
    let layout = runtime
        .state
        .graph_view
        .boundary_overview
        .as_ref()
        .unwrap()
        .layout;
    let name = match layout {
        crate::projection::boundary_overview::LayoutKind::Adaptive => "adaptive-box-selected",
        crate::projection::boundary_overview::LayoutKind::VerticalSlice => {
            "vertical-slice-box-selected"
        }
        crate::projection::boundary_overview::LayoutKind::FunctionalCoreImperativeShell => {
            "functional-core-box-selected"
        }
        crate::projection::boundary_overview::LayoutKind::CallMap => {
            panic!("Call map boundary boxes open the focused boundary")
        }
    };
    capture_graph_view(runtime, name);

    click(runtime, "depth-trigger");
    click(runtime, "option1");
    settle(runtime, State::view_is_current);
    let index = box_index(&runtime.state, group_key);
    assert!(runtime.state.overview_boundary_selected(index));
    assert_eq!(
        runtime
            .state
            .nav
            .overview_depth(crate::navigation::ViewMode::Boundaries),
        Some(1)
    );
    assert_incident_members(&runtime.state, index);
    let members = &runtime.state.graph_view.boundary_boxes[index].members;
    let emphasis = runtime.state.canvas_emphasis();
    for (index, edge) in runtime.state.graph_view.edges.iter().enumerate() {
        assert_eq!(
            emphasis.edge_incident(index),
            members.contains(&edge.from) || members.contains(&edge.to)
        );
    }

    click(runtime, "depth-trigger");
    click(runtime, "option0");
    settle(runtime, State::view_is_current);
    assert!(
        runtime
            .state
            .overview_boundary_selected(box_index(&runtime.state, group_key))
    );
    escape(runtime);
    click(runtime, "fit");
}

fn box_index(state: &State, key: &str) -> usize {
    state
        .graph_view
        .boundary_boxes
        .iter()
        .position(|group| group.key == key)
        .expect("Selected box remains in the projection")
}

fn assert_incident_members(state: &State, group: usize) {
    let members = &state.graph_view.boundary_boxes[group].members;
    let emphasis = state.canvas_emphasis();
    assert!(
        members
            .iter()
            .all(|&node| emphasis.card_opacity(node) == 1.0)
    );
    assert!(
        state
            .graph_view
            .edges
            .iter()
            .enumerate()
            .any(|(index, edge)| {
                (members.contains(&edge.from) || members.contains(&edge.to))
                    && emphasis.edge_incident(index)
            })
    );
}

fn assert_connector(state: &State, index: usize) {
    assert_eq!(state.overview_edge_selection(), Some(index));
    let edge = &state.graph_view.edges[index];
    let emphasis = state.canvas_emphasis();
    for node in 0..state.graph_view.nodes.len() {
        assert_eq!(
            emphasis.card_opacity(node) == 1.0,
            node == edge.from || node == edge.to
        );
    }
    for other in 0..state.graph_view.edges.len() {
        assert_eq!(emphasis.edge_incident(other), other == index);
    }
}

fn frame_stroke(runtime: &mut Runtime<State>, route: OverviewRoute, zoom: f32) -> [f32; 2] {
    try_frame_stroke(runtime, route, zoom).expect("A visible point on the connector stroke")
}

fn try_frame_stroke(
    runtime: &mut Runtime<State>,
    route: OverviewRoute,
    zoom: f32,
) -> Option<[f32; 2]> {
    let geometry = runtime.state.canvas_geometry();
    let controls = match route {
        OverviewRoute::Edge(index) => geometry.edge_points(index),
        OverviewRoute::Bundle(index) => geometry.bundle_points(index),
    };
    // Boundary routes are chains of cubic sections. Sample their midpoints to avoid
    // pressing node ports, then check for an exposed stroke when routes overlap.
    let candidates: Vec<_> = controls
        .windows(4)
        .step_by(3)
        .map(|p| {
            [0, 1].map(|axis| (p[0][axis] + 3.0 * p[1][axis] + 3.0 * p[2][axis] + p[3][axis]) / 8.0)
        })
        .collect();
    for world in candidates {
        let point = center_world_point(runtime, world, zoom);
        let state = &runtime.state;
        let covers = |(world, size): ([f32; 2], [f32; 2])| {
            let origin = state.nav.camera.screen(world);
            (0..2).all(|axis| {
                point[axis] >= origin[axis] && point[axis] <= origin[axis] + size[axis] * zoom
            })
        };
        let view = &state.graph_view;
        let covered = if let Some(map) = view.call_map() {
            map.endpoints.iter().any(|area| covers(area.rect(view)))
        } else {
            view.nodes.iter().enumerate().any(|(index, node)| {
                covers((state.canvas_geometry().node_position(index), node.size))
            })
        };
        if !covered
            && edges::overview_route_at(state, &state.canvas_emphasis(), point) == Some(route)
        {
            return Some(point);
        }
    }
    None
}

fn center_world_point(runtime: &mut Runtime<State>, world: [f32; 2], zoom: f32) -> [f32; 2] {
    let anchor = [420.0, 280.0];
    runtime.update(|state, _| {
        state.cancel_graph_camera();
        state.nav.camera.zoom = zoom;
        state.nav.camera.pan = [0, 1].map(|axis| anchor[axis] - world[axis] * zoom);
    });
    runtime.frame(1.0 / 60.0);
    anchor
}

fn window_point(runtime: &Runtime<State>, point: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|axis| runtime.state.source_popup.canvas[axis] + point[axis])
}

fn press(runtime: &mut Runtime<State>, point: [f32; 2]) {
    let [x, y] = window_point(runtime, point);
    runtime.pointer_down(x, y);
    runtime.pointer_up(x, y);
    runtime.frame(1.0 / 60.0);
}

fn escape(runtime: &mut Runtime<State>) {
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
    assert!(!runtime.state.overview_has_selection());
}
