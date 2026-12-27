//! Connection-driven placement for the Call map experiment.
use super::{
    Rect, check_cancel,
    map_geometry::{parallel_overlap, proper_crossing, segment_hits_rect},
    placement::MARGIN,
    topology::{Area, Topology},
};
use anyhow::Result;
use std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, VecDeque},
    sync::atomic::AtomicBool,
};

type Point = [f32; 2];

const GAP: f32 = 26.0;
const SEED_PASSES: usize = 670;
const SEARCH_STEPS: [f32; 6] = [240.0, 180.0, 130.0, 88.0, 55.0, 30.0];
const SEARCH_NODES_PER_PASS: usize = 320;
const GOLDEN_ANGLE: f32 = 2.399_963_1;
// Spreading existing centers creates space for near-horizontal routes without
// assigning any endpoint to a fixed rank or introducing smaller cards.
const LANDSCAPE_SPREAD: f32 = 1.25;

pub(super) fn arrange(
    rects: &[Rect],
    topology: &Topology,
    cancel: &AtomicBool,
) -> Result<Vec<Rect>> {
    let graph = Neighborhood::new(rects.len(), topology, cancel)?;
    let mut placed = rects.to_vec();
    let mut limits = rects.to_vec();
    let mut top = MARGIN;
    for group in graph.groups(topology) {
        check_cancel(cancel)?;
        let mut local = Seed::new(&graph, &group, rects);
        local.relax(cancel)?;
        let mut points = untangle(&local, cancel)?;
        for point in &mut points {
            point[0] *= LANDSCAPE_SPREAD;
        }
        let [(left, right), (low, high)] =
            std::array::from_fn(|axis| extent(&points, &local.boxes, axis));
        let offset = [MARGIN - left, top - low];
        let bounds = Rect {
            origin: [MARGIN, top],
            size: [right - left, high - low],
        };
        for (&area, &point) in group.iter().zip(&points) {
            placed[area] = at(rects[area], plus(point, offset));
            limits[area] = bounds;
        }
        top = bounds.end(1) + GAP * 2.0;
    }
    refine(&mut placed, &limits, &graph, cancel)?;
    Ok(placed)
}

struct Link {
    from: usize,
    to: usize,
    weight: f32,
    bias: f32,
}

struct Neighborhood {
    links: Vec<Link>,
    incident: Vec<Vec<usize>>,
    affinities: Vec<Link>,
}

impl Neighborhood {
    fn new(count: usize, topology: &Topology, cancel: &AtomicBool) -> Result<Self> {
        let mut links = Vec::new();
        let mut incident = vec![Vec::new(); count];
        for crossing in &topology.crossings {
            check_cancel(cancel)?;
            incident[crossing.from].push(links.len());
            incident[crossing.to].push(links.len());
            let weight = 1.0 + (crossing.edges.len() as f32).sqrt().min(3.0) * 0.4;
            links.push(Link {
                from: crossing.from,
                to: crossing.to,
                weight: if crossing.direct {
                    weight
                } else {
                    weight * 0.65
                },
                bias: if crossing.direct { 1.0 } else { 0.0 },
            });
        }
        let affinities = boundary_affinities(&links, &incident, topology, cancel)?;
        Ok(Self {
            links,
            incident,
            affinities,
        })
    }

    fn groups(&self, topology: &Topology) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.incident.len()];
        let mut groups = Vec::new();
        let mut isolated = Vec::new();
        for (root, edges) in self.incident.iter().enumerate() {
            if edges.is_empty() {
                isolated.push(root);
            } else if !std::mem::replace(&mut seen[root], true) {
                groups.push(self.reached(root, &mut seen));
            }
        }
        groups.sort_by_key(|group| {
            let has_boundary = group
                .iter()
                .any(|&area| matches!(topology.areas[area], Area::Boundary(_)));
            (!has_boundary, Reverse(group.len()), group[0])
        });
        if !isolated.is_empty() {
            groups.push(isolated);
        }
        groups
    }

    fn reached(&self, root: usize, seen: &mut [bool]) -> Vec<usize> {
        let mut group = vec![];
        let mut pending = VecDeque::from([root]);
        while let Some(area) = pending.pop_front() {
            group.push(area);
            for &index in &self.incident[area] {
                let next = other_end(&self.links[index], area);
                if !std::mem::replace(&mut seen[next], true) {
                    pending.push_back(next);
                }
            }
        }
        group.sort_unstable();
        group
    }
}

