//! Four-sided obstacle-aware paths for freely positioned rectangles.
#[path = "routing_escape.rs"]
mod escape;

use super::{Point, Rect, Side, Trunk, ranking::Quality, score};
use anyhow::Result;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

pub(super) const CLEARANCE: f32 = 8.0;
const REFINE_GUIDE_RADIUS: usize = 3;
const REFINE_PORT_PAIRS: usize = 6;
const OBSTACLE_BAND: f32 = 192.0;
const MAX_OBSTACLE_BANDS: i64 = 32;

#[derive(Clone, Copy)]
pub(in crate::projection::boundary_overview) struct Port {
    pub(super) side: Side,
    pub(super) point: Point,
    exit: Point,
}

impl Port {
    pub(in crate::projection::boundary_overview) fn new(
        side: Side,
        area: Rect,
        fraction: f32,
    ) -> Self {
        let fixed = side.axis();
        let tangent = 1 - fixed;
        let mut point = area.origin;
        point[fixed] = side.coordinate(area);
        point[tangent] += area.size[tangent] * fraction;
        let mut exit = point;
        exit[fixed] += side.sign() * CLEARANCE;
        Self { side, point, exit }
    }

    pub(super) fn inward(side: Side, point: Point) -> Self {
        let mut exit = point;
        exit[side.axis()] -= side.sign() * CLEARANCE;
        Self { side, point, exit }
    }
}

pub(super) use escape::ExteriorTracks;

pub(super) struct RoutePorts<'a> {
    pub(super) preferred: [Port; 2],
    pub(super) choices: [[Port; 4]; 2],
    pub(super) exterior: &'a mut ExteriorTracks,
}

pub(super) struct Obstacles {
    inflated: Vec<Obstacle>,
    guides: [Vec<f32>; 2],
    by_axis: [ObstacleBands; 2],
}

struct Obstacle {
    low: Point,
    high: Point,
}

impl Obstacles {
    pub(super) fn new(areas: &[Rect]) -> Self {
        let inflated: Vec<_> = areas
            .iter()
            .map(|rect| Obstacle {
                low: rect.origin.map(|coord| coord - CLEARANCE),
                high: std::array::from_fn(|axis| rect.end(axis) + CLEARANCE),
            })
            .collect();
        let guides = std::array::from_fn(|axis| {
            let mut guides: Vec<_> = inflated
                .iter()
                .flat_map(|rect| [rect.low[axis], rect.high[axis]])
                .collect();
            guides.sort_unstable_by(f32::total_cmp);
            guides.dedup();
            guides
        });
        let by_axis = std::array::from_fn(|axis| ObstacleBands::new(&inflated, axis));
        Self {
            inflated,
            guides,
            by_axis,
        }
    }

    pub(super) fn quick(
        &self,
        ports: RoutePorts<'_>,
        quality: impl Fn(&Trunk) -> Quality,
        cancel: &AtomicBool,
    ) -> Result<Trunk> {
        let mut best = None;
        self.simple_paths(ports.preferred, 2, |candidate| {
            Candidate::consider(&mut best, candidate, &quality)
        });
        for pair in portal_pairs(ports.choices).into_iter().take(2) {
            self.simple_paths(pair, 1, |candidate| {
                Candidate::consider(&mut best, candidate, &quality)
            });
        }
        match best {
            Some(candidate) => Ok(candidate.route),
            None => escape::around(self, ports.preferred, ports.exterior, cancel),
        }
    }

    pub(super) fn between(&self, ports: [Port; 2], cancel: &AtomicBool) -> Result<Trunk> {
        let mut best = None;
        self.simple_paths(ports, 2, |candidate| {
            Candidate::consider(&mut best, candidate, &uncontested);
        });
        match best {
            Some(candidate) => Ok(candidate.route),
            None => escape::around(self, ports, &mut ExteriorTracks::default(), cancel),
        }
    }

