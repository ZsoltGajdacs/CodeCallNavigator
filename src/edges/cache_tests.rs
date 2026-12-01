use super::*;
use crate::{
    app::State,
    edges::{OverviewRoute, Style, Viewport, overview_route_at, render},
    graph_emphasis::GraphEmphasis,
    projection::{
        ViewEdge, ViewNode,
        boundary_overview::{BoundaryOverview, LayoutKind},
    },
    theme,
};
use codecallnavigator::model::{RelationshipClassification, RelationshipKind, TargetResolution};
use rune::Shape;

#[test]
fn prepares_only_visible_routes_selected_by_boundary_detail() {
    let mut state = State::new();
    state.jobs.boot.cancel();
    state.graph_view = boundary_view();
    state.viewport = [300.0; 2];
    state.nav.camera.zoom = 0.2;
    state.nav.camera.pan = [0.0; 2];
    let kit = theme::kit(true);
    let emphasis = GraphEmphasis::new(&state.graph_view, None);
    let overview = state.graph_view.boundary_overview.as_ref().unwrap();
    let paint = Paint {
        pan: [0.0; 2],
        viewport: Viewport::new(state.viewport),
        detail_scale: 0.4,
    };
    let expected = Route::new(&overview.bundles[0].points, 0.2).paint(
        Shape::new(),
        paint,
        Style {
            color: theme::boundary_connector(&kit).alpha(0.82),
            width: 2.25,
            dashed: false,
        },
    );
    assert!(!expected.is_empty());
    assert_eq!(render(&state, &kit, &emphasis), expected);
    assert_eq!(prepared_routes(&state), (vec![], vec![0]));

    state.nav.camera.zoom = 0.5;
    state.graph_interaction.overview.expanded_bundle = Some(0);
    assert_ne!(render(&state, &kit, &emphasis), expected);
    assert_eq!(prepared_routes(&state), (vec![1, 2], vec![]));

    let camera = state.nav.camera.clone();
    state.trace_boundary_class("first".into());
    let selection = GraphEmphasis::new(&state.graph_view, state.visual_selection.as_deref());
    let traced = render(&state, &kit, &selection);
    assert_eq!(prepared_routes(&state), (vec![0, 1, 2], vec![]));
    assert_eq!(state.nav.camera.pan, camera.pan);
    assert_eq!(state.nav.camera.zoom, camera.zoom);

    state.nav.camera.zoom = 0.2;
    render(&state, &kit, &selection);
    assert_eq!(prepared_routes(&state), (vec![0, 1, 2], vec![]));
    state.nav.camera.zoom = 0.5;
    assert!(state.clear_boundary_trace());
    let cleared = render(&state, &kit, &emphasis);
    assert_ne!(traced, cleared);
    assert_eq!(prepared_routes(&state), (vec![1, 2], vec![]));
}

#[test]
fn vertical_slice_shows_direct_internal_calls_at_detail() {
    let mut state = State::new();
    state.jobs.boot.cancel();
    state.graph_view = boundary_view();
    state.graph_view.boundary_overview.as_mut().unwrap().layout = LayoutKind::VerticalSlice;
    state.graph_view.edges[4].classification.resolution = TargetResolution::Possible;
    state.viewport = [300.0; 2];
    state.nav.camera.pan = [0.0; 2];
    let kit = theme::kit(true);
    let emphasis = GraphEmphasis::new(&state.graph_view, None);

    state.nav.camera.zoom = 0.2;
    render(&state, &kit, &emphasis);
    assert_eq!(prepared_routes(&state), (vec![], vec![0]));

    state.nav.camera.zoom = 0.5;
    let overview = render(&state, &kit, &emphasis);
    assert_eq!(prepared_routes(&state), (vec![0], vec![0]));

    state.trace_boundary_class("fourth".into());
    let selection = GraphEmphasis::new(&state.graph_view, state.visual_selection.as_deref());
    assert_ne!(render(&state, &kit, &selection), overview);
    assert!(state.clear_boundary_trace());
    assert_eq!(render(&state, &kit, &emphasis), overview);
}

#[test]
fn pointer_uses_screen_distance_and_visible_routes_at_every_zoom() {
    let mut state = State::new();
    state.jobs.boot.cancel();
    state.graph_view = boundary_view();
    state.viewport = [300.0; 2];
    state.nav.camera.pan = [12.0, 20.0];
    let emphasis = GraphEmphasis::new(&state.graph_view, None);

    for zoom in [0.2, 0.5, 1.2] {
        state.nav.camera.zoom = zoom;
        let [x, y] = state.nav.camera.screen([90.0, 50.0]);
        let offset = |length: f32| [x + length * 0.970, y - length * 0.243];
        assert_eq!(
            overview_route_at(&state, &emphasis, offset(5.9)),
            Some(OverviewRoute::Bundle(0))
        );
        assert_eq!(overview_route_at(&state, &emphasis, offset(6.1)), None);
    }

    // Adaptive and compact views omit internal calls until they are traced.
    let internal = state.nav.camera.screen([30.0, 35.0]);
    assert_eq!(overview_route_at(&state, &emphasis, internal), None);
    assert_eq!(overview_route_at(&state, &emphasis, [-1.0, 50.0]), None);
}