fn boundary_affinities(
    links: &[Link],
    incident: &[Vec<usize>],
    topology: &Topology,
    cancel: &AtomicBool,
) -> Result<Vec<Link>> {
    let mut weights = BTreeMap::<[usize; 2], f32>::new();
    for (area, edges) in incident.iter().enumerate() {
        check_cancel(cancel)?;
        if matches!(topology.areas[area], Area::Boundary(_)) {
            continue;
        }
        let boundaries = boundary_neighbors(area, edges, links, topology);
        add_boundary_pairs(&mut weights, &boundaries);
    }
    Ok(weights
        .into_iter()
        .map(|([from, to], weight)| Link {
            from,
            to,
            weight: weight.min(1.7),
            bias: 0.0,
        })
        .collect())
}

fn boundary_neighbors(
    area: usize,
    edges: &[usize],
    links: &[Link],
    topology: &Topology,
) -> Vec<usize> {
    let mut boundaries: Vec<_> = edges
        .iter()
        .map(|&index| other_end(&links[index], area))
        .filter(|&neighbor| matches!(topology.areas[neighbor], Area::Boundary(_)))
        .collect();
    boundaries.sort_unstable();
    boundaries.dedup();
    boundaries
}

fn add_boundary_pairs(weights: &mut BTreeMap<[usize; 2], f32>, boundaries: &[usize]) {
    // A class shared broadly carries less information about any one pair.
    let affinity = 0.9 / boundaries.len().max(1) as f32;
    for (index, &from) in boundaries.iter().enumerate() {
        for &to in &boundaries[index + 1..] {
            *weights.entry([from, to]).or_default() += affinity;
        }
    }
}

fn other_end(link: &Link, area: usize) -> usize {
    if link.from == area {
        link.to
    } else {
        link.from
    }
}

struct Seed {
    boxes: Vec<Rect>,
    points: Vec<Point>,
    links: Vec<Link>,
    priority: Vec<usize>,
    spacing: f32,
}

impl Seed {
    fn new(graph: &Neighborhood, group: &[usize], rects: &[Rect]) -> Self {
        let boxes: Vec<_> = group.iter().map(|&area| rects[area]).collect();
        let spacing = (boxes
            .iter()
            .map(|rect| rect.size[0] * rect.size[1])
            .sum::<f32>()
            / boxes.len() as f32)
            .sqrt()
            + GAP;
        let mut priority: Vec<_> = (0..group.len()).collect();
        priority.sort_by_key(|&index| (Reverse(graph.incident[group[index]].len()), index));
        let mut points = vec![[0.0; 2]; boxes.len()];
        for (rank, &index) in priority.iter().enumerate() {
            let angle = rank as f32 * GOLDEN_ANGLE;
            let radius = (rank as f32).sqrt() * spacing * 0.72;
            points[index] = [radius * angle.cos() * 1.25, radius * angle.sin() * 0.8];
        }
        let links = graph
            .links
            .iter()
            .chain(&graph.affinities)
            .filter_map(|edge| {
                Some(Link {
                    from: group.binary_search(&edge.from).ok()?,
                    to: group.binary_search(&edge.to).ok()?,
                    weight: edge.weight,
                    bias: edge.bias,
                })
            })
            .collect();
        Self {
            boxes,
            points,
            links,
            priority,
            spacing,
        }
    }

