//! Call map links keep local paths short even in a dense component.
use super::{
    Bundle, Obstacles, Point, Rect, Side, Topology, check_cancel, cubic, positioned_ports, score,
};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

pub(in crate::projection::boundary_overview) fn bundles(
    topology: &Topology,
    areas: &[Rect],
    cancel: &AtomicBool,
) -> Result<Vec<Bundle>> {
    let obstacles = Obstacles::new(areas);
    let ports = positioned_ports::locate(topology, areas);
    topology
        .crossings
        .iter()
        .zip(ports)
        .map(|(crossing, ports)| {
            check_cancel(cancel)?;
            let sides = facing_sides(areas[crossing.from], areas[crossing.to]);
            let preferred = [ports.port(false, sides[0]), ports.port(true, sides[1])];
            let anchors = preferred.map(|port| port.point);
            let distance = score::distance(anchors[0], anchors[1]);
            let local = obstacles
                .local_crossing(preferred, [ports.exit, ports.entry])
                .filter(|trunk| score::length(&trunk.vertices) <= distance * 1.25 + 96.0);
            // Dense groups can block every short orthogonal path. A direct curve
            // stays within the local area and the canvas paints opaque cards above it.
            let points = local.map_or_else(
                || curve(anchors, sides[0].axis()),
                |trunk| cubic(trunk.vertices),
            );
            Ok(Bundle {
                edges: crossing.edges.clone(),
                label: midpoint(&points),
                points,
            })
        })
        .collect()
}

fn facing_sides(from: Rect, to: Rect) -> [Side; 2] {
    let right = from.end(0) <= to.origin[0];
    let left = to.end(0) <= from.origin[0];
    let below = from.end(1) <= to.origin[1];
    let above = to.end(1) <= from.origin[1];
    let separated_horizontally = right || left;
    let separated_vertically = below || above;
    let width = (to.middle(0) - from.middle(0)).abs();
    let height = (to.middle(1) - from.middle(1)).abs();
    let vertical = if below {
        [Side::Bottom, Side::Top]
    } else {
        [Side::Top, Side::Bottom]
    };
    match (separated_horizontally, separated_vertically) {
        (true, false) => Side::horizontal_pair(from, to),
        (true, true) if width >= height => Side::horizontal_pair(from, to),
        _ => vertical,
    }
}

fn curve([a, b]: [Point; 2], axis: usize) -> Vec<Point> {
    let mut exit = a;
    let mut entry = b;
    let gap = b[axis] - a[axis];
    let tangent = (gap * 0.4).clamp(-160.0, 160.0);
    exit[axis] += tangent;
    entry[axis] -= tangent;
    vec![a, exit, entry, b]
}

fn midpoint(points: &[Point]) -> Point {
    let segment = points
        .windows(4)
        .step_by(3)
        .max_by(|a, b| score::distance(a[0], a[3]).total_cmp(&score::distance(b[0], b[3])));
    segment.map_or(points[0], |p| {
        std::array::from_fn(|axis| {
            (p[0][axis] + 3.0 * p[1][axis] + 3.0 * p[2][axis] + p[3][axis]) / 8.0
        })
    })
}
