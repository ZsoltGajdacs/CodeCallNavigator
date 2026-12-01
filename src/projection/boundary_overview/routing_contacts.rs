//! Measure contacts only where orthogonal route segments meet.
use super::{Contacts, Crossing, Point, Segment, Trunk, segments, shared_endpoint, unrelated};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

const CONTACT_LIMIT: usize = 300_000;

pub(super) fn measure(trunks: &[Trunk], crossings: &[Crossing]) -> Option<Contacts> {
    let runs: Vec<_> = trunks
        .iter()
        .enumerate()
        .flat_map(|(route, trunk)| {
            segments(&trunk.vertices).map(move |segment| Run { route, segment })
        })
        .collect();
    let mut measurement = Measurement {
        trunks,
        crossings,
        points: BTreeSet::new(),
        overlap: 0.0,
        remaining: CONTACT_LIMIT,
    };
    perpendicular(&runs, &mut measurement)?;
    collinear(&runs, &mut measurement)?;
    Some(Contacts {
        intersections: measurement.points.len(),
        overlap: measurement.overlap,
    })
}

#[derive(Clone, Copy)]
struct Run {
    route: usize,
    segment: Segment,
}

struct Measurement<'a> {
    trunks: &'a [Trunk],
    crossings: &'a [Crossing],
    points: BTreeSet<([usize; 2], [Coordinate; 2])>,
    overlap: f32,
    remaining: usize,
}

impl Measurement<'_> {
    fn charge(&mut self) -> Option<()> {
        self.remaining = self.remaining.checked_sub(1)?;
        Some(())
    }

    fn intersect(&mut self, horizontal: Run, vertical: Run) -> Option<()> {
        self.charge()?;
        let [first, second] = [horizontal.route, vertical.route];
        if first == second {
            return Some(());
        }
        let point: Point = [vertical.segment.fixed, horizontal.segment.fixed];
        let same_endpoint = shared_endpoint(
            point,
            &self.trunks[first].vertices,
            &self.trunks[second].vertices,
        );
        if !same_endpoint || unrelated(&self.crossings[first], &self.crossings[second]) {
            self.points.insert((
                [first.min(second), first.max(second)],
                point.map(Coordinate),
            ));
        }
        Some(())
    }

    fn share(&mut self, first: Run, second: Run) -> Option<()> {
        self.charge()?;
        if first.route != second.route
            && unrelated(&self.crossings[first.route], &self.crossings[second.route])
        {
            self.overlap += first.segment.overlap(second.segment);
        }
        Some(())
    }
}

#[derive(Clone, Copy)]
struct Coordinate(f32);

impl PartialEq for Coordinate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Coordinate {}

impl Ord for Coordinate {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.0 == other.0 {
            Ordering::Equal
        } else {
            self.0.total_cmp(&other.0)
        }
    }
}

impl PartialOrd for Coordinate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Start,
    Query,
    End,
}

fn perpendicular(runs: &[Run], measurement: &mut Measurement<'_>) -> Option<()> {
    let mut events = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let Segment {
            axis,
            fixed,
            low,
            high,
        } = run.segment;
        if axis == 0 {
            events.push((Coordinate(low), Event::Start, index));
            events.push((Coordinate(high), Event::End, index));
        } else {
            events.push((Coordinate(fixed), Event::Query, index));
        }
    }
    events.sort_unstable();
    let mut active = BTreeSet::new();
    for (_, event, index) in events {
        let run = runs[index];
        let key = (Coordinate(run.segment.fixed), index);
        match event {
            Event::Start => {
                active.insert(key);
            }
            Event::End => {
                active.remove(&key);
            }
            Event::Query => {
                let low = (Coordinate(run.segment.low), 0);
                let high = (Coordinate(run.segment.high), usize::MAX);
                for &(_, other) in active.range(low..=high) {
                    measurement.intersect(runs[other], run)?;
                }
            }
        }
    }
    Some(())
}

fn collinear(runs: &[Run], measurement: &mut Measurement<'_>) -> Option<()> {
    let mut lines = BTreeMap::<_, Vec<_>>::new();
    for &run in runs {
        lines
            .entry((run.segment.axis, Coordinate(run.segment.fixed)))
            .or_default()
            .push(run);
    }
    for line in lines.values_mut() {
        line.sort_by(|first, second| first.segment.low.total_cmp(&second.segment.low));
        for (index, &first) in line.iter().enumerate() {
            for &second in line[index + 1..]
                .iter()
                .take_while(|run| run.segment.low < first.segment.high)
            {
                measurement.share(first, second)?;
            }
        }
    }
    Some(())
}