    fn relax(&mut self, cancel: &AtomicBool) -> Result<()> {
        if self.links.is_empty() {
            return Ok(());
        }
        let mut forces = vec![[0.0; 2]; self.points.len()];
        for pass in 0..SEED_PASSES {
            check_cancel(cancel)?;
            forces.fill([0.0; 2]);
            self.repel(&mut forces);
            self.attract(&mut forces);
            let step = self.spacing * (0.32 - 0.28 * pass as f32 / SEED_PASSES as f32);
            for (point, force) in self.points.iter_mut().zip(&forces) {
                let movement = scale(*force, (step / length(*force).max(step)).min(1.0));
                *point = plus(scale(*point, 0.998), movement);
            }
        }
        Ok(())
    }

    fn repel(&self, forces: &mut [Point]) {
        let range = self.spacing * 3.8;
        for (i, &from) in self.points.iter().enumerate() {
            for (j, &to) in self.points.iter().enumerate().skip(i + 1) {
                let delta = minus(to, from);
                let square = delta[0] * delta[0] + delta[1] * delta[1];
                if square >= range * range {
                    continue;
                }
                let distance = square.sqrt().max(1.0);
                let strength = self.spacing * self.spacing / distance * (1.0 - distance / range);
                apply_pair(forces, i, j, scale(delta, -strength / distance));
            }
        }
    }

    fn attract(&self, forces: &mut [Point]) {
        for edge in &self.links {
            let delta = minus(self.points[edge.to], self.points[edge.from]);
            let distance = length(delta).max(1.0);
            let ideal = self.spacing * 1.22;
            let tension = (distance - ideal).max(0.0) * edge.weight * 0.24;
            let flow = edge.bias * self.spacing * 0.025;
            let force = minus(scale(delta, tension / distance), [flow, 0.0]);
            apply_pair(forces, edge.from, edge.to, force);
        }
    }
}

fn apply_pair(forces: &mut [Point], from: usize, to: usize, force: Point) {
    forces[from] = plus(forces[from], force);
    forces[to] = minus(forces[to], force);
}

fn untangle(seed: &Seed, cancel: &AtomicBool) -> Result<Vec<Point>> {
    let mut points = seed.points.clone();
    let mut placed = Vec::new();
    for &index in &seed.priority {
        check_cancel(cancel)?;
        let desired = points[index];
        let card = at(seed.boxes[index], desired);
        if placed.iter().any(|&other| overlaps(card, other)) {
            points[index] = nearest_free_center(card, &placed);
        }
        placed.push(at(card, points[index]));
    }
    Ok(points)
}

