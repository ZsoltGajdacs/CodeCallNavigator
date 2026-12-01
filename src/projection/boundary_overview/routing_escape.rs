//! A complete exterior path for separated rectangles when a short path fails.
use super::{Obstacles, Point, Port, Trunk, trunk};
use crate::projection::boundary_overview::check_cancel;
use anyhow::Result;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

const TRACK_PITCH: f32 = 12.0;

#[derive(Default)]
pub(in crate::projection::boundary_overview::routing) struct ExteriorTracks {
    next: [usize; 2],
    contours: BTreeMap<(usize, usize), usize>,
}

impl ExteriorTracks {
    fn offset(&self, side: usize) -> f32 {
        self.next[side] as f32 * TRACK_PITCH
    }

    fn allocate(&mut self, side: usize) -> f32 {
        let offset = self.offset(side);
        self.next[side] += 1;
        offset
    }
}

pub(super) fn around(
    obstacles: &Obstacles,
    [from, to]: [Port; 2],
    tracks: &mut ExteriorTracks,
    cancel: &AtomicBool,
) -> Result<Trunk> {
    let [left, right] = walls(obstacles, from.exit, to.exit);
    let middle = (from.exit[0] + to.exit[0]) * 0.5;
    let left_room = left >= tracks.offset(0);
    let wall = if left_room && middle - left < right - middle {
        left - tracks.allocate(0)
    } else {
        right + tracks.allocate(1)
    };
    let mut path = ExteriorPath {
        obstacles,
        wall,
        tracks,
        cancel,
    };
    let start = path.walk(from.exit)?;
    let end = path.walk(to.exit)?;
    Ok(trunk(
        from,
        to,
        start.into_iter().chain(end.into_iter().rev()),
    ))
}

fn walls(obstacles: &Obstacles, from: Point, to: Point) -> [f32; 2] {
    let left = obstacles.guides[0].first().copied().unwrap_or(from[0]);
    let right = obstacles.guides[0].last().copied().unwrap_or(to[0]);
    [
        left.min(from[0]).min(to[0]) - 4.0,
        right.max(from[0]).max(to[0]) + 4.0,
    ]
}

struct ExteriorPath<'a> {
    obstacles: &'a Obstacles,
    wall: f32,
    tracks: &'a mut ExteriorTracks,
    cancel: &'a AtomicBool,
}

impl ExteriorPath<'_> {
    fn walk(&mut self, mut point: Point) -> Result<Vec<Point>> {
        let mut result = vec![point];
        while let Some(detour) = next_obstacle(self.obstacles, point, self.wall, self.tracks) {
            check_cancel(self.cancel)?;
            result.extend(detour);
            point = detour[2];
        }
        result.push([self.wall, point[1]]);
        Ok(result)
    }
}

fn next_obstacle(
    obstacles: &Obstacles,
    point: Point,
    wall: f32,
    tracks: &mut ExteriorTracks,
) -> Option<[Point; 3]> {
    let [x, y] = point;
    let rightward = wall > x;
    let [left, right] = [x.min(wall), x.max(wall)];
    let (index, blocker) = obstacles.by_axis[1]
        .at(y)
        .map(|index| (index, &obstacles.inflated[index]))
        .filter(|(_, area)| y > area.low[1] && y < area.high[1])
        .filter(|(_, area)| right > area.low[0] && left < area.high[0])
        .min_by(|(_, first), (_, second)| {
            if rightward {
                first.low[0].total_cmp(&second.low[0])
            } else {
                second.high[0].total_cmp(&first.high[0])
            }
        })?;
    let [near, far] = if rightward {
        [blocker.low[0], blocker.high[0]]
    } else {
        [blocker.high[0], blocker.low[0]]
    };
    // The inflated obstacles are disjoint. Their borders provide an open
    // detour and the far corner strictly advances toward the exterior wall.
    let contour = Contour {
        obstacle: index,
        horizontal: [near, far],
        vertical: [blocker.low[1], blocker.high[1]],
    };
    Some(contour.detour(y, obstacles, tracks))
}

struct Contour {
    obstacle: usize,
    horizontal: [f32; 2],
    vertical: [f32; 2],
}

impl Contour {
    fn detour(&self, y: f32, obstacles: &Obstacles, tracks: &mut ExteriorTracks) -> [Point; 3] {
        let [top, bottom] = self.vertical;
        let nearest = usize::from(y - top > bottom - y);
        for side in [nearest, 1 - nearest] {
            let used = tracks.contours.entry((self.obstacle, side)).or_default();
            let outward = if side == 0 { -1.0 } else { 1.0 };
            let height = self.vertical[side] + outward * (*used).min(8) as f32 * TRACK_PITCH;
            let path = self.path(y, height);
            let clear = path
                .windows(2)
                .all(|part| obstacles.clear(part[0], part[1]));
            if height >= 0.0 && clear {
                *used += 1;
                return path;
            }
        }
        self.path(y, self.vertical[nearest])
    }

    fn path(&self, start: f32, bypass: f32) -> [Point; 3] {
        let [near, far] = self.horizontal;
        [[near, start], [near, bypass], [far, bypass]]
    }
}