    pub(super) fn local_crossing(
        &self,
        preferred: [Port; 2],
        choices: [[Port; 4]; 2],
    ) -> Option<Trunk> {
        let mut best = None;
        self.simple_paths(preferred, 2, |path| {
            Candidate::consider(&mut best, path, &uncontested)
        });
        if best.is_none() {
            for pair in portal_pairs(choices).into_iter().take(6) {
                self.simple_paths(pair, 2, |path| {
                    Candidate::consider(&mut best, path, &uncontested)
                });
            }
        }
        best.map(|candidate| candidate.route)
    }

    pub(super) fn refine(
        &self,
        ports: [[Port; 4]; 2],
        baseline: &Trunk,
        quality: impl Fn(&Trunk) -> Quality,
    ) -> Trunk {
        let mut best = Some(Candidate {
            route: baseline.clone(),
            quality: quality(baseline),
        });
        for pair in portal_pairs(ports).into_iter().take(REFINE_PORT_PAIRS) {
            self.simple_paths(pair, REFINE_GUIDE_RADIUS, |candidate| {
                Candidate::consider(&mut best, candidate, &quality);
            });
        }
        best.expect("refinement starts with the current route")
            .route
    }

    fn simple_paths(&self, [a, b]: [Port; 2], guide_radius: usize, mut accept: impl FnMut(Trunk)) {
        // Both elbows are contained in the two axis sweeps through the exit points.
        for axis in 0..2 {
            let between = (a.exit[axis] + b.exit[axis]) * 0.5;
            let mut candidates = vec![a.exit[axis], b.exit[axis], between];
            candidates.extend(self.nearest_guides(axis, between, guide_radius));
            for coordinate in candidates {
                let mut first = a.exit;
                let mut second = b.exit;
                first[axis] = coordinate;
                second[axis] = coordinate;
                let path = [a.exit, first, second, b.exit];
                if path.windows(2).all(|pair| self.clear(pair[0], pair[1])) {
                    accept(trunk(a, b, path));
                }
            }
        }
    }

    fn nearest_guides(
        &self,
        axis: usize,
        value: f32,
        radius: usize,
    ) -> impl Iterator<Item = f32> + '_ {
        let guides = &self.guides[axis];
        let right = guides.partition_point(|coord| *coord < value);
        let left = right.saturating_sub(radius);
        let right = (right + radius).min(guides.len());
        guides[left..right].iter().copied()
    }

    pub(super) fn clear(&self, a: Point, b: Point) -> bool {
        let axis = usize::from(a[0] == b[0]);
        let across = 1 - axis;
        let fixed = a[across];
        let low = a[axis].min(b[axis]);
        let high = a[axis].max(b[axis]);
        self.by_axis[across].at(fixed).all(|id| {
            let area = &self.inflated[id];
            fixed <= area.low[across]
                || fixed >= area.high[across]
                || high <= area.low[axis]
                || low >= area.high[axis]
        })
    }
}

struct Candidate {
    route: Trunk,
    quality: Quality,
}

impl Candidate {
    fn consider(best: &mut Option<Self>, route: Trunk, measure: &impl Fn(&Trunk) -> Quality) {
        let quality = measure(&route);
        if best
            .as_ref()
            .is_none_or(|current| quality.compare(current.quality).is_lt())
        {
            *best = Some(Self { route, quality });
        }
    }
}

fn portal_pairs([from, to]: [[Port; 4]; 2]) -> Vec<[Port; 2]> {
    let mut pairs: Vec<_> = from.into_iter().flat_map(|a| to.map(|b| [a, b])).collect();
    let gap = |[a, b]: &[Port; 2]| score::distance(a.exit, b.exit);
    pairs.sort_by(|a, b| gap(a).total_cmp(&gap(b)));
    pairs
}

#[derive(Default)]
struct ObstacleBands {
    bins: BTreeMap<i64, Vec<usize>>,
    wide: Vec<usize>,
}

impl ObstacleBands {
    fn new(obstacles: &[Obstacle], axis: usize) -> Self {
        let mut index = Self::default();
        for (id, obstacle) in obstacles.iter().enumerate() {
            let [first, last] = [obstacle.low[axis], obstacle.high[axis]].map(obstacle_band);
            if last - first >= MAX_OBSTACLE_BANDS {
                index.wide.push(id);
                continue;
            }
            for band in first..=last {
                index.bins.entry(band).or_default().push(id);
            }
        }
        index
    }