fn nearest_free_center(card: Rect, placed: &[Rect]) -> Point {
    let start = center(card);
    let half = card.size.map(|size| size * 0.5 + GAP + 0.25);
    (0..12)
        .map(|step| {
            let angle = std::f32::consts::TAU * step as f32 / 12.0;
            let direction = [angle.cos(), angle.sin()];
            let mut intervals: Vec<_> = placed
                .iter()
                .filter_map(|&other| ray_interval(start, direction, half, other))
                .collect();
            intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut distance = 0.0_f32;
            for (enter, exit) in intervals {
                if enter > distance {
                    break;
                }
                distance = distance.max(exit);
            }
            (distance, plus(start, scale(direction, distance)))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("there are twelve search directions")
        .1
}

fn ray_interval(start: Point, direction: Point, half: Point, rect: Rect) -> Option<(f32, f32)> {
    let mut enter = 0.0_f32;
    let mut exit = f32::INFINITY;
    for axis in 0..2 {
        let low = rect.origin[axis] - half[axis] - start[axis];
        let high = rect.end(axis) + half[axis] - start[axis];
        let velocity = direction[axis];
        if velocity.abs() < 0.0001 {
            if low > 0.0 || high < 0.0 {
                return None;
            }
        } else {
            let a = low / velocity;
            let b = high / velocity;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
        }
    }
    (enter < exit).then_some((enter, exit))
}

fn refine(
    rects: &mut [Rect],
    limits: &[Rect],
    graph: &Neighborhood,
    cancel: &AtomicBool,
) -> Result<()> {
    if graph.links.len() < 2 {
        return Ok(());
    }
    let mut search = Search::new(rects, limits, graph);
    for step in SEARCH_STEPS {
        check_cancel(cancel)?;
        if !search.sweep(step, cancel)? {
            break;
        }
    }
    Ok(())
}

struct Search<'a> {
    rects: &'a mut [Rect],
    graph: &'a Neighborhood,
    segments: Vec<Segment>,
    connected: Vec<usize>,
    limits: &'a [Rect],
    blockers: Vec<usize>,
}

impl<'a> Search<'a> {
    fn new(rects: &'a mut [Rect], limits: &'a [Rect], graph: &'a Neighborhood) -> Self {
        let segments: Vec<_> = graph
            .links
            .iter()
            .map(|link| Segment::new(link, rects))
            .collect();
        let connected = (0..rects.len())
            .filter(|&index| !graph.incident[index].is_empty())
            .collect();
        let blockers = segments
            .iter()
            .map(|segment| Self::count_blockers(*segment, rects))
            .collect();
        Self {
            rects,
            graph,
            segments,
            blockers,
            connected,
            limits,
        }
    }

    fn search_order(&self) -> Vec<usize> {
        let mut critical = vec![0; self.rects.len()];
        for (index, &segment) in self.segments.iter().enumerate() {
            if self.blockers[index] == 1
                && let Some((area, _)) = self
                    .rects
                    .iter()
                    .enumerate()
                    .find(|&(area, &rect)| segment.hits(area, rect))
            {
                critical[area] += 1;
            }
        }
        let mut priority = self.connected.clone();
        priority.sort_by_key(|&area| {
            (
                Reverse(critical[area] * 4 + self.graph.incident[area].len()),
                area,
            )
        });
        priority
    }

    fn sweep(&mut self, step: f32, cancel: &AtomicBool) -> Result<bool> {
        let mut improved = false;
        for area in self.search_order().into_iter().take(SEARCH_NODES_PER_PASS) {
            check_cancel(cancel)?;
            improved |= self.adjust(area, step);
        }
        Ok(improved)
    }

    fn adjust(&mut self, area: usize, step: f32) -> bool {
        let card = self.rects[area];
        let here = center(card);
        let attracted = self.centroid(area);
        let delta = minus(attracted, here);
        let towards = scale(delta, (step / length(delta).max(step)).min(1.0));
        let options = [
            towards,
            [step, 0.0],
            [-step, 0.0],
            [0.0, step],
            [0.0, -step],
            [step * 0.68, step * 0.68],
            [-step * 0.68, step * 0.68],
            [step * 0.68, -step * 0.68],
            [-step * 0.68, -step * 0.68],
        ];
        let mut improved = false;
        for offset in options {
            improved |= self.propose(&[(area, at(card, plus(here, offset)))]);
        }
        if let Some(other) = self.nearest(area, step * 4.0) {
            let other_card = self.rects[other];
            improved |= self.propose(&[
                (area, at(self.rects[area], center(other_card))),
                (other, at(other_card, center(self.rects[area]))),
            ]);
        }
        improved
    }

    fn centroid(&self, area: usize) -> Point {
        let mut sum = [0.0; 2];
        let mut total = 0.0;
        for &index in &self.graph.incident[area] {
            let link = &self.graph.links[index];
            let mut target = center(self.rects[other_end(link, area)]);
            target[0] += if link.from == area { -30.0 } else { 30.0 } * link.bias;
            sum = plus(sum, scale(target, link.weight));
            total += link.weight;
        }
        scale(sum, total.recip())
    }

    fn nearest(&self, area: usize, maximum: f32) -> Option<usize> {
        let here = center(self.rects[area]);
        self.rects
            .iter()
            .enumerate()
            .filter(|&(other, _)| other != area && !self.graph.incident[other].is_empty())
            .map(|(other, &card)| (other, length(minus(center(card), here))))
            .filter(|&(_, distance)| distance < maximum)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(other, _)| other)
    }

    fn propose(&mut self, proposal: &[(usize, Rect)]) -> bool {
        if !self.valid(proposal) {
            return false;
        }
        let changed = Changed::new(proposal, self.graph);
        let before: Vec<_> = proposal
            .iter()
            .map(|&(area, _)| (area, self.rects[area]))
            .collect();
        self.apply(proposal, &changed);
        let blockers = self.changed_blockers(&before, proposal, &changed);
        let improves = match self.obstructed_route_delta(&blockers).cmp(&0) {
            Ordering::Less => true,
            Ordering::Greater => false,
            Ordering::Equal => {
                let mut candidate = self.score(&changed);
                candidate.hits = blockers.iter().map(|&(_, count)| count).sum();
                self.apply(&before, &changed);
                let mut previous = self.score(&changed);
                previous.hits = blockers
                    .iter()
                    .map(|&(index, _)| self.blockers[index])
                    .sum();
                self.apply(proposal, &changed);
                candidate.compare(previous).is_lt()
            }
        };
        if improves {
            for (index, count) in blockers {
                self.blockers[index] = count;
            }
            true
        } else {
            self.apply(&before, &changed);
            false
        }
    }

    fn obstructed_route_delta(&self, blockers: &[(usize, usize)]) -> isize {
        blockers
            .iter()
            .map(|&(index, count)| isize::from(count > 0) - isize::from(self.blockers[index] > 0))
            .sum()
    }

    fn count_blockers(segment: Segment, rects: &[Rect]) -> usize {
        rects
            .iter()
            .enumerate()
            .filter(|&(area, &rect)| segment.hits(area, rect))
            .count()
    }

    fn changed_blockers(
        &self,
        before: &[(usize, Rect)],
        after: &[(usize, Rect)],
        changed: &Changed,
    ) -> Vec<(usize, usize)> {
        let mut blockers = Vec::new();
        for (index, &segment) in self.segments.iter().enumerate() {
            let count = if changed.membership[index] {
                Self::count_blockers(segment, self.rects)
            } else {
                let old = before
                    .iter()
                    .filter(|&&(area, rect)| segment.hits(area, rect))
                    .count();
                let new = after
                    .iter()
                    .filter(|&&(area, rect)| segment.hits(area, rect))
                    .count();
                self.blockers[index] - old + new
            };
            if count != self.blockers[index] {
                blockers.push((index, count));
            }
        }
        blockers
    }

    fn valid(&self, proposal: &[(usize, Rect)]) -> bool {
        proposal.iter().all(|&(area, card)| {
            let extent = self.limits[area];
            (0..2).all(|axis| {
                card.origin[axis] >= extent.origin[axis] - 0.001
                    && card.end(axis) <= extent.end(axis) + 0.001
            }) && self.rects.iter().enumerate().all(|(other, &current)| {
                let current = proposal
                    .iter()
                    .find(|&&(id, _)| id == other)
                    .map_or(current, |&(_, new)| new);
                other == area || !overlaps(card, current)
            })
        })
    }

    fn apply(&mut self, proposal: &[(usize, Rect)], changed: &Changed) {
        for &(area, rect) in proposal {
            self.rects[area] = rect;
        }
        for &index in &changed.links {
            self.segments[index] = Segment::new(&self.graph.links[index], self.rects);
        }
    }

    fn score(&self, changed: &Changed) -> Score {
        let mut score = Score::default();
        for &index in &changed.links {
            let segment = self.segments[index];
            score.length += segment.cost(&self.graph.links[index]);
            self.score_route_contacts(index, changed, &mut score);
        }
        score
    }

    fn score_route_contacts(&self, index: usize, changed: &Changed, score: &mut Score) {
        let route = self.segments[index];
        for (other, &candidate) in self.segments.iter().enumerate() {
            if changed.membership[other] && other <= index {
                continue;
            }
            score.crossings += usize::from(route.crosses(candidate));
            let [first, second] = if index < other {
                [route, candidate]
            } else {
                [candidate, route]
            };
            score.nearby += usize::from(first.nearly_overlaps(second));
        }
    }
}

