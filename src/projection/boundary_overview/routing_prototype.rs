//! Straight-first Call map routing over the candidate's placed endpoints.
use super::{Obstacles, Point, Port, Rect, Topology, Trunk, check_cancel, positioned_ports};
use crate::projection::boundary_overview::map_geometry::{length as distance, segment_hits_rect};
use anyhow::{Result, ensure};
use std::sync::atomic::AtomicBool;

const CORNER_CLEARANCE: f32 = 3.0;
const MAX_DETOURS: usize = 24;

pub(in crate::projection::boundary_overview) fn trunks(
    topology: &Topology,
    areas: &[Rect],
    cancel: &AtomicBool,
) -> Result<Vec<Trunk>> {
    let router = RoutePlanner {
        areas,
        orthogonal: Obstacles::new(areas),
        cancel,
    };
    topology
        .crossings
        .iter()
        .zip(positioned_ports::locate(topology, areas))
        .map(|(crossing, ports)| {
            check_cancel(cancel)?;
            router.route([crossing.from, crossing.to], ports)
        })
        .collect()
}

struct RoutePlanner<'a> {
    areas: &'a [Rect],
    orthogonal: Obstacles,
    cancel: &'a AtomicBool,
}

impl RoutePlanner<'_> {
    fn route(&self, endpoints: [usize; 2], ports: positioned_ports::Endpoints) -> Result<Trunk> {
        let pairs = facing_pairs(&ports);
        for &pair in &pairs {
            let points = pair.map(|port| port.point);
            if self.clear_crossing(&points, endpoints) {
                return Ok(trunk(pair, points.into()));
            }
        }
        if let Some(route) = self.shifted_straight(endpoints, &pairs) {
            return Ok(route);
        }

        let preferred = pairs[0];
        if let Some(path) = self.local_detours(preferred)? {
            return Ok(trunk(preferred, self.shorten(&path)));
        }

        // The small local search can exhaust its budget in a dense cluster.
        // The existing contour router provides a complete route for disjoint cards.
        let trunk = self
            .orthogonal
            .local_crossing(preferred, [ports.exit, ports.entry])
            .map_or_else(|| self.orthogonal.between(preferred, self.cancel), Ok)?;
        ensure!(
            self.clear_crossing(&trunk.vertices, endpoints),
            "Call map route {} to {} crosses an unrelated endpoint",
            endpoints[0],
            endpoints[1]
        );
        Ok(Trunk {
            vertices: self.shorten(&trunk.vertices),
            sides: trunk.sides,
        })
    }

    fn clear_crossing(&self, points: &[Point], endpoints: [usize; 2]) -> bool {
        points.windows(2).all(|segment| {
            self.areas.iter().enumerate().all(|(index, &area)| {
                endpoints.contains(&index) || !segment_hits_rect(segment[0], segment[1], area)
            })
        })
    }

    fn shifted_straight(&self, endpoints: [usize; 2], pairs: &[[Port; 2]]) -> Option<Trunk> {
        let areas = endpoints.map(|index| self.areas[index]);
        let shifts = [0.5, 0.25, 0.75, 0.05, 0.95];
        pairs.iter().find_map(|&pair| {
            shifts.into_iter().find_map(|from| {
                shifts.into_iter().find_map(|to| {
                    let shift = [from, to];
                    let points = std::array::from_fn(|i| shifted_port(pair[i], areas[i], shift[i]));
                    (pair_faces(pair, points) && self.clear_crossing(&points, endpoints))
                        .then(|| trunk(pair, points.into()))
                })
            })
        })
    }

    fn local_detours(&self, ports: [Port; 2]) -> Result<Option<Vec<Point>>> {
        let mut path = ports.map(port_exit).to_vec();
        for _ in 0..MAX_DETOURS {
            check_cancel(self.cancel)?;
            let Some((segment, blocker)) = self.path_blocker(&path) else {
                path.insert(0, ports[0].point);
                path.push(ports[1].point);
                return Ok(Some(path));
            };
            let chord = [path[segment], path[segment + 1]];
            let Some(corners) = self.bypass(blocker, chord, &path) else {
                return Ok(None);
            };
            path.splice(segment + 1..segment + 1, corners);
        }
        Ok(None)
    }

    fn shorten(&self, path: &[Point]) -> Vec<Point> {
        let mut start = 0;
        let mut result = vec![path[0]];
        while start + 1 < path.len() {
            let from = path[start];
            start = (start + 2..path.len())
                .rev()
                .find(|&next| {
                    self.areas
                        .iter()
                        .all(|&area| !segment_hits_rect(from, path[next], area))
                })
                .unwrap_or(start + 1);
            result.push(path[start]);
        }
        result
    }

    fn path_blocker(&self, path: &[Point]) -> Option<(usize, Rect)> {
        path.windows(2).enumerate().find_map(|(segment, points)| {
            self.blocker(points[0], points[1])
                .map(|area| (segment, area))
        })
    }

    fn blocker(&self, from: Point, to: Point) -> Option<Rect> {
        let direction = [to[0] - from[0], to[1] - from[1]];
        let along = |area: Rect| {
            (area.middle(0) - from[0]) * direction[0] + (area.middle(1) - from[1]) * direction[1]
        };
        self.areas
            .iter()
            .copied()
            .filter(|&area| segment_hits_rect(from, to, area))
            .min_by(|&a, &b| along(a).total_cmp(&along(b)))
    }

    fn bypass(&self, blocker: Rect, chord: [Point; 2], path: &[Point]) -> Option<Vec<Point>> {
        let corners = clearance_corners(blocker);
        let candidates = (0..4).flat_map(|corner| {
            [
                vec![corners[corner]],
                vec![corners[corner], corners[(corner + 1) % 4]],
                vec![corners[corner], corners[(corner + 3) % 4]],
            ]
        });
        candidates
            .filter(|points| points.iter().all(|point| !path.contains(point)))
            .filter_map(|points| {
                self.detour_cost(&points, blocker, chord)
                    .map(|cost| (cost, points))
            })
            .min_by(|(a, _), (b, _)| a.compare(*b))
            .map(|(_, points)| points)
    }

    fn detour_cost(&self, corners: &[Point], blocker: Rect, [a, b]: [Point; 2]) -> Option<Cost> {
        let mut cost = Cost {
            blocked: 0,
            length: 0.0,
        };
        let mut previous = a;
        for next in corners.iter().copied().chain([b]) {
            if segment_hits_rect(previous, next, blocker) {
                return None;
            }
            cost.blocked += usize::from(self.blocker(previous, next).is_some());
            cost.length += distance(previous, next);
            previous = next;
        }
        Some(cost)
    }
}

