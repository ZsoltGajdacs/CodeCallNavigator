//! Weak connectivity from visible links and ranks anchored by direct calls.
use super::{AtomicBool, Result, Topology, check_cancel};
use std::collections::VecDeque;

pub(super) struct Dependencies {
    pub(super) components: Vec<Vec<usize>>,
    pub(super) neighbors: Vec<Vec<Neighbor>>,
    pub(super) ranks: Vec<i64>,
}

#[derive(Clone, Copy)]
pub(super) struct Neighbor {
    pub(super) area: usize,
    pub(super) step: i64,
    pub(super) ordered: bool,
}

impl Dependencies {
    pub(super) fn new(topology: &Topology, cancel: &AtomicBool) -> Result<Self> {
        let mut neighbors = vec![Vec::new(); topology.areas.len()];
        for crossing in &topology.crossings {
            check_cancel(cancel)?;
            let ordered =
                crossing.direct && topology.ranks[crossing.from] != topology.ranks[crossing.to];
            neighbors[crossing.from].push(Neighbor {
                area: crossing.to,
                step: 1,
                ordered,
            });
            neighbors[crossing.to].push(Neighbor {
                area: crossing.from,
                step: -1,
                ordered,
            });
        }
        let components = components(&neighbors, cancel)?;
        let mut ranks: Vec<_> = topology
            .ranks
            .iter()
            .map(|rank| rank.map(|rank| rank as i64))
            .collect();
        for component in &components {
            extend_ranks(component, &neighbors, &mut ranks, cancel)?;
        }
        Ok(Self {
            components,
            neighbors,
            ranks: ranks.into_iter().map(|rank| rank.unwrap_or(0)).collect(),
        })
    }
}

fn components(neighbors: &[Vec<Neighbor>], cancel: &AtomicBool) -> Result<Vec<Vec<usize>>> {
    let mut connected = Vec::new();
    let mut detached = Vec::new();
    let mut visited = vec![false; neighbors.len()];
    for (area, links) in neighbors.iter().enumerate() {
        check_cancel(cancel)?;
        if links.is_empty() {
            detached.push(area);
            continue;
        }
        if !visited[area] {
            connected.push(collect_component(area, neighbors, &mut visited, cancel)?);
        }
    }
    connected.sort_by_cached_key(|members| {
        let traffic = members
            .iter()
            .map(|&area| neighbors[area].len())
            .sum::<usize>();
        (std::cmp::Reverse(traffic), members[0])
    });
    if !detached.is_empty() {
        connected.push(detached);
    }
    Ok(connected)
}

fn collect_component(
    first: usize,
    neighbors: &[Vec<Neighbor>],
    visited: &mut [bool],
    cancel: &AtomicBool,
) -> Result<Vec<usize>> {
    let mut members = Vec::new();
    let mut queue = VecDeque::from([first]);
    visited[first] = true;
    while let Some(member) = queue.pop_front() {
        check_cancel(cancel)?;
        members.push(member);
        for &Neighbor { area, .. } in &neighbors[member] {
            if !std::mem::replace(&mut visited[area], true) {
                queue.push_back(area);
            }
        }
    }
    members.sort_unstable();
    Ok(members)
}

fn extend_ranks(
    component: &[usize],
    neighbors: &[Vec<Neighbor>],
    ranks: &mut [Option<i64>],
    cancel: &AtomicBool,
) -> Result<()> {
    let mut queue: VecDeque<_> = component
        .iter()
        .copied()
        .filter_map(|area| Some((area, ranks[area]?)))
        .collect();
    if queue.is_empty()
        && let Some(seed) = component.iter().copied().max_by_key(|&area| {
            let bias = neighbors[area]
                .iter()
                .map(|neighbor| neighbor.step)
                .sum::<i64>();
            (bias, std::cmp::Reverse(area))
        })
    {
        ranks[seed] = Some(0);
        queue.push_back((seed, 0));
    }
    while let Some((area, rank)) = queue.pop_front() {
        check_cancel(cancel)?;
        for &Neighbor { area, step, .. } in &neighbors[area] {
            if ranks[area].is_none() {
                let next = rank + step;
                ranks[area] = Some(next);
                queue.push_back((area, next));
            }
        }
    }
    Ok(())
}
