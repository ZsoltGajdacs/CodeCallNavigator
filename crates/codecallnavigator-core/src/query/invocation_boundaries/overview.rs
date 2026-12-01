//! Complete membership and visible relationships for the detected regions.
use super::{
    InvocationBoundaryMembership, InvocationBoundaryOverview,
    depth::members_within_depth,
    detection::{ClassCalls, Region, discover},
};
use crate::graph::{Filter, GraphIndex};

#[derive(Clone, Copy)]
enum Visibility {
    Outside,
    Hidden,
    Visible,
}

fn shows_relationship(source: Visibility, target: Visibility) -> bool {
    use Visibility::{Outside, Visible};
    matches!(
        (source, target),
        (Visible, Outside | Visible) | (Outside, Visible)
    )
}

pub(super) fn select(
    graph: &GraphIndex,
    depth: Option<u32>,
    filter: &Filter,
) -> InvocationBoundaryOverview {
    let (calls, regions) = discover(graph);
    let mut visibility = vec![Visibility::Outside; calls.classes.identities.len()];
    let regions: Vec<_> = regions
        .iter()
        .map(|region| membership(&calls, region, depth, &mut visibility))
        .collect();
    let snapshot_edges = if regions.is_empty() {
        Vec::new()
    } else {
        // Count a crossing relationship once even if both endpoints belong to regions.
        // Include within-class relationships here without making them part of discovery.
        calls
            .classes
            .relationships(graph, filter)
            .filter(|call| shows_relationship(visibility[call.source], visibility[call.target]))
            .map(|call| call.relationship)
            .collect()
    };
    InvocationBoundaryOverview {
        regions,
        snapshot_edges,
    }
}

fn membership(
    calls: &ClassCalls,
    region: &Region,
    depth: Option<u32>,
    visibility: &mut [Visibility],
) -> InvocationBoundaryMembership {
    let within_depth = depth.map(|depth| members_within_depth(calls, region, depth));
    let eligible = within_depth.as_deref().unwrap_or(&region.members);
    for &member in &region.members {
        visibility[member] = Visibility::Hidden;
    }
    for &member in eligible {
        visibility[member] = Visibility::Visible;
    }
    let gateway = calls.classes.identities[region.gateway].clone();
    let members = std::iter::once(gateway.clone())
        .chain(
            eligible
                .iter()
                .copied()
                .filter(|&member| member != region.gateway)
                .map(|member| calls.classes.identities[member].clone()),
        )
        .collect();
    InvocationBoundaryMembership { gateway, members }
}
