use super::*;
use crate::projection::{ViewEdge, ViewNode, boundaries::BoundaryBox};

fn view(edges: &[(usize, usize)]) -> GraphView {
    let mut nodes: Vec<_> = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "outside"]
        .into_iter()
        .map(|key| ViewNode {
            key: key.into(),
            ..Default::default()
        })
        .collect();
    nodes[4].size = [300.0, 96.0];
    let edges = edges
        .iter()
        .map(|&(from, to)| ViewEdge {
            from,
            to,
            snapshot_edges: vec![42],
            ..Default::default()
        })
        .collect();
    let group = BoundaryBox::group("area".into(), "Area".into(), (0..10).collect());
    super::super::layout(
        GraphView {
            nodes,
            edges,
            boundary_boxes: vec![group],
            ..Default::default()
        },
        &AtomicBool::new(false),
    )
    .unwrap()
}

fn position(view: &GraphView, trace: &GeometryOverrides, index: usize) -> [f32; 2] {
    trace
        .cards
        .get(&index)
        .copied()
        .unwrap_or(view.nodes[index].position)
}

#[test]
fn keeps_selected_anchor_and_places_incoming_and_outgoing_on_distinct_sides() {
    let view = view(&[(2, 1), (1, 5), (4, 1), (1, 4), (2, 10)]);
    let input = view
        .boundary_overview
        .as_ref()
        .unwrap()
        .trace
        .as_ref()
        .unwrap();
    let cancel = AtomicBool::new(false);
    let trace = input.trace("b", &cancel).unwrap().unwrap();
    let anchor = position(&view, &trace, 1);
    let base = view.nodes[1].position;
    assert_eq!(input.class_index("b"), Some(1));
    assert_eq!(input.class_index("outside"), None);
    assert_eq!(anchor[1], base[1]);
    if anchor[0] != base[0] {
        assert_eq!(trace.boxes[&0].position[0], MARGIN);
    }
    assert!(position(&view, &trace, 2)[0] < anchor[0]);
    assert!(position(&view, &trace, 5)[0] > anchor[0]);
    assert_eq!(
        position(&view, &trace, 4)[0] < anchor[0],
        view.nodes[4].position[0] < base[0]
    );
    assert_eq!(position(&view, &trace, 10), view.nodes[10].position);
    assert_eq!(trace.edges[&2].last().unwrap()[0], anchor[0]);
    assert_eq!(trace.edges[&3][0][0], anchor[0] + view.nodes[1].size[0]);
    assert_ne!(trace.edges[&2], trace.edges[&3]);
    assert_ne!(
        trace.edges[&0].last().unwrap()[1],
        trace.edges[&2].last().unwrap()[1]
    );
    assert_ne!(trace.edges[&1][0][1], trace.edges[&3][0][1]);
    check_local_route_safety(&view, &trace);
    assert!(
        trace.edges.contains_key(&4),
        "moved card's expanded external edge follows its port"
    );
    assert_eq!(view.edges[2].snapshot_edges, [42]);
    assert!(input.trace("outside", &cancel).unwrap().is_none());
    reroutes_crossing_when_only_another_member_moves(input, &cancel);
}

fn reroutes_crossing_when_only_another_member_moves(input: &Input, cancel: &AtomicBool) {
    let mut cards = input.cards.clone();
    cards[9].origin[0] += 1.0;
    let trace = input
        .overrides(
            Effective {
                cards,
                areas: input.areas.clone(),
            },
            Selection {
                index: 1,
                owner: input.topology.owners[1],
            },
            cancel,
        )
        .unwrap();
    assert_eq!(trace.cards.keys().copied().collect::<Vec<_>>(), [9]);
    assert!(trace.bundles.is_empty());
    assert!(
        trace.edges.contains_key(&4),
        "another member invalidates the crossing lead"
    );
}