struct Changed {
    links: Vec<usize>,
    membership: Vec<bool>,
}

impl Changed {
    fn new(proposal: &[(usize, Rect)], graph: &Neighborhood) -> Self {
        let mut links: Vec<_> = proposal
            .iter()
            .flat_map(|&(area, _)| graph.incident[area].iter().copied())
            .collect();
        links.sort_unstable();
        links.dedup();
        let mut membership = vec![false; graph.links.len()];
        for &index in &links {
            membership[index] = true;
        }
        Self { links, membership }
    }
}

#[derive(Default)]
struct Score {
    hits: usize,
    crossings: usize,
    nearby: usize,
    length: f32,
}

impl Score {
    fn compare(self, other: Self) -> Ordering {
        (self.crossings, self.nearby, self.hits)
            .cmp(&(other.crossings, other.nearby, other.hits))
            .then_with(|| (self.length + 0.01).total_cmp(&other.length))
    }
}

#[derive(Clone, Copy)]
struct Segment {
    nodes: [usize; 2],
    points: [Point; 2],
    minimum: Point,
    maximum: Point,
    direction: Point,
    length: f32,
}

impl Segment {
    fn new(link: &Link, rects: &[Rect]) -> Self {
        let nodes = [link.from, link.to];
        let points = nodes.map(|node| center(rects[node]));
        let delta = minus(points[1], points[0]);
        let length = length(delta);
        Self {
            nodes,
            points,
            minimum: std::array::from_fn(|axis| points[0][axis].min(points[1][axis])),
            maximum: std::array::from_fn(|axis| points[0][axis].max(points[1][axis])),
            direction: scale(delta, length.max(1.0).recip()),
            length,
        }
    }

