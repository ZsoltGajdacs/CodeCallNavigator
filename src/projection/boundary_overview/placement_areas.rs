//! Continuous geometry guided by the direction and neighborhoods of dependency calls.
use super::{
    Rect, check_cancel,
    placement::{Gaps, MARGIN},
    topology::{Area, Topology},
};
use anyhow::Result;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

#[path = "placement_dependencies.rs"]
mod dependencies;
#[path = "placement_order.rs"]
mod order;
#[path = "placement_separation.rs"]
mod separation;

use dependencies::{Dependencies, Neighbor};
use order::{VerticalOrder, median};

const RELAXATION_PASSES: usize = 3;

#[derive(Clone, Copy)]
struct Trial {
    height_scale: f32,
    reverse_first: bool,
}

pub(super) struct AreaPlacer<'a> {
    packed: &'a [Rect],
    gaps: Gaps,
    dependencies: Dependencies,
    cancel: &'a AtomicBool,
}

impl<'a> AreaPlacer<'a> {
    pub(super) fn new(
        packed: &'a [Rect],
        gaps: Gaps,
        topology: &Topology,
        cancel: &'a AtomicBool,
    ) -> Result<Self> {
        Ok(Self {
            packed,
            gaps,
            dependencies: Dependencies::new(topology, cancel)?,
            cancel,
        })
    }

    pub(super) fn prioritize_boundaries(&mut self, topology: &Topology) {
        self.dependencies
            .components
            .sort_by_cached_key(|component| {
                !component
                    .iter()
                    .any(|&area| matches!(topology.areas[area], Area::Boundary(_)))
            });
    }

    pub(super) fn arrange(&self, height_scale: f32, reverse_first: bool) -> Result<Vec<Rect>> {
        let mut areas = self.packed.to_vec();
        let mut top = MARGIN;
        for component in &self.dependencies.components {
            check_cancel(self.cancel)?;
            if self.dependencies.neighbors[component[0]].is_empty() {
                self.place_detached(&mut areas, component)?;
            } else {
                self.place_connected(
                    &mut areas,
                    component,
                    Trial {
                        height_scale,
                        reverse_first,
                    },
                )?;
            }
            top = move_to_canvas(&mut areas, component, top) + self.gaps.row;
        }
        Ok(areas)
    }

    fn place_connected(&self, areas: &mut [Rect], component: &[usize], trial: Trial) -> Result<()> {
        let mut order =
            VerticalOrder::new(&self.dependencies, self.packed, self.gaps.row, component);
        order.arrange(trial.height_scale, trial.reverse_first, self.cancel)?;
        let by_rank = order.rank_order();
        let primary = mean_width(component, self.packed) + self.gaps.column;
        for &area in &by_rank {
            let y = order.center(area) - areas[area].size[1] / 2.0;
            let x = self.dependencies.ranks[area] as f32 * primary;
            areas[area].origin = [x, y];
        }

        for pass in 0..RELAXATION_PASSES {
            self.place_horizontally(areas, &by_rank, trial.height_scale)?;
            let goals = if pass == 0 {
                order.centers().clone()
            } else {
                self.vertical_goals(areas, &order, component)
            };
            self.separate(areas, &goals)?;
        }
        spread_horizontally(areas, component);
        Ok(())
    }

    fn place_horizontally(
        &self,
        areas: &mut [Rect],
        by_rank: &[usize],
        height_scale: f32,
    ) -> Result<()> {
        // Every proposal reads the same positions. Projecting from left to right
        // then re-establishes the hard direct-call constraints after relaxation.
        let fan = ComponentFan::new(areas, by_rank, &self.dependencies);
        let mut preferred = Vec::with_capacity(by_rank.len());
        for &area in by_rank {
            check_cancel(self.cancel)?;
            let goal = self.horizontal_goal(areas, area, height_scale);
            preferred.push(fan.horizontal(areas[area], goal));
        }
        for (&area, x) in by_rank.iter().zip(preferred) {
            let x = self.dependencies.neighbors[area]
                .iter()
                .filter(|neighbor| neighbor.ordered && neighbor.step < 0)
                .map(|neighbor| {
                    let parent = areas[neighbor.area];
                    let fan = fan_reach(areas[area], parent, height_scale);
                    parent.end(0) + self.gaps.column * 0.75 + fan * 0.28
                })
                .fold(x, f32::max);
            areas[area].origin[0] = x;
        }
        Ok(())
    }

    fn horizontal_goal(&self, areas: &[Rect], area: usize, height_scale: f32) -> f32 {
        let rect = areas[area];
        let rank = self.dependencies.ranks[area];
        let mut total = 0.0;
        let mut weight = 0.0;
        for neighbor in &self.dependencies.neighbors[area] {
            let other = areas[neighbor.area];
            let delta = rank - self.dependencies.ranks[neighbor.area];
            let direction = if delta == 0 {
                -neighbor.step
            } else {
                delta.signum()
            };
            let attraction = attraction(*neighbor, direction);
            let x = other.middle(0)
                + direction as f32
                    * (self.gaps.column
                        + (rect.size[0] + other.size[0]) / 2.0
                        + fan_reach(rect, other, height_scale));
            total += x * attraction;
            weight += attraction;
        }
        let goal = if weight > 0.0 {
            total / weight
        } else {
            rect.middle(0)
        };
        (goal + rect.middle(0)) / 2.0 - rect.size[0] / 2.0
    }

