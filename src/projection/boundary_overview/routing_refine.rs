//! Bounded refinement spends detailed search on the most conflicted long routes.
use super::{
    Obstacles, Topology, Trunk, check_cancel, positioned_ports,
    ranking::{Nearby, RouteRank},
    score,
};
use crate::projection::boundary_overview::Rect;
use anyhow::Result;
use std::sync::atomic::AtomicBool;

const MAX_ATTEMPTS: usize = 80;
const SEARCH_WORK: usize = 780_000;

pub(in crate::projection::boundary_overview) fn routes(
    topology: &Topology,
    areas: &[Rect],
    baseline: &[Trunk],
    cancel: &AtomicBool,
) -> Result<Vec<Trunk>> {
    let attempts = attempts(areas.len(), baseline.len());
    let mut trunks = baseline.to_vec();
    if attempts == 0 {
        return Ok(trunks);
    }
    let mut nearby = Nearby::default();
    for trunk in baseline {
        check_cancel(cancel)?;
        nearby.insert(trunk);
    }
    let candidates = shortlist(baseline, attempts, cancel, |index| {
        rank_at(topology, baseline, &nearby, index).contacts(&baseline[index])
    })?;
    let obstacles = Obstacles::new(areas);
    let ports = positioned_ports::locate(topology, areas);
    for index in candidates {
        check_cancel(cancel)?;
        let rank = rank_at(topology, &trunks, &nearby, index);
        let route = obstacles.refine(
            [ports[index].exit, ports[index].entry],
            &trunks[index],
            |candidate| rank.quality(candidate),
        );
        nearby.replace(index, &route);
        trunks[index] = route;
    }
    Ok(trunks)
}

fn attempts(areas: usize, routes: usize) -> usize {
    // Each attempt tries a bounded set of paths and measures nearby contacts.
    let work = areas
        .saturating_mul(140)
        .saturating_add(routes.min(128) * 100);
    (SEARCH_WORK / work.max(1)).min(MAX_ATTEMPTS).min(routes)
}

fn shortlist(
    baseline: &[Trunk],
    attempts: usize,
    cancel: &AtomicBool,
    measure: impl Fn(usize) -> score::Contacts,
) -> Result<Vec<usize>> {
    let mut eligible: Vec<_> = baseline
        .iter()
        .enumerate()
        .map(|(index, trunk)| (index, score::length(&trunk.vertices)))
        .collect();
    eligible.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut contacts = Vec::new();
    for (index, length) in eligible.into_iter().take(attempts * 3) {
        check_cancel(cancel)?;
        contacts.push((index, measure(index), length));
    }
    contacts.sort_unstable_by(|a, b| {
        b.1.compare(a.1)
            .then_with(|| b.2.total_cmp(&a.2))
            .then(a.0.cmp(&b.0))
    });
    Ok(contacts
        .into_iter()
        .take(attempts)
        .map(|(index, _, _)| index)
        .collect())
}

fn rank_at<'a>(
    topology: &'a Topology,
    trunks: &'a [Trunk],
    nearby: &'a Nearby,
    index: usize,
) -> RouteRank<'a> {
    RouteRank {
        crossing: &topology.crossings[index],
        crossings: &topology.crossings,
        trunks,
        nearby,
        ignore: Some(index),
    }
}