    fn hits(self, area: usize, card: Rect) -> bool {
        !self.nodes.contains(&area)
            && (0..2).all(|axis| {
                self.minimum[axis] < card.end(axis) && self.maximum[axis] > card.origin[axis]
            })
            && segment_hits_rect(self.points[0], self.points[1], card)
    }

    fn crosses(self, other: Self) -> bool {
        self.bounds_overlap(other, 0.0)
            && self.unrelated(other)
            && proper_crossing(
                self.points[0],
                self.points[1],
                other.points[0],
                other.points[1],
            )
    }

    fn nearly_overlaps(self, other: Self) -> bool {
        const CLEARANCE: f32 = 10.0;
        if !self.bounds_overlap(other, CLEARANCE) || !self.unrelated(other) {
            return false;
        }
        let dot = self.direction[0] * other.direction[0] + self.direction[1] * other.direction[1];
        if dot.abs() < 0.999 {
            return false;
        }
        parallel_overlap(self.points, other.points, CLEARANCE) > CLEARANCE
    }

    fn bounds_overlap(self, other: Self, clearance: f32) -> bool {
        (0..2).all(|axis| {
            self.minimum[axis] <= other.maximum[axis] + clearance
                && other.minimum[axis] <= self.maximum[axis] + clearance
        })
    }

    fn unrelated(self, other: Self) -> bool {
        self.nodes.iter().all(|node| !other.nodes.contains(node))
    }

    fn cost(self, link: &Link) -> f32 {
        let backward = (self.points[0][0] - self.points[1][0]).max(0.0);
        self.length + backward * link.bias * 0.12
    }
}

fn extent(points: &[Point], rects: &[Rect], axis: usize) -> (f32, f32) {
    points.iter().zip(rects).fold(
        (f32::INFINITY, f32::NEG_INFINITY),
        |(min, max), (&point, &rect)| {
            let card = at(rect, point);
            (min.min(card.origin[axis]), max.max(card.end(axis)))
        },
    )
}

fn at(card: Rect, point: Point) -> Rect {
    Rect {
        origin: minus(point, scale(card.size, 0.5)),
        size: card.size,
    }
}

fn center(card: Rect) -> Point {
    [card.middle(0), card.middle(1)]
}

fn overlaps(a: Rect, b: Rect) -> bool {
    (0..2).all(|axis| a.origin[axis] < b.end(axis) + GAP && b.origin[axis] < a.end(axis) + GAP)
}

fn plus(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale(point: Point, factor: f32) -> Point {
    [point[0] * factor, point[1] * factor]
}
fn length(point: Point) -> f32 {
    point[0].hypot(point[1])
}