    fn vertical_goals(
        &self,
        areas: &[Rect],
        order: &VerticalOrder<'_>,
        component: &[usize],
    ) -> BTreeMap<usize, f32> {
        component
            .iter()
            .map(|&area| {
                let mut connected: Vec<_> = self.dependencies.neighbors[area]
                    .iter()
                    .map(|neighbor| areas[neighbor.area].middle(1))
                    .collect();
                let seed = order.center(area);
                let target = median(&mut connected).unwrap_or(seed);
                (area, seed * 0.62 + target * 0.38)
            })
            .collect()
    }

    fn place_detached(&self, areas: &mut [Rect], component: &[usize]) -> Result<()> {
        // No edge positions these items. Distribute them around their component
        // center and separate irregular rectangles with the same procedure.
        let spacing = mean_width(component, self.packed) + self.gaps.row;
        let mut goals = BTreeMap::new();
        for (index, &area) in component.iter().enumerate() {
            check_cancel(self.cancel)?;
            let radius = (index as f32).sqrt() * spacing * 0.55;
            let angle = index as f32 * 2.399_963_1;
            areas[area].origin[0] = radius * angle.cos();
            goals.insert(area, radius * angle.sin());
        }
        self.separate(areas, &goals)
    }
}

struct ComponentFan {
    hub: Rect,
    strength: f32,
}

impl ComponentFan {
    fn new(areas: &[Rect], members: &[usize], dependencies: &Dependencies) -> Self {
        let (&hub, degree) = members
            .iter()
            .map(|area| (area, dependencies.neighbors[*area].len()))
            .max_by_key(|&(area, degree)| (degree, std::cmp::Reverse(area)))
            .expect("only connected components use a fan");
        let strength = (degree.saturating_sub(2) as f32).sqrt().min(8.0) / 8.0;
        Self {
            hub: areas[hub],
            strength,
        }
    }

    fn horizontal(&self, rect: Rect, x: f32) -> f32 {
        let distance = rect.middle(1) - self.hub.middle(1);
        let radius = self.hub.size[1].max(self.hub.size[0]) * 0.45;
        let phase = distance / (radius + distance.abs());
        // Splay the upper and lower parts of the component around its hub;
        // equal dependency depth is not a reason to put boxes in one column.
        let bend = self.hub.size[0] * (0.68 * phase + 0.22 * phase * phase);
        let stretch = (x - self.hub.origin[0]) * 0.08;
        x + self.strength * (bend + stretch)
    }
}

fn attraction(neighbor: Neighbor, direction: i64) -> f32 {
    // A downstream node primarily follows the nodes that call into it.
    let incoming = if direction > 0 { 2.3 } else { 1.0 };
    if neighbor.ordered {
        incoming * 1.7
    } else {
        incoming
    }
}

fn fan_reach(rect: Rect, other: Rect, height_scale: f32) -> f32 {
    let dy = rect.middle(1) - other.middle(1);
    let height = rect.size[1].max(other.size[1]);
    let angle = dy / (height + dy.abs());
    let span = rect.size[0].max(other.size[0]);
    // Near the middle of a hub's fan, leave room for more connections. The
    // signed term avoids snapping symmetric siblings onto the same x position.
    span * (0.66 - 0.53 * angle.abs() + 0.22 * angle) / height_scale.sqrt()
}

fn mean_width(component: &[usize], areas: &[Rect]) -> f32 {
    component
        .iter()
        .map(|&area| areas[area].size[0])
        .sum::<f32>()
        / component.len() as f32
}

fn spread_horizontally(areas: &mut [Rect], component: &[usize]) {
    let bounds = |axis| {
        component
            .iter()
            .fold([f32::INFINITY, f32::NEG_INFINITY], |[low, high], &area| {
                [
                    low.min(areas[area].origin[axis]),
                    high.max(areas[area].end(axis)),
                ]
            })
    };
    let [left, right] = bounds(0);
    let [top, bottom] = bounds(1);
    // Use the spare width of a tall component to separate its fans and their
    // routes. Stretching origins preserves every existing rectangle clearance.
    let stretch = (1.42 * (bottom - top) / (right - left)).clamp(1.0, 1.48);
    for &area in component {
        areas[area].origin[0] = left + (areas[area].origin[0] - left) * stretch;
    }
}

fn move_to_canvas(areas: &mut [Rect], component: &[usize], top: f32) -> f32 {
    let origin: [f32; 2] = std::array::from_fn(|axis| {
        component
            .iter()
            .map(|&area| areas[area].origin[axis])
            .fold(f32::INFINITY, f32::min)
    });
    let mut bottom = top;
    for &area in component {
        let rect = &mut areas[area];
        rect.origin = [
            MARGIN + rect.origin[0] - origin[0],
            top + rect.origin[1] - origin[1],
        ];
        bottom = bottom.max(rect.end(1));
    }
    bottom
}
