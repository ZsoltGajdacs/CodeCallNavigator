//! Preserve the projected x coordinates while separating overlapping areas.
use super::{AreaPlacer, BTreeMap, Rect, Result, check_cancel};
use crate::projection::boundary_overview::placement_members::closest_y;
use std::collections::BTreeSet;

const MIN_CLEARANCE: f32 = 32.0;
const BUCKET_WIDTH: f32 = 320.0;
const MAX_BUCKET_SPAN: i64 = 32;

impl AreaPlacer<'_> {
    pub(super) fn separate(&self, areas: &mut [Rect], goals: &BTreeMap<usize, f32>) -> Result<()> {
        let dependencies = &self.dependencies;
        let mut priority: Vec<_> = goals.keys().copied().collect();
        priority.sort_unstable_by(|a, b| {
            let degree = |area: usize| dependencies.neighbors[area].len();
            degree(*b)
                .cmp(&degree(*a))
                .then_with(|| {
                    let area_size = |area: usize| areas[area].size[0] * areas[area].size[1];
                    area_size(*b).total_cmp(&area_size(*a))
                })
                .then_with(|| goals[a].abs().total_cmp(&goals[b].abs()))
                .then(a.cmp(b))
        });

        let mut placed = ByHorizontalExtent::default();
        let clearance = (self.gaps.row * 0.74).max(MIN_CLEARANCE);
        for area in priority {
            check_cancel(self.cancel)?;
            let rect = areas[area];
            let possible = placed.intersecting(rect, clearance * 1.5);
            let mut forbidden: Vec<_> = possible
                .into_iter()
                .filter_map(|other| {
                    let traffic =
                        dependencies.neighbors[area].len() + dependencies.neighbors[other].len();
                    let pad = clearance + (traffic as f32).sqrt().min(8.0) * clearance / 16.0;
                    vertical_interval(rect, areas[other], pad)
                })
                .collect();
            let goal = goals[&area] - rect.size[1] / 2.0;
            areas[area].origin[1] = closest_y(goal, &mut forbidden, None);
            placed.insert(area, rect);
        }
        Ok(())
    }
}

fn vertical_interval(rect: Rect, other: Rect, clearance: f32) -> Option<[f32; 2]> {
    if rect.end(0) + clearance <= other.origin[0] || other.end(0) + clearance <= rect.origin[0] {
        return None;
    }
    Some([
        other.origin[1] - rect.size[1] - clearance,
        other.end(1) + clearance,
    ])
}

#[derive(Default)]
struct ByHorizontalExtent {
    cells: BTreeMap<i64, Vec<usize>>,
    wide: Vec<usize>,
    all: Vec<usize>,
}

impl ByHorizontalExtent {
    fn insert(&mut self, area: usize, rect: Rect) {
        self.all.push(area);
        let (first, last) = buckets(rect, 0.0);
        if last - first > MAX_BUCKET_SPAN {
            self.wide.push(area);
            return;
        }
        for cell in first..=last {
            self.cells.entry(cell).or_default().push(area);
        }
    }

    fn intersecting(&self, rect: Rect, padding: f32) -> Vec<usize> {
        let (first, last) = buckets(rect, padding);
        if last - first > MAX_BUCKET_SPAN {
            return self.all.clone();
        }
        self.cells
            .range(first..=last)
            .flat_map(|(_, items)| items)
            .chain(&self.wide)
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

fn buckets(rect: Rect, padding: f32) -> (i64, i64) {
    let cell = |x: f32| (x / BUCKET_WIDTH).floor() as i64;
    (cell(rect.origin[0] - padding), cell(rect.end(0) + padding))
}
