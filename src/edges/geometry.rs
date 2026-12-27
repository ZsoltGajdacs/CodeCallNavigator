//! Screen-space cubic tessellation with bounded visual error and subdivision work.
pub(super) use crate::projection::route_geometry::{distance_squared, flatten};

pub(super) fn bounds(points: &[[f32; 2]]) -> [f32; 4] {
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for &[x, y] in points {
        bounds[0] = bounds[0].min(x);
        bounds[1] = bounds[1].min(y);
        bounds[2] = bounds[2].max(x);
        bounds[3] = bounds[3].max(y);
    }
    bounds
}

/// Endpoint direction remains independent of tessellation tolerance and zoom.
pub(super) fn arrow_direction(points: &[[f32; 2]]) -> Option<([f32; 2], f32)> {
    let &tip = points.last()?;
    let &previous = points.iter().rev().find(|&&point| point != tip)?;
    Some((tip, (tip[1] - previous[1]).atan2(tip[0] - previous[0])))
}
