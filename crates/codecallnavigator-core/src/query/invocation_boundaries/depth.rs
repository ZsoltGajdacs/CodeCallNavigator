//! Outgoing class-call distance from a region's gateway.
use super::detection::{ClassCalls, Region};
use std::collections::BTreeSet;

pub(super) fn members_within_depth(
    calls: &ClassCalls,
    region: &Region,
    maximum: u32,
) -> Vec<usize> {
    let mut visited = BTreeSet::from([region.gateway]);
    let mut members = vec![region.gateway];
    let mut frontier = members.clone();
    for _ in 0..maximum {
        frontier = frontier
            .into_iter()
            .flat_map(|source| member_successors(calls, region, source))
            .filter(|&target| visited.insert(target))
            .collect();
        if frontier.is_empty() {
            break;
        }
        // Keep shallow members on the same page when depth increases.
        frontier.sort_unstable();
        members.extend(&frontier);
    }
    members
}

fn member_successors<'a>(
    calls: &'a ClassCalls,
    region: &'a Region,
    source: usize,
) -> impl Iterator<Item = usize> + 'a {
    calls.incident[source]
        .iter()
        .map(|&index| calls.calls[index])
        .filter(move |call| call.source == source && region.contains(call.target))
        .map(|call| call.target)
}
