//! Complete membership and visible relationships for the detected regions.
use super::{
    InvocationBoundaryMembership, InvocationBoundaryOverview, InvocationBoundaryStandalone,
    depth::members_within_depth,
    detection::{ClassCalls, Region, discover},
    relationships::ClassIndex,
};
use crate::{
    graph::{Filter, GraphIndex},
    search::ClassIdentity,
};

#[derive(Clone, Copy)]
enum Visibility {
    Outside,
    Hidden,
    Visible,
}

pub(super) fn select(
    graph: &GraphIndex,
    depth: Option<u32>,
    filter: &Filter,
) -> InvocationBoundaryOverview {
    use Visibility::{Outside, Visible};

    let (calls, regions) = discover(graph);
    let mut visibility = vec![Outside; calls.classes.identities.len()];
    let regions: Vec<_> = regions
        .iter()
        .map(|region| membership(&calls, region, depth, &mut visibility))
        .collect();
    let classes = standalone_classes(graph, filter, &calls.classes, &visibility);
    let mut snapshot_edges = Vec::new();
    let mut standalone_edges = Vec::new();
    for call in calls.classes.relationships(graph, filter) {
        match (visibility[call.source], visibility[call.target]) {
            (Visible, Outside | Visible) | (Outside, Visible) => {
                snapshot_edges.push(call.relationship);
            }
            (Outside, Outside) => standalone_edges.push(call.relationship),
            _ => {}
        }
    }
    InvocationBoundaryOverview {
        regions,
        snapshot_edges,
        standalone: Some(InvocationBoundaryStandalone {
            classes,
            snapshot_edges: standalone_edges,
        }),
    }
}

fn standalone_classes(
    graph: &GraphIndex,
    filter: &Filter,
    classes: &ClassIndex,
    visibility: &[Visibility],
) -> Vec<ClassIdentity> {
    let mut included = vec![false; classes.identities.len()];
    for (node, &class) in graph.data.nodes.iter().zip(&classes.method_classes) {
        if matches!(visibility[class], Visibility::Outside) && filter.accepts_node(node) {
            included[class] = true;
        }
    }
    classes
        .identities
        .iter()
        .zip(included)
        .filter(|&(_, include)| include)
        .map(|(class, _)| class.clone())
        .collect()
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
