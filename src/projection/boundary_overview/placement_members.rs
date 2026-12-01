//! Compact, connection-guided placement for cards within a boundary.
use super::{Rect, check_cancel, placement::GUTTER};
use anyhow::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};

// Reserve room for the screen-sized heading when a large view is fitted.
pub(super) const HEADER: f32 = 240.0;
const CLEARED_NEIGHBORS: usize = 4;

pub(super) fn pack(
    cards: &mut [Rect],
    members: &[usize],
    edges: &[(usize, usize)],
    cancel: &AtomicBool,
) -> Result<[f32; 2]> {
    let links = earlier_links(members, edges, cancel)?;
    let width = preferred_width(cards, members, !edges.is_empty());
    let mut space = FreeSpace::new(HEADER);
    let mut extent = [GUTTER, HEADER];
    for (index, &member) in members.iter().enumerate() {
        check_cancel(cancel)?;
        let card = cards[member];
        let limit = GUTTER + width - card.size[0];
        let desired = desired_origin(cards, &links[index], card, index)
            .unwrap_or([scattered_x(index, limit), HEADER]);
        let placed = space.place(
            Rect {
                origin: desired,
                ..card
            },
            [GUTTER, limit],
        );
        for (axis, end) in extent.iter_mut().enumerate() {
            *end = end.max(placed.end(axis));
        }
        cards[member] = placed;
    }
    Ok(extent.map(|end| end + GUTTER))
}

fn preferred_width(cards: &[Rect], members: &[usize], linked: bool) -> f32 {
    let mut widest = 0.0_f32;
    let mut area = 0.0;
    for &member in members {
        let [width, height] = cards[member].size;
        widest = widest.max(width);
        area += (width + GUTTER) * (height + GUTTER);
    }
    let minimum = if linked {
        widest * 2.0 + GUTTER
    } else {
        widest
    };
    (area * 1.55).sqrt().max(minimum)
}

#[derive(Clone, Copy)]
struct Neighbor {
    card: usize,
    caller: bool,
    fan_position: Option<f32>,
}

fn earlier_links(
    members: &[usize],
    edges: &[(usize, usize)],
    cancel: &AtomicBool,
) -> Result<Vec<Vec<Neighbor>>> {
    let indices: BTreeMap<_, _> = members
        .iter()
        .enumerate()
        .map(|(index, &key)| (key, index))
        .collect();
    let mut links: Vec<Vec<Neighbor>> = (0..members.len()).map(|_| Vec::new()).collect();
    let mut fan_sizes = vec![[0usize; 2]; members.len()];
    let mut seen = BTreeSet::new();
    for &(source, target) in edges {
        check_cancel(cancel)?;
        let [source, target] = [indices[&source], indices[&target]];
        if source == target || !seen.insert((source, target)) {
            continue;
        }
        let earlier = source.min(target);
        let later = source.max(target);
        let caller = source < target;
        fan_sizes[earlier][usize::from(caller)] += 1;
        links[later].push(Neighbor {
            card: members[earlier],
            caller,
            fan_position: None,
        });
    }
    assign_fan_positions(&mut links, &indices, &fan_sizes);
    Ok(links)
}

fn assign_fan_positions(
    links: &mut [Vec<Neighbor>],
    indices: &BTreeMap<usize, usize>,
    fan_sizes: &[[usize; 2]],
) {
    let mut seen = vec![[0usize; 2]; fan_sizes.len()];
    for neighbors in links {
        neighbors.sort_unstable_by_key(|neighbor| (indices[&neighbor.card], neighbor.caller));
        for neighbor in neighbors {
            let card = indices[&neighbor.card];
            let side = usize::from(neighbor.caller);
            let size = fan_sizes[card][side];
            let ordinal = &mut seen[card][side];
            if size > 1 {
                neighbor.fan_position = Some(*ordinal as f32 / (size - 1) as f32);
            }
            *ordinal += 1;
        }
    }
}