#[test]
fn repacks_free_cards_and_preserves_unobstructed_members() {
    let rect = |origin, size| Rect { origin, size };
    let mut cards = [
        rect([503.0, 440.0], [248.0, 85.0]),
        rect([917.0, 590.0], [256.0, 120.0]),
        rect([328.0, 690.0], [248.0, 150.0]),
        rect([801.0, 410.0], [248.0, 110.0]),
        rect([305.0, 900.0], [298.0, 88.0]),
    ];
    let original = cards;
    let related = [
        (
            1,
            Relationship {
                incoming: true,
                outgoing: false,
            },
        ),
        (
            2,
            Relationship {
                incoming: false,
                outgoing: true,
            },
        ),
    ]
    .into();
    repack::Repack {
        members: &[0, 1, 2, 3, 4],
        selected: 0,
        related: &related,
        area: rect([80.0, 120.0], [1400.0, 1100.0]),
        member_header: LayoutKind::Adaptive.member_header(),
    }
    .apply(&mut cards, &AtomicBool::new(false))
    .unwrap();

    assert!(same_rect(cards[0], original[0]));
    assert!(cards[1].end(0) < cards[0].origin[0]);
    assert!(cards[0].end(0) < cards[2].origin[0]);
    assert!(!same_rect(cards[3], original[3]));
    assert!(same_rect(cards[4], original[4]));
    for (index, first) in cards.iter().enumerate() {
        for second in &cards[index + 1..] {
            assert!((0..2).any(|axis| first.end(axis) <= second.origin[axis]
                || second.end(axis) <= first.origin[axis]));
        }
    }
}

fn check_local_route_safety(view: &GraphView, trace: &GeometryOverrides) {
    let center = |index| position(view, trace, index)[1] + view.nodes[index].size[1] / 2.0;
    assert_eq!(
        trace.edges[&1][0][1] < trace.edges[&3][0][1],
        center(5) < center(4),
    );
    for (&edge, points) in trace.edges.range(..4) {
        let edge = &view.edges[edge];
        let mut start = points[0];
        for segment in points[1..].as_chunks::<3>().0 {
            let end = segment[2];
            assert!(start[0] == end[0] || start[1] == end[1]);
            for (node, item) in view
                .nodes
                .iter()
                .enumerate()
                .filter(|(node, _)| *node != edge.from && *node != edge.to)
            {
                let origin = position(view, trace, node);
                assert!((0..2).any(|axis| start[axis].max(end[axis]) <= origin[axis]
                    || start[axis].min(end[axis]) >= origin[axis] + item.size[axis]));
            }
            start = end;
        }
    }
}

#[test]
fn grows_only_when_a_side_is_missing_and_keeps_active_geometry_nonnegative() {
    let view = view(&[(2, 0)]);
    let input = view
        .boundary_overview
        .as_ref()
        .unwrap()
        .trace
        .as_ref()
        .unwrap();
    let cancel = AtomicBool::new(false);
    let trace = input.trace("a", &cancel).unwrap().unwrap();
    let area = trace.boxes[&0];
    assert!(area.size[0] > view.boundary_boxes[0].size[0]);
    assert!(area.position[0] >= 0.0);
    assert!(position(&view, &trace, 2)[0] < position(&view, &trace, 0)[0]);
    assert!(trace.size[0] >= area.position[0] + area.size[0]);
    assert!(
        trace
            .edges
            .values()
            .flatten()
            .all(|point| point.iter().all(|&axis| axis >= 0.0))
    );
    assert!(input.trace("a", &AtomicBool::new(true)).is_err());
    assert!(input.trace("j", &cancel).unwrap().is_none());
}

#[test]
fn moves_only_obstacles_that_intersect_the_expanded_boundary() {
    let area = |origin, size| Rect { origin, size };
    let mut areas = [
        area([48.0, 48.0], [250.0, 300.0]),
        area([260.0, 125.0], [120.0, 130.0]),
        area([550.0, 60.0], [120.0, 130.0]),
    ];
    let fixed = areas[2];
    let moved = obstacles::make_room(&mut areas, 0, &AtomicBool::new(false)).unwrap();
    assert_eq!(moved, [(1, [63.0, 0.0])]);
    assert_eq!(areas[1].origin, [323.0, 125.0]);
    assert!(same_rect(areas[2], fixed));
}
