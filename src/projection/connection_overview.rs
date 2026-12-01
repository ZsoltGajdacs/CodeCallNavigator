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
    let mut view = overview();
    view.boundary_overview = Some(Default::default());
    let mut classes = ClassCards::default();
    view.edges = boundary_connectors(graph, &mut view, &mut classes, snapshot.snapshot_edges);
    super::within_class::collect(&mut view);
    let mut membership = HashSet::new();
    for region in snapshot.regions {
        let mut members = Vec::with_capacity(region.members.len());
        for identity in region.members {
            let class = classes.insert(&mut view, &identity, None);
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
    if view.boundary_boxes.is_empty() {
        view.message =
            "No single-gateway regions were found in the analyzed production calls.".into();
    }
    Ok(view)
}

fn boundary_connectors(
    graph: &GraphIndex,
    view: &mut GraphView,
    classes: &mut ClassCards,
    snapshot_edges: Vec<u32>,
) -> Vec<super::ViewEdge> {
    let mut connectors = Connectors::default();
    for index in snapshot_edges {
        let edge = &graph.data.edges[index as usize];
        let [from, to] = [edge.from, edge.to].map(|member| {
            let node = &graph.data.nodes[member as usize];
            classes.insert(
                view,
                &ClassIdentity::from_node(node),
                Some(class_name(node)),
            )
        });
        connectors.add_snapshot(graph, index, (from, to));
    }
    connectors.finish()
}

fn overview() -> GraphView {
    GraphView {
        horizontal: true,
        connection_overview: true,
        pages: 1,
        ..Default::default()
    }
}
