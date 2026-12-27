use super::*;
use crate::projection::{ViewEdge, ViewNode, boundaries::BoundaryBox};
use codecallnavigator::architecture::style::{FUNCTIONAL_CORE_ROLE, IMPERATIVE_SHELL_ROLE};
use codecallnavigator::model::{RelationshipClassification, RelationshipKind, TargetResolution};
use std::collections::BTreeMap;

fn node(key: &str) -> ViewNode {
    ViewNode {
        key: key.into(),
        ..Default::default()
    }
}

fn link(from: usize, to: usize, direct: bool) -> ViewEdge {
    ViewEdge {
        from,
        to,
        classification: RelationshipClassification {
            kind: RelationshipKind::Call,
            resolution: if direct {
                TargetResolution::Direct
            } else {
                TargetResolution::Possible
            },
        },
        snapshot_edges: vec![42],
        ..Default::default()
    }
}

fn arrange(view: GraphView) -> GraphView {
    layout(view, &AtomicBool::new(false)).unwrap()
}

#[test]
fn call_map_prototype_keeps_direction_clearance_and_stable_geometry() {
    let mut input = graph();
    input.nodes.push(node("Isolated"));
    let cancel = AtomicBool::new(false);
    let first = expanded_call_comparison(input.clone(), true, &cancel).unwrap();
    let second = expanded_call_comparison(input, true, &cancel).unwrap();
    let geometry = |view: &GraphView| {
        view.boundary_overview
            .as_ref()
            .unwrap()
            .bundles
            .iter()
            .map(|bundle| (bundle.edges.clone(), bundle.points.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(geometry(&first), geometry(&second));
    let links = geometry(&first);
    assert!(links.iter().any(|(edges, _)| edges == &[1, 2]));
    assert!(links.iter().any(|(edges, _)| edges == &[5]));
    assert_eq!(
        first.nodes[5].size,
        crate::projection::card_metrics::size(0)
    );
    let boundary = &first.boundary_boxes[0];
    assert!(boundary.size[0] > first.nodes[0].size[0]);
    assert!(boundary.size[1] > first.nodes[0].size[1]);
    let metrics = call_map_measure::measure(&first, 0.7);
    assert_eq!(metrics["routes_through_unrelated_cards"], 0);
    assert!(metrics["straight_routes"].as_u64().unwrap() > 0);
}

fn graph() -> GraphView {
    GraphView {
        nodes: ["Desktop", "Workspace", "Engine", "Core", "Mcp"]
            .map(node)
            .into(),
        boundary_boxes: vec![
            BoundaryBox::group("desktop".into(), "Desktop".into(), vec![0, 1]),
            BoundaryBox::group("engine".into(), "Engine".into(), vec![2]),
            BoundaryBox::group("core".into(), "Core".into(), vec![3]),
        ],
        edges: vec![
            link(0, 1, true),
            link(0, 3, true),
            link(1, 3, false),
            link(2, 3, true),
            link(4, 2, false),
            link(3, 0, false),
        ],
        ..Default::default()
    }
}

#[test]
fn topology_bundles_directed_crossings_and_preserves_original_connectors() {
    let view = arrange(graph());
    let bundles = &view.boundary_overview.unwrap().bundles;
    assert_eq!(bundles.len(), 4);
    for (index, bundle) in bundles.iter().enumerate() {
        assert!(
            bundles[index + 1..]
                .iter()
                .all(|other| bundle.label != other.label)
        );
    }
    assert!(bundles.iter().any(|bundle| bundle.edges == [1, 2]));
    for (index, edge) in view.edges.iter().enumerate() {
        assert_eq!(edge.snapshot_edges, [42]);
        assert_eq!(
            bundles
                .iter()
                .filter(|bundle| bundle.edges.contains(&index))
                .count(),
            usize::from(index > 0)
        );
        assert!(edge.points.len() >= 4 && (edge.points.len() - 1).is_multiple_of(3));
    }
    assert_eq!(
        view.edges[2].classification.resolution,
        TargetResolution::Possible
    );
    assert!(view.nodes[1].position[0] > view.nodes[0].position[0]);

    let mut compact = graph();
    compact.nodes.push(node("Isolated"));
    compact.edges.extend([link(4, 0, true), link(4, 0, false)]);
    compact.boundary_overview = Some(BoundaryOverview {
        layout: LayoutKind::CallMap,
        ..Default::default()
    });
    let compact = arrange(compact);
    let map = compact.call_map().unwrap();
    use super::MapEndpoint::{Boundary, Class};
    assert_eq!(map.endpoints.len(), 5);
    assert!(map.endpoints.contains(&Class(5)));
    assert!(!map.endpoints.contains(&Class(1)));
    let pairs = |from, to| {
        map.routes
            .iter()
            .find(|route| route.endpoints == [from, to])
            .map(|route| {
                route
                    .class_pairs
                    .iter()
                    .map(|link| link.classes)
                    .collect::<Vec<_>>()
            })
    };
    assert_eq!(pairs(Class(4), Boundary(0)), Some(vec![[4, 0]]));
    assert_eq!(pairs(Boundary(0), Boundary(2)), Some(vec![[0, 3], [1, 3]]));
    assert_eq!(pairs(Boundary(2), Boundary(0)), Some(vec![[3, 0]]));
    assert!(compact.edges.iter().all(|edge| edge.points.is_empty()));
    let overview = compact.boundary_overview.unwrap();
    assert!(overview.trace.is_none());
    assert!(
        overview
            .bundles
            .iter()
            .all(|bundle| bundle.points.len() >= 4)
    );
}

#[test]
fn dense_regions_use_free_positions_with_bounded_crossing_clearance() {
    let mut view = graph();
    for index in 0..600 {
        let id = view.nodes.len();
        view.nodes.push(node(&format!("member-{index:03}")));
        view.boundary_boxes[0].members.push(id);
    }
    let before = arrange(view.clone());
    for _ in 0..2_000 {
        view.edges.push(link(0, 3, false));
    }
    let after = arrange(view);
    assert_eq!(after.size, before.size);
    assert_eq!(after.boundary_boxes[0].size, before.boundary_boxes[0].size);
    let [width, height] = after.boundary_boxes[0].size;
    assert!((0.8..2.3).contains(&(width / height)));
    let card = &after.nodes[5];
    let pitch = card.size[0] + placement::GUTTER;
    assert!(after.nodes.iter().skip(6).any(|other| {
        let offset = (other.position[0] - card.position[0])
            .abs()
            .rem_euclid(pitch);
        offset > 0.05 && offset < pitch - 0.05
    }));
    for (i, a) in after.nodes.iter().enumerate() {
        for b in after.nodes.iter().skip(i + 1) {
            assert!(
                (0..2).any(|axis| a.position[axis] + a.size[axis] <= b.position[axis]
                    || b.position[axis] + b.size[axis] <= a.position[axis])
            );
        }
    }
}

#[test]
fn ranking_and_geometry_are_stable_across_input_order_and_cycles() {
    let mut view = graph();
    view.edges.push(link(3, 2, true));
    let before = arrange(view.clone());
    view.edges.reverse();
    view.boundary_boxes.reverse();
    view.boundary_boxes.last_mut().unwrap().members.reverse();
    let after = arrange(view);
    let positions = |view: GraphView| {
        view.nodes
            .into_iter()
            .map(|node| (node.key, node.position))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(positions(before), positions(after));
}

#[test]
fn adaptive_placement_keeps_shared_targets_downstream() {
    let graph = GraphView {
        nodes: ["a", "b", "c", "d"].map(node).into(),
        edges: vec![
            link(0, 2, true),
            link(0, 3, true),
            link(1, 2, true),
            link(1, 3, true),
        ],
        ..GraphView::default()
    };
    let view = arrange(graph);
    assert_eq!(view.boundary_overview.as_ref().unwrap().bundles.len(), 4);
    for edge in &view.edges {
        let [from, to] = [edge.from, edge.to].map(|index| &view.nodes[index]);
        assert!(from.position[0] + from.size[0] < to.position[0]);
        check_edge_segments(edge, &view);
    }
}

#[test]
fn functional_core_template_preserves_ownership_and_calls() {
    let view = arrange(GraphView {
        nodes: ["Run", "Decide", "Unknown"].map(node).into(),
        boundary_boxes: vec![
            BoundaryBox::group("core".into(), FUNCTIONAL_CORE_ROLE.into(), vec![1]),
            BoundaryBox::group("shell".into(), IMPERATIVE_SHELL_ROLE.into(), vec![0]),
        ],
        boundary_overview: Some(BoundaryOverview {
            layout: LayoutKind::for_style(Style::FunctionalCoreImperativeShell),
            ..Default::default()
        }),
        edges: vec![link(0, 1, true), link(1, 0, false), link(2, 0, true)],
        ..Default::default()
    });
    let [core, shell] = view.boundary_boxes.as_slice() else {
        panic!("Expected two selectable roles");
    };
    assert_eq!(shell.members, [0]);
    assert_eq!(core.members, [1]);
    assert_eq!(
        shell.position[0] + shell.size[0] / 2.0,
        core.position[0] + core.size[0] / 2.0
    );
    assert!(shell.position[1] + shell.size[1] < core.position[1]);
    assert!(core.position[1] + core.size[1] + SHELL_FRAME_PADDING < view.nodes[2].position[1]);

    let overview = view.boundary_overview.as_ref().unwrap();
    assert_eq!(overview.bundles.len(), view.edges.len());
    for (index, edge) in view.edges.iter().enumerate() {
        assert_eq!([edge.from, edge.to], [[0, 1], [1, 0], [2, 0]][index]);
        assert_eq!(edge.snapshot_edges, [42]);
        check_edge_segments(edge, &view);
    }
    for bundle in &overview.bundles {
        check_bundle_segments(bundle, &view);
    }
}

#[test]
fn vertical_slices_keep_entry_flows_and_shared_classes_in_separate_rows() {
    let graph = vertical_slice_fixture();
    let before = arrange(graph.clone());
    let [track, place] = before.boundary_boxes.as_slice() else {
        panic!("Expected two slices");
    };
    assert!(place.position[0] + place.size[0] < track.position[0]);
    assert_eq!(place.position[1], track.position[1]);
    let y = |index: usize| before.nodes[index].position[1];
    assert!(y(7) + before.nodes[7].size[1] < place.position[1]);
    assert_eq!(y(0), y(9));
    assert!(y(0) < y(1) && y(1) < y(2) && y(2) < y(3));
    assert!(y(4) < y(5));
    let slice_bottom = place.position[1] + place.size[1];
    assert!(slice_bottom < y(6) && slice_bottom < y(8));
    for edge in &before.edges {
        assert_eq!(edge.snapshot_edges, [42]);
        check_edge_segments(edge, &before);
    }
    let overview = before.boundary_overview.as_ref().unwrap();
    assert_eq!(overview.layout, LayoutKind::VerticalSlice);
    assert_eq!(overview.bundles.len(), 5);
    for bundle in &overview.bundles {
        check_bundle_segments(bundle, &before);
    }
    let trace = overview
        .trace
        .as_ref()
        .unwrap()
        .trace("PlaceEndpoint", &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    assert_eq!(trace.cards[&1][1], y(0));
    assert_eq!(trace.cards.get(&0).map_or(y(0), |anchor| anchor[1]), y(0));
    assert_vertical_slice_positions_survive_reordering(graph, before);
}

fn vertical_slice_fixture() -> GraphView {
    let mut nodes: Vec<_> = [
        "PlaceEndpoint",
        "PlaceHandler",
        "PlaceValidator",
        "PlaceUnreached",
        "TrackEndpoint",
        "TrackHandler",
        "OrderDbContext",
        "OrderRouter",
        "OrderObserver",
        "PlaceApi",
    ]
    .map(node)
    .into();
    nodes[0].architecture_feature_entry = true;
    nodes[3].architecture_entry = true;
    nodes[4].architecture_entry = true;
    nodes[9].architecture_feature_entry = true;
    GraphView {
        boundary_overview: vertical_slice_overview(),
        nodes,
        boundary_boxes: vec![
            BoundaryBox::group("track".into(), "Track order".into(), vec![4, 5]),
            BoundaryBox::group("place".into(), "Place order".into(), vec![0, 1, 2, 3, 9]),
        ],
        edges: vec![
            link(0, 1, true),
            link(1, 2, true),
            link(1, 3, false),
            link(1, 6, true),
            link(4, 5, true),
            link(5, 6, true),
            link(7, 0, true),
            link(8, 4, false),
            link(9, 1, true),
            link(2, 4, false),
        ],
        ..GraphView::default()
    }
}

fn assert_vertical_slice_positions_survive_reordering(mut graph: GraphView, before: GraphView) {
    graph.edges.reverse();
    graph.boundary_boxes.reverse();
    graph.boundary_boxes[0].members.reverse();
    let positions = |view: GraphView| {
        view.nodes
            .into_iter()
            .map(|node| (node.key, node.position))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(positions(before), positions(arrange(graph)));
}

fn vertical_slice_overview() -> Option<BoundaryOverview> {
    Some(BoundaryOverview {
        layout: LayoutKind::VerticalSlice,
        ..Default::default()
    })
}

#[test]
fn vertical_slice_wraps_a_wide_call_rank_and_keeps_cyclic_members() {
    let mut nodes = vec![node("Entry")];
    nodes[0].architecture_feature_entry = true;
    nodes.extend((0..9).map(|index| node(&format!("Member{index}"))));
    let members: Vec<_> = (0..nodes.len()).collect();
    let mut edges: Vec<_> = (1..nodes.len())
        .map(|target| link(0, target, true))
        .collect();
    edges.push(link(1, 0, true));
    let view = arrange(GraphView {
        boundary_overview: vertical_slice_overview(),
        nodes,
        edges,
        boundary_boxes: vec![BoundaryBox::group(
            "orders".into(),
            "Orders".into(),
            members,
        )],
        ..GraphView::default()
    });
    let mut rows = BTreeMap::new();
    for card in &view.nodes {
        *rows.entry(card.position[1].to_bits()).or_insert(0) += 1;
    }
    assert_eq!(rows.into_values().collect::<Vec<_>>(), [1, 4, 4, 1]);
    for edge in &view.edges {
        check_edge_segments(edge, &view);
    }
}

#[test]
fn dense_fan_out_spreads_successors_across_horizontal_offsets() {
    let mut nodes = vec![node("hub")];
    for index in 0..48 {
        nodes.push(node(&format!("leaf-{index:02}")));
    }
    let view = arrange(GraphView {
        edges: (1..nodes.len())
            .map(|target| link(0, target, true))
            .collect(),
        nodes,
        ..Default::default()
    });
    let hub = &view.nodes[0];
    let leaves = &view.nodes[1..];
    assert!(
        leaves
            .iter()
            .all(|leaf| leaf.position[0] > hub.position[0] + hub.size[0])
    );
    let distinct_x: std::collections::BTreeSet<_> = leaves
        .iter()
        .map(|leaf| leaf.position[0].to_bits())
        .collect();
    assert!(distinct_x.len() > leaves.len() / 3);
    let bundles = &view.boundary_overview.as_ref().unwrap().bundles;
    assert_eq!(bundles.len(), leaves.len());
    for edge in &view.edges {
        check_edge_segments(edge, &view);
    }
}

fn complete_graph(count: usize) -> GraphView {
    GraphView {
        nodes: (0..count)
            .map(|index| node(&format!("course-{index:02}")))
            .collect(),
        edges: (0..count)
            .flat_map(|from| (from + 1..count).map(move |to| link(from, to, true)))
            .collect(),
        ..GraphView::default()
    }
}

#[test]
fn preserves_routes_when_contacts_cannot_be_removed() {
    let mut graph = complete_graph(5);
    let cancel = AtomicBool::new(false);
    let topology = topology::Topology::new(&graph);
    let placement =
        placement::Placement::new(&graph, &topology, LayoutKind::Adaptive, &cancel).unwrap();
    // K5 cannot be embedded in the plane without a crossing or shared run.
    assert!(
        routing::score_trunks(&placement.trunks, &topology)
            .unwrap()
            .has_contacts()
    );
    let bundles = routing::route(&mut graph, &topology, &placement, &cancel).unwrap();
    assert_eq!(bundles.len(), 10);
    placement.apply(&mut graph, &topology);
    for edge in &graph.edges {
        check_edge_segments(edge, &graph);
    }
}

#[test]
fn dense_distinct_crossings_keep_a_bounded_safe_baseline() {
    let mut graph = complete_graph(42);
    let cancel = AtomicBool::new(false);
    let topology = topology::Topology::new(&graph);
    let placement =
        placement::Placement::new(&graph, &topology, LayoutKind::Adaptive, &cancel).unwrap();
    let bundles = routing::route(&mut graph, &topology, &placement, &cancel).unwrap();
    assert_eq!(bundles.len(), graph.edges.len());
    placement.apply(&mut graph, &topology);
    for edge in &graph.edges {
        check_edge_segments(edge, &graph);
    }
}

#[test]
fn compact_headings_use_shortest_unique_suffix() {
    let boxes = [
        BoundaryBox::group(
            "a".into(),
            "src/features/editor/Page.tsx boundary".into(),
            vec![],
        ),
        BoundaryBox::group(
            "b".into(),
            "src/features/viewer/Page.tsx boundary".into(),
            vec![],
        ),
        BoundaryBox::group("c".into(), "src/shared/Catalog.ts".into(), vec![]),
        BoundaryBox::group("d".into(), "Desktop".into(), vec![]),
        BoundaryBox::group("e".into(), "src/example/load.ts".into(), vec![]),
        BoundaryBox::group("f".into(), "src/example/load.js".into(), vec![]),
    ];
    assert_eq!(
        headings::compact(&boxes),
        [
            "editor/Page",
            "viewer/Page",
            "Catalog",
            "Desktop",
            "load.ts",
            "load.js"
        ]
    );
}

#[test]
fn routes_stay_in_canvas_and_avoid_unrelated_card_interiors() {
    let mut input = graph();
    input.edges.push(link(3, 2, true));
    let view = arrange(input);
    for edge in &view.edges {
        check_edge_segments(edge, &view);
    }
    for bundle in &view.boundary_overview.as_ref().unwrap().bundles {
        check_bundle_segments(bundle, &view);
    }
    assert!(layout(graph(), &AtomicBool::new(true)).is_err());
}

fn check_bundle_segments(bundle: &Bundle, view: &GraphView) {
    assert!(
        bundle
            .points
            .iter()
            .all(|point| { (0..2).all(|axis| (0.0..=view.size[axis]).contains(&point[axis])) })
    );
    let edge = &view.edges[bundle.edges[0]];
    let obstacles: Vec<_> = view
        .boundary_boxes
        .iter()
        .filter(|area| !area.members.contains(&edge.from) && !area.members.contains(&edge.to))
        .collect();
    let mut start = bundle.points[0];
    for cubic in bundle.points[1..].as_chunks::<3>().0 {
        let end = cubic[2];
        assert!(
            obstacles
                .iter()
                .all(|area| outside(start, end, area.position, area.size))
        );
        start = end;
    }
}

fn check_edge_segments(edge: &ViewEdge, view: &GraphView) {
    let mut first = edge.points[0];
    for segment in edge.points[1..].as_chunks::<3>().0 {
        let last = segment[2];
        assert!((0..2).all(|axis| (0.0..=view.size[axis]).contains(&last[axis])));
        for (_, card) in view
            .nodes
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != edge.from && *index != edge.to)
        {
            assert!(outside(first, last, card.position, card.size));
        }
        first = last;
    }
}

fn outside(first: [f32; 2], last: [f32; 2], position: [f32; 2], size: [f32; 2]) -> bool {
    (0..2).any(|axis| {
        first[axis].max(last[axis]) <= position[axis]
            || first[axis].min(last[axis]) >= position[axis] + size[axis]
    })
}