fn desired_origin(
    cards: &[Rect],
    neighbors: &[Neighbor],
    card: Rect,
    index: usize,
) -> Option<[f32; 2]> {
    if neighbors.is_empty() {
        return None;
    }
    let mut sum = [0.0_f32; 2];
    let mut direction = 0.0;
    for neighbor in neighbors {
        let rect = cards[neighbor.card];
        sum[0] += if neighbor.caller {
            direction += 1.0;
            rect.end(0) + GUTTER
        } else {
            direction -= 1.0;
            rect.origin[0] - GUTTER - card.size[0]
        };
        sum[1] += fan_y(rect, card.size[1], neighbor.fan_position);
    }
    // Give similarly connected successors room to fan instead of assigning
    // every card with the same caller the same horizontal coordinate.
    sum[0] += direction * spread(index) * card.size[0] * 0.35;
    Some(sum.map(|value| value / neighbors.len() as f32))
}

fn fan_y(neighbor: Rect, height: f32, position: Option<f32>) -> f32 {
    let center = (neighbor.middle(1) - height / 2.0).max(HEADER);
    let Some(position) = position else {
        return center;
    };
    let below = (height * 0.4).clamp(20.0, 42.0);
    let above = (center - HEADER).min(below);
    center - above + position * (above + below)
}

fn scattered_x(index: usize, limit: f32) -> f32 {
    GUTTER + spread(index) * (limit - GUTTER)
}

fn spread(index: usize) -> f32 {
    // Successive positions differ by the inverse golden ratio modulo one.
    (index as f32 * 0.618_034).fract()
}

pub(super) struct FreeSpace {
    occupied: Vec<Rect>,
    floor: f32,
    bottom: f32,
}

impl FreeSpace {
    pub(super) fn new(floor: f32) -> Self {
        Self {
            occupied: Vec::new(),
            floor,
            bottom: floor,
        }
    }

    pub(super) fn insert(&mut self, rect: Rect) {
        self.bottom = self.bottom.max(rect.end(1));
        self.occupied.push(rect);
    }

    pub(super) fn preserve(&mut self, rect: Rect) -> bool {
        // World/local conversion may round a clearance-sized gap slightly.
        let gap = GUTTER - 0.01;
        let blocked = self
            .occupied
            .iter()
            .any(|&item| overlaps(rect, item, 0, gap) && overlaps(rect, item, 1, gap));
        if blocked {
            return false;
        }
        self.insert(rect);
        true
    }

    pub(super) fn place(&mut self, desired: Rect, [left, right]: [f32; 2]) -> Rect {
        let limits = [left, right.max(left)];
        let mut candidates = vec![desired.origin[0], limits[0], limits[1]];
        for item in self.occupied.iter().rev().take(CLEARED_NEIGHBORS) {
            candidates.push(item.end(0) + GUTTER);
            candidates.push(item.origin[0] - GUTTER - desired.size[0]);
        }
        for x in &mut candidates {
            *x = x.clamp(limits[0], limits[1]);
        }
        candidates.sort_unstable_by(f32::total_cmp);
        candidates.dedup();
        let mut forbidden = Vec::new();
        let origin = candidates
            .into_iter()
            .map(|x| {
                let mut candidate = desired;
                candidate.origin[0] = x;
                forbidden.clear();
                forbidden.extend(
                    self.occupied
                        .iter()
                        .filter(|&&item| overlaps(candidate, item, 0, GUTTER))
                        .map(|item| {
                            [
                                item.origin[1] - GUTTER - candidate.size[1],
                                item.end(1) + GUTTER,
                            ]
                        }),
                );
                [
                    x,
                    closest_y(desired.origin[1], &mut forbidden, Some(self.floor)),
                ]
            })
            .min_by(|&a, &b| self.cost(desired, a).total_cmp(&self.cost(desired, b)))
            .expect("the preferred and outer positions always provide candidates");
        let placed = Rect { origin, ..desired };
        self.insert(placed);
        placed
    }

