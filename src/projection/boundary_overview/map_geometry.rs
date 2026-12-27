//! Diagonal segment predicates for the Call map prototype.
use super::Rect;

pub(super) type Point = [f32; 2];

/// A touch along the outline does not enter the card.
pub(in crate::projection::boundary_overview) fn segment_hits_rect(
    a: Point,
    b: Point,
    rect: Rect,
) -> bool {
    let mut enter = 0.0_f32;
    let mut leave = 1.0_f32;
    for axis in 0..2 {
        let low = rect.origin[axis] + 0.001;
        let high = rect.end(axis) - 0.001;
        let delta = b[axis] - a[axis];
        if delta.abs() < f32::EPSILON {
            if a[axis] <= low || a[axis] >= high {
                return false;
            }
        } else {
            let first = (low - a[axis]) / delta;
            let second = (high - a[axis]) / delta;
            enter = enter.max(first.min(second));
            leave = leave.min(first.max(second));
            if enter >= leave {
                return false;
            }
        }
    }
    enter < leave
}

pub(in crate::projection::boundary_overview) fn proper_crossing(
    a: Point,
    b: Point,
    c: Point,
    d: Point,
) -> bool {
    if (0..2).any(|axis| {
        a[axis].min(b[axis]) > c[axis].max(d[axis]) || c[axis].min(d[axis]) > a[axis].max(b[axis])
    }) {
        return false;
    }
    opposite(orientation(a, b, c), orientation(a, b, d))
        && opposite(orientation(c, d, a), orientation(c, d, b))
}

fn orientation(a: Point, b: Point, c: Point) -> f64 {
    let dx = f64::from(b[0]) - f64::from(a[0]);
    let dy = f64::from(b[1]) - f64::from(a[1]);
    dx * (f64::from(c[1]) - f64::from(a[1])) - dy * (f64::from(c[0]) - f64::from(a[0]))
}

fn opposite(first: f64, second: f64) -> bool {
    first * second < 0.0
}

pub(super) fn length(a: Point, b: Point) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// Project the overlapping span onto the first segment. A shallow angle alone
/// is insufficient because widely separated parallel routes are readable.
pub(super) fn parallel_overlap([a, b]: [Point; 2], [c, d]: [Point; 2], gap: f32) -> f32 {
    let span = length(a, b);
    if span < 1.0 {
        return 0.0;
    }
    let axis = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
    let project = |p: Point| {
        let [x, y] = [p[0] - a[0], p[1] - a[1]];
        [x * axis[0] + y * axis[1], y * axis[0] - x * axis[1]]
    };
    let [u, v] = project(c);
    let [r, s] = project(d);
    if v.abs().max(s.abs()) > gap || (v - s).abs() > (u - r).abs() * 0.1 {
        return 0.0;
    }
    (u.max(r).min(span) - u.min(r).max(0.0)).max(0.0)
}

#[test]
fn separates_crossings_touches_and_obstacles() {
    let rect = Rect {
        origin: [2.0, 2.0],
        size: [4.0, 4.0],
    };
    assert!(segment_hits_rect([0.0, 0.0], [8.0, 8.0], rect));
    assert!(!segment_hits_rect([0.0, 2.0], [8.0, 2.0], rect));
    assert!(!segment_hits_rect([0.0, 0.0], [2.0, 2.0], rect));
    assert!(proper_crossing(
        [0.0, 0.0],
        [8.0, 8.0],
        [0.0, 8.0],
        [8.0, 0.0]
    ));
    assert!(!proper_crossing(
        [0.0, 0.0],
        [8.0, 8.0],
        [0.0, 0.0],
        [8.0, 0.0]
    ));
    assert_eq!(
        parallel_overlap([[0.0, 0.0], [8.0, 0.0]], [[2.0, 1.0], [6.0, 1.0]], 2.0),
        4.0
    );
}
