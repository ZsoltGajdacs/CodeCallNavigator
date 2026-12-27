//! Complete connection canvases projected from one saved graph generation.
use super::{
    GraphView,
    boundaries::BoundaryBox,
    connection_cards::{ClassCards, Connectors},
    entry_points::entry_card,
};
use anyhow::{Context, Result, ensure};
use codecallnavigator::{
    graph::GraphIndex,
    query::{EntryPointOverview, InvocationBoundaryOverview},
    search::{ClassIdentity, class_name},
};
use std::collections::{HashMap, HashSet};

pub(crate) fn entry_points(graph: &GraphIndex, snapshot: EntryPointOverview) -> Result<GraphView> {
    let mut view = overview();
    let mut indices = HashMap::new();
    for root in &snapshot.entries {
        let card = entry_card(graph, root)?;
        let member = card.member.context("Entry card has no method")?;
        ensure!(
            indices.insert(member, view.nodes.len()).is_none(),
            "Overview repeated an entry point"
        );
        view.nodes.push(card);
    }
    let roots = indices.len();
    let mut classes = ClassCards::default();
    for method in snapshot.snapshot_nodes {
        indices.entry(method).or_insert_with(|| {
            let node = &graph.data.nodes[method as usize];
            let identity = ClassIdentity::from_node(node);
            let class = classes.insert(&mut view, &identity, Some(class_name(node)));
            view.nodes[class].count += 1;
            class
        });
    }
    view.edges = method_connectors(graph, snapshot.snapshot_edges, &indices)?;
    super::within_class::collect(&mut view);
    if roots == 0 {
        view.message = if snapshot.metadata_available {
            "No recognized entry points to display."
        } else {
            "Refresh the graph to collect entry-point metadata."
        }
        .into();
    }
    Ok(view)
}

fn method_connectors(
    graph: &GraphIndex,
    snapshot_edges: Vec<u32>,
    indices: &HashMap<u32, usize>,
) -> Result<Vec<super::ViewEdge>> {
    let mut connectors = Connectors::default();
    for index in snapshot_edges {
        let edge = &graph.data.edges[index as usize];
        let from = *indices
            .get(&edge.from)
            .context("Overview edge omitted its caller")?;
        let to = *indices
            .get(&edge.to)
            .context("Overview edge omitted its callee")?;
        connectors.add_snapshot(graph, index, (from, to));
    }
    Ok(connectors.finish())
}

pub(crate) fn boundaries(
    graph: &GraphIndex,
    snapshot: InvocationBoundaryOverview,
) -> Result<GraphView> {
    use super::boundary_overview::{BoundaryOverview, LayoutKind};

    let mut view = overview();
    let layout = if snapshot.standalone.is_some() {
        LayoutKind::CallMap
    } else {
        LayoutKind::Adaptive
    };
    view.boundary_overview = Some(BoundaryOverview {
        layout,
        ..Default::default()
    });
    let mut classes = ClassCards::default();
    let edges = snapshot.snapshot_edges.into_iter().chain(
        snapshot
            .standalone
            .iter()
            .flat_map(|snapshot| snapshot.snapshot_edges.iter().copied()),
    );
    view.edges = boundary_connectors(graph, &mut view, &mut classes, edges);
    super::within_class::collect(&mut view);
    let membership = place_regions(&mut view, &mut classes, snapshot.regions)?;
    if let Some(standalone) = snapshot.standalone {
        for identity in standalone.classes {
            let label = nonempty_class_name(&identity.container);
            let index = classes.insert(&mut view, &identity, Some(label));
            ensure!(
                !membership.contains(&index),
                "Overview repeated a boundary member as standalone"
            );
        }
    }
    if view.boundary_boxes.is_empty() {
        view.message =
            "No single-gateway regions were found in the analyzed production calls.".into();
    }
    Ok(view)
}

fn place_regions(
    view: &mut GraphView,
    classes: &mut ClassCards,
    regions: Vec<codecallnavigator::query::InvocationBoundaryMembership>,
) -> Result<HashSet<usize>> {
    let mut membership = HashSet::new();
    for region in regions {
        let mut members = Vec::with_capacity(region.members.len());
        for identity in region.members {
            let class = classes.insert(view, &identity, None);
            ensure!(
                membership.insert(class),
                "Overview repeated a boundary member"
            );
            members.push(class);
        }
        let gateway = classes
            .get(&region.gateway)
            .filter(|index| members.contains(index))
            .context("Overview boundary omitted its gateway")?;
        view.boundary_boxes.push(BoundaryBox::new(
            &mut view.nodes[gateway],
            &region.gateway,
            members,
            true,
        ));
    }
    Ok(membership)
}

fn boundary_connectors(
    graph: &GraphIndex,
    view: &mut GraphView,
    classes: &mut ClassCards,
    snapshot_edges: impl IntoIterator<Item = u32>,
) -> Vec<super::ViewEdge> {
    let mut connectors = Connectors::default();
    for index in snapshot_edges {
        let edge = &graph.data.edges[index as usize];
        let [from, to] = [edge.from, edge.to].map(|member| {
            let node = &graph.data.nodes[member as usize];
            classes.insert(
                view,
                &ClassIdentity::from_node(node),
                Some(nonempty_class_name(class_name(node))),
            )
        });
        connectors.add_snapshot(graph, index, (from, to));
    }
    connectors.finish()
}

fn nonempty_class_name(name: &str) -> &str {
    if name.is_empty() {
        "Top-level code"
    } else {
        name
    }
}

fn overview() -> GraphView {
    GraphView {
        horizontal: true,
        connection_overview: true,
        pages: 1,
        ..Default::default()
    }
}
