//! Place the imperative shell rail above the functional core.
use super::{
    Rect, check_cancel,
    placement::{Gaps, MARGIN},
    placement_rows::{RowLayout, measure},
    topology::{Area, Topology},
};
use crate::projection::GraphView;
use anyhow::Result;
use codecallnavigator::architecture::style::IMPERATIVE_SHELL_ROLE;
use std::sync::atomic::AtomicBool;

pub(super) fn arrange(
    mut areas: Vec<Rect>,
    topology: &Topology,
    view: &GraphView,
    cancel: &AtomicBool,
) -> Result<Vec<Rect>> {
    let mut shell = Vec::new();
    let mut core = Vec::new();
    let mut outside = Vec::new();
    for (index, area) in topology.areas.iter().enumerate() {
        check_cancel(cancel)?;
        match area {
            Area::Boundary(group) if view.boundary_boxes[*group].name == IMPERATIVE_SHELL_ROLE => {
                shell.push(index);
            }
            Area::Boundary(_) => core.push(index),
            Area::Class(_) => outside.push(index),
        }
    }

    let gaps = Gaps::for_areas(&areas);
    let role_rows = [shell, core]
        .iter()
        .filter(|row| !row.is_empty())
        .map(|row| measure(row, &areas, gaps.column))
        .collect::<Vec<_>>();
    let width = role_rows
        .iter()
        .map(|row| row.size[0])
        .chain(outside.iter().map(|&index| areas[index].size[0]))
        .fold(0.0, f32::max);
    let layout = RowLayout {
        width,
        start: [MARGIN; 2],
        column_gap: gaps.column,
        row_gap: gaps.row,
    };
    let outside_rows = layout.wrap(&outside, &areas, cancel)?;
    let outside_start = layout.place(&mut areas, &role_rows, cancel)?;
    RowLayout {
        start: [MARGIN, outside_start],
        ..layout
    }
    .place(&mut areas, &outside_rows, cancel)?;
    Ok(areas)
}