#[test]
fn compact_expansion_picks_the_topmost_call_over_the_hidden_bundle() {
    let mut state = State::new();
    state.jobs.boot.cancel();
    state.graph_view = boundary_view();
    state.graph_view.edges[2].points = state.graph_view.edges[1].points.clone();
    state.nav.camera.zoom = 0.2;
    state.nav.camera.pan = [12.0, 20.0];
    state.viewport = [300.0; 2];
    let emphasis = GraphEmphasis::new(&state.graph_view, None);

    let call = state.nav.camera.screen([50.0, 35.0]);
    let bundle = state.nav.camera.screen([90.0, 50.0]);
    assert_eq!(overview_route_at(&state, &emphasis, call), None);
    assert_eq!(
        overview_route_at(&state, &emphasis, bundle),
        Some(OverviewRoute::Bundle(0))
    );

    state.graph_interaction.overview.expanded_bundle = Some(0);
    assert_eq!(
        overview_route_at(&state, &emphasis, call),
        Some(OverviewRoute::Edge(2))
    );
    assert_eq!(overview_route_at(&state, &emphasis, bundle), None);
}

#[test]
fn layout_revision_refreshes_equal_count_world_geometry() {
    let view = boundary_view();
    let mut cache = GeometryCache::default();
    let paint = Paint {
        pan: [0.0; 2],
        viewport: Viewport::new([300.0; 2]),
        detail_scale: 1.0,
    };
    let base = &view.edges[1].points;
    let shifted = [[1_000.0, 10.0], [1_025.0, 60.0]];
    cache.prepare(&view, 1.0, 0);
    assert!(cache.route(RouteSlot::Edge(1), base, paint).is_some());
    let placement = cache.placement.as_ptr();

    cache.prepare(&view, 1.0, 1);
    assert!(cache.route(RouteSlot::Edge(1), &shifted, paint).is_none());
    assert_eq!(cache.placement.as_ptr(), placement);
    assert!(matches!(cache.placement(1), EdgePlacement::Bundled(0)));
    assert_eq!(cache.builds, 2);

    cache.prepare(&view, 1.0, 1);
    assert_eq!(cache.builds, 2);
    cache.prepare(&view, 1.0, 0);
    assert!(cache.route(RouteSlot::Edge(1), base, paint).is_some());
    assert_eq!(cache.placement.as_ptr(), placement);
}

fn prepared_routes(state: &State) -> (Vec<usize>, Vec<usize>) {
    fn indices(slots: &[CachedRoute]) -> Vec<usize> {
        slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.route.is_some().then_some(index))
            .collect()
    }
    let cache = state.edge_geometry.borrow();
    (indices(&cache.edges), indices(&cache.bundles))
}

fn boundary_view() -> GraphView {
    let edge = |from, to, resolution, start| ViewEdge {
        from,
        to,
        classification: RelationshipClassification {
            kind: RelationshipKind::Call,
            resolution,
        },
        points: vec![[start, 10.0], [start + 20.0, 60.0]],
        ..ViewEdge::default()
    };
    GraphView {
        nodes: ["first", "second", "third", "fourth"]
            .map(|key| ViewNode {
                key: key.into(),
                ..ViewNode::default()
            })
            .into(),
        edges: vec![
            edge(0, 1, TargetResolution::Direct, 20.0),
            edge(1, 2, TargetResolution::Direct, 40.0),
            edge(0, 2, TargetResolution::Possible, 60.0),
            edge(2, 1, TargetResolution::Possible, 10_000.0),
            edge(2, 3, TargetResolution::Direct, 105.0),
        ],
        connection_overview: true,
        boundary_overview: Some(BoundaryOverview {
            bundles: vec![
                Bundle {
                    edges: vec![1, 2],
                    points: vec![[80.0, 10.0], [100.0, 90.0]],
                    label: [90.0, 50.0],
                },
                Bundle {
                    edges: vec![3],
                    points: vec![[10_000.0, 10.0], [10_100.0, 90.0]],
                    label: [10_050.0, 50.0],
                },
            ],
            ..BoundaryOverview::default()
        }),
        ..GraphView::default()
    }
}
