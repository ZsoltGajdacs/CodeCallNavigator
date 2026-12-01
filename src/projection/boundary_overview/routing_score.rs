//! Compare the actual orthogonal segments that will be rendered.
use super::{super::topology::Crossing, Point, Trunk};
use std::{cmp::Ordering, collections::BTreeSet};

#[path = "routing_contacts.rs"]
mod nearby;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Contacts {
    pub(super) intersections: usize,
    pub(super) overlap: f32,
}

impl Contacts {
    pub(super) fn add(&mut self, other: Self) {
        self.intersections += other.intersections;
        self.overlap += other.overlap;
    }

    pub(super) fn compare(self, other: Self) -> Ordering {
        self.intersections
            .cmp(&other.intersections)
            .then_with(|| self.overlap.total_cmp(&other.overlap))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::projection::boundary_overview) struct Score {
    contacts: Contacts,
    length: f32,
}

impl Score {
    pub(in crate::projection::boundary_overview) fn compare(self, other: Self) -> Ordering {
        self.contacts
            .compare(other.contacts)
            .then_with(|| self.length.total_cmp(&other.length))
    }

    #[cfg(test)]
    pub(in crate::projection::boundary_overview) fn intersections(self) -> usize {
        self.contacts.intersections
    }

    #[cfg(test)]
    pub(in crate::projection::boundary_overview) fn has_contacts(self) -> bool {
        self.contacts.intersections > 0 || self.contacts.overlap > 0.0
    }
}

pub(super) fn routes(trunks: &[Trunk], crossings: &[Crossing]) -> Option<Score> {
    Some(Score {
        contacts: nearby::measure(trunks, crossings)?,
        length: trunks.iter().map(|trunk| length(&trunk.vertices)).sum(),
    })
}

pub(super) fn unrelated(first: &Crossing, second: &Crossing) -> bool {
    [first.from, first.to]
        .iter()
        .all(|area| *area != second.from && *area != second.to)
}

pub(super) fn length(points: &[Point]) -> f32 {
    points
        .windows(2)
        .map(|segment| distance(segment[0], segment[1]))
        .sum()
}

pub(super) fn distance(first: Point, second: Point) -> f32 {
    (first[0] - second[0]).abs() + (first[1] - second[1]).abs()
}

pub(super) fn contacts(first: &[Point], second: &[Point], unrelated: bool) -> Contacts {
    let mut paths = PairContacts {
        first,
        second,
        unrelated,
        points: BTreeSet::new(),
        overlap: 0.0,
    };
    for (first, second) in segments(first).flat_map(|a| segments(second).map(move |b| (a, b))) {
        paths.include(first, second);
    }
    Contacts {
        intersections: paths.points.len(),
        overlap: paths.overlap,
    }
}

struct PairContacts<'a> {
    first: &'a [Point],
    second: &'a [Point],
    unrelated: bool,
    points: BTreeSet<[u32; 2]>,
    overlap: f32,
}

impl PairContacts<'_> {
    fn include(&mut self, first: Segment, second: Segment) {
        if first.axis == second.axis {
            self.overlap += first.overlap(second);
        } else if first.contains(second.fixed) && second.contains(first.fixed) {
            let horizontal_vertical = if first.axis == 0 {
                [first, second]
            } else {
                [second, first]
            };
            self.record([horizontal_vertical[1].fixed, horizontal_vertical[0].fixed]);
        }
    }

    fn record(&mut self, point: Point) {
        if self.unrelated || !shared_endpoint(point, self.first, self.second) {
            self.points.insert(point.map(f32::to_bits));
        }
    }
}

fn shared_endpoint(point: Point, first: &[Point], second: &[Point]) -> bool {
    let endpoint = |path: &[Point]| path.first() == Some(&point) || path.last() == Some(&point);
    endpoint(first) && endpoint(second)
}

fn segments(points: &[Point]) -> impl Iterator<Item = Segment> {
    points
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .map(Segment::new)
}

#[derive(Clone, Copy)]
struct Segment {
    axis: usize,
    fixed: f32,
    low: f32,
    high: f32,
}

impl Segment {
    fn new(points: &[Point]) -> Self {
        let axis = usize::from(points[0][0] == points[1][0]);
        Self {
            axis,
            fixed: points[0][1 - axis],
            low: points[0][axis].min(points[1][axis]),
            high: points[0][axis].max(points[1][axis]),
        }
    }

    fn contains(self, value: f32) -> bool {
        self.low <= value && value <= self.high
    }

    fn overlap(self, other: Self) -> f32 {
        if self.fixed != other.fixed {
            return 0.0;
        }
        (self.high.min(other.high) - self.low.max(other.low)).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_actual_crossings_and_preserves_shared_overlap() {
        let left = [[0.0, 2.0], [4.0, 2.0], [4.0, 5.0]];
        let across_bend = [[4.0, 0.0], [4.0, 3.0], [6.0, 3.0]];
        let contact = contacts(&left, &across_bend, true);
        assert_eq!(contact.intersections, 2);
        assert_eq!(contact.overlap, 1.0);
        let shared = contacts(&left, &across_bend, false);
        assert_eq!(shared.intersections, 2);
        assert_eq!(shared.overlap, 1.0);
        let outgoing = [[0.0, 0.0], [0.0, 2.0]];
        let shared_port = [[0.0, 0.0], [2.0, 0.0]];
        assert_eq!(contacts(&outgoing, &shared_port, false).intersections, 0);
        assert_eq!(contacts(&outgoing, &shared_port, true).intersections, 1);
        let disjoint = [[1.0, 0.0], [1.0, 1.0], [5.0, 1.0]];
        assert_eq!(contacts(&left, &disjoint, true).intersections, 0);

        let trunks = [left, across_bend].map(|vertices| Trunk {
            vertices: vertices.into(),
            sides: [super::super::Side::Left, super::super::Side::Right],
        });
        let crossings = [(0, 1), (2, 3)].map(|(from, to)| Crossing {
            from,
            to,
            edges: vec![],
            direct: true,
        });
        let measured = nearby::measure(&trunks, &crossings).unwrap();
        assert_eq!(measured.intersections, contact.intersections);
        assert_eq!(measured.overlap, contact.overlap);
    }
}