    fn cost(&self, desired: Rect, [x, y]: [f32; 2]) -> f32 {
        let horizontal = (x - desired.origin[0]).abs();
        let vertical = (y - desired.origin[1]).abs();
        let added_height = (y + desired.size[1] - self.bottom).max(0.0);
        horizontal + vertical * 0.7 + added_height * 0.4
    }
}

fn overlaps(first: Rect, second: Rect, axis: usize, gap: f32) -> bool {
    first.origin[axis] < second.end(axis) + gap && second.origin[axis] < first.end(axis) + gap
}

/// Find the closest position outside open intervals. Interval endpoints leave
/// exactly the requested clearance and are valid even when intervals touch.
pub(super) fn closest_y(desired: f32, forbidden: &mut [[f32; 2]], floor: Option<f32>) -> f32 {
    let floor = floor.unwrap_or(f32::NEG_INFINITY);
    let desired = desired.max(floor);
    forbidden.sort_unstable_by(|first, second| first[0].total_cmp(&second[0]));
    let below = forbidden.iter().fold(
        desired,
        |y, &[top, bottom]| {
            if top < y && y < bottom { bottom } else { y }
        },
    );
    let above = forbidden.iter().rev().fold(
        desired,
        |y, &[top, bottom]| {
            if top < y && y < bottom { top } else { y }
        },
    );
    if above >= floor && desired - above < below - desired {
        above
    } else {
        below
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_mixed_cards_toward_their_callers_without_equal_slots() {
        let cards = [
            [220.0, 92.0],
            [250.0, 110.0],
            [242.0, 150.0],
            [300.0, 98.0],
            [255.0, 86.0],
        ]
        .map(|size| Rect {
            origin: [0.0; 2],
            size,
        });
        let mut arranged = cards;
        let mut reordered = cards;
        let members = [0, 1, 2, 3, 4];
        let mut edges = [(0, 1), (0, 2), (3, 1), (1, 3)];
        let cancel = AtomicBool::new(false);
        let bounds = pack(&mut arranged, &members, &edges, &cancel).unwrap();
        edges.reverse();
        assert_eq!(
            bounds,
            pack(&mut reordered, &members, &edges, &cancel).unwrap()
        );
        assert_eq!(
            arranged.map(|card| card.origin),
            reordered.map(|card| card.origin)
        );
        assert!(arranged[0].end(0) < arranged[1].origin[0]);
        assert!(arranged[0].end(0) < arranged[2].origin[0]);
        assert!(arranged[1].origin[1] != arranged[2].origin[1]);
        let siblings = earlier_links(&members, &edges, &cancel).unwrap();
        let sibling_goals = [1, 2].map(|index| {
            desired_origin(&arranged, &siblings[index], arranged[index], index).unwrap()[1]
        });
        assert!(sibling_goals[1] - sibling_goals[0] >= 20.0);
        assert!(arranged.iter().any(|card| card.origin[0] % GUTTER != 0.0));
        for (index, card) in arranged.iter().enumerate() {
            assert!((0..2).all(|axis| card.end(axis) < bounds[axis]));
            assert!(card.origin[1] >= HEADER);
            for &other in &arranged[index + 1..] {
                assert!((0..2).any(|axis| !overlaps(*card, other, axis, 0.0)));
            }
        }
    }

    #[test]
    fn nearest_gap_respects_floor_and_open_interval_endpoints() {
        assert_eq!(closest_y(4.0, &mut [[0.0, 4.0], [4.0, 8.0]], None), 4.0);
        assert_eq!(closest_y(3.0, &mut [[3.0, 6.0], [1.0, 5.0]], None), 1.0);
        assert_eq!(
            closest_y(3.0, &mut [[1.0, 5.0], [3.0, 6.0]], Some(2.0)),
            6.0
        );
    }
}