#[derive(Clone, Copy)]
struct Cost {
    blocked: usize,
    length: f32,
}

impl Cost {
    fn compare(self, other: Self) -> std::cmp::Ordering {
        self.blocked
            .cmp(&other.blocked)
            .then_with(|| self.length.total_cmp(&other.length))
    }
}

fn facing_pairs(ports: &positioned_ports::Endpoints) -> Vec<[Port; 2]> {
    let all: Vec<_> = ports
        .exit
        .into_iter()
        .flat_map(|from| ports.entry.into_iter().map(move |to| [from, to]))
        .collect();
    let mut facing: Vec<_> = all
        .iter()
        .copied()
        .filter(|&pair| pair_faces(pair, pair.map(|port| port.point)))
        .collect();
    if facing.is_empty() {
        facing = all;
    }
    facing.sort_by(|[a, b], [c, d]| {
        distance(a.point, b.point).total_cmp(&distance(c.point, d.point))
    });
    facing
}

fn faces(port: Port, point: Point) -> bool {
    let axis = port.side.axis();
    (point[axis] - port.point[axis]) * port.side.sign() >= 0.0
}

fn pair_faces([a, b]: [Port; 2], points: [Point; 2]) -> bool {
    faces(a, points[1]) && faces(b, points[0])
}

fn shifted_port(port: Port, rect: Rect, fraction: f32) -> Point {
    let tangent = 1 - port.side.axis();
    let side = rect.origin[tangent] + rect.size[tangent] * fraction;
    let mut point = port.point;
    // Keep a share of the allocated port spacing so reciprocal lanes stay apart.
    point[tangent] = 0.25 * point[tangent] + 0.75 * side;
    point
}

fn port_exit(port: Port) -> Point {
    let mut point = port.point;
    point[port.side.axis()] += port.side.sign() * CORNER_CLEARANCE;
    point
}

fn clearance_corners(rect: Rect) -> [Point; 4] {
    let [x, y] = rect.origin.map(|coordinate| coordinate - CORNER_CLEARANCE);
    let right = rect.end(0) + CORNER_CLEARANCE;
    let bottom = rect.end(1) + CORNER_CLEARANCE;
    [[x, y], [right, y], [right, bottom], [x, bottom]]
}

fn trunk(ports: [Port; 2], vertices: Vec<Point>) -> Trunk {
    Trunk {
        sides: ports.map(|port| port.side),
        vertices,
    }
}