    fn at(&self, coordinate: f32) -> impl Iterator<Item = usize> + '_ {
        self.bins
            .get(&obstacle_band(coordinate))
            .into_iter()
            .flatten()
            .chain(&self.wide)
            .copied()
    }
}

fn obstacle_band(coordinate: f32) -> i64 {
    (coordinate / OBSTACLE_BAND).floor() as i64
}

fn uncontested(trunk: &Trunk) -> Quality {
    Quality::new(trunk, score::Contacts::default())
}

pub(super) fn trunk(start: Port, end: Port, middle: impl IntoIterator<Item = Point>) -> Trunk {
    let vertices = simplify([start.point].into_iter().chain(middle).chain([end.point]));
    Trunk {
        vertices,
        sides: [start.side, end.side],
    }
}

fn simplify(points: impl IntoIterator<Item = Point>) -> Vec<Point> {
    let mut result: Vec<Point> = Vec::new();
    for point in points {
        if result.last() == Some(&point) {
            continue;
        }
        if let [.., before, last] = result.as_mut_slice()
            && (0..2).any(|axis| {
                before[axis] == last[axis]
                    && last[axis] == point[axis]
                    && (before[1 - axis].min(point[1 - axis])
                        ..=before[1 - axis].max(point[1 - axis]))
                        .contains(&last[1 - axis])
            })
        {
            *last = point;
        } else {
            result.push(point);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(areas: &[Rect]) -> Trunk {
        let [from, to] = Side::horizontal_pair(areas[0], areas[1]);
        let ports = |area| Side::ALL.map(|side| Port::new(side, area, 0.5));
        Obstacles::new(areas)
            .quick(
                RoutePorts {
                    preferred: [Port::new(from, areas[0], 0.5), Port::new(to, areas[1], 0.5)],
                    choices: [ports(areas[0]), ports(areas[1])],
                    exterior: &mut ExteriorTracks::default(),
                },
                uncontested,
                &AtomicBool::new(false),
            )
            .unwrap()
    }

    #[test]
    fn chooses_vertical_ports_for_an_unblocked_vertical_route() {
        let areas = [
            Rect {
                origin: [80.0, 60.0],
                size: [100.0, 80.0],
            },
            Rect {
                origin: [80.0, 310.0],
                size: [100.0, 80.0],
            },
        ];
        let route = route(&areas);
        assert_eq!(route.sides, [Side::Bottom, Side::Top]);
        assert_eq!(route.vertices, [[130.0, 140.0], [130.0, 310.0]]);
    }

    #[test]
    fn bends_around_an_unrelated_area_instead_of_crossing_its_interior() {
        let barrier = Rect {
            origin: [70.0, 190.0],
            size: [120.0, 60.0],
        };
        let areas = [
            Rect {
                origin: [80.0, 60.0],
                size: [100.0, 80.0],
            },
            Rect {
                origin: [80.0, 310.0],
                size: [100.0, 80.0],
            },
            barrier,
        ];
        let route = route(&areas);
        assert!(route.vertices.len() > 2);
        assert_clear(&route, barrier);
        let mut tracks = ExteriorTracks::default();
        let obstacles = Obstacles::new(&areas);
        let ports = [areas[0], areas[1]].map(|area| Port::new(Side::Left, area, 0.5));
        for _ in 0..12 {
            let detour =
                escape::around(&obstacles, ports, &mut tracks, &AtomicBool::new(false)).unwrap();
            assert!(
                detour
                    .vertices
                    .iter()
                    .flatten()
                    .all(|&coordinate| coordinate >= 0.0)
            );
            assert_clear(&detour, barrier);
        }
    }

    fn assert_clear(route: &Trunk, barrier: Rect) {
        for segment in route.vertices.windows(2) {
            assert!((0..2).any(|axis| {
                segment[0][axis].max(segment[1][axis]) <= barrier.origin[axis]
                    || segment[0][axis].min(segment[1][axis]) >= barrier.end(axis)
            }));
        }
    }
}
