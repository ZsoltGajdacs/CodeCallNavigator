//! Shift only boxes intersecting the selected boundary's effective rectangle.
use super::{GUTTER, MARGIN, Rect, check_cancel, translated};
use anyhow::{Context, Result};
use std::sync::atomic::AtomicBool;

pub(super) fn make_room(
    areas: &mut [Rect],
    selected: usize,
    cancel: &AtomicBool,
) -> Result<Vec<(usize, [f32; 2])>> {
    let mut fixed = vec![areas[selected]];
    let mut blocked = Vec::new();
    for (index, &rect) in areas
        .iter()
        .enumerate()
        .filter(|&(index, _)| index != selected)
    {
        if overlaps(rect, areas[selected]) {
            blocked.push(index);
        } else {
            fixed.push(rect);
        }
    }
    let mut moved = Vec::with_capacity(blocked.len());
    for index in blocked {
        check_cancel(cancel)?;
        let original = areas[index];
        let shift = nearest_clear(original, &fixed, cancel)?;
        areas[index] = translated(original, shift);
        fixed.push(areas[index]);
        moved.push((index, shift));
    }
    Ok(moved)
}

fn nearest_clear(rect: Rect, fixed: &[Rect], cancel: &AtomicBool) -> Result<[f32; 2]> {
    let mut best = None;
    for &other in fixed {
        check_cancel(cancel)?;
        for shift in beside(rect, other) {
            if best.is_some_and(|previous| distance(previous) <= distance(shift)) {
                continue;
            }
            let moved = translated(rect, shift);
            if is_clear(moved, fixed) {
                best = Some(shift);
            }
        }
    }
    best.context("Cannot clear a boundary obstacle around the selected class")
}

fn distance(shift: [f32; 2]) -> f32 {
    shift[0].abs() + shift[1].abs()
}

fn beside(rect: Rect, other: Rect) -> [[f32; 2]; 4] {
    let clearance = GUTTER + 1.0;
    [
        [other.origin[0] - clearance - rect.end(0), 0.0],
        [other.end(0) + clearance - rect.origin[0], 0.0],
        [0.0, other.origin[1] - clearance - rect.end(1)],
        [0.0, other.end(1) + clearance - rect.origin[1]],
    ]
}

fn is_clear(rect: Rect, fixed: &[Rect]) -> bool {
    rect.origin.iter().all(|&axis| axis >= MARGIN)
        && fixed.iter().all(|&other| !overlaps(rect, other))
}

fn overlaps(left: Rect, right: Rect) -> bool {
    (0..2).all(|axis| {
        left.origin[axis] < right.end(axis) + GUTTER && right.origin[axis] < left.end(axis) + GUTTER
    })
}
