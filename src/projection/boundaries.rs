//! Canvas projection of one CLI-owned invocation boundary.
use super::{
    GraphView, ViewNode,
    connection_cards::{ClassCards, class_label, display_edges},
};
use anyhow::{Context, Result};
use codecallnavigator::{
    graph::GraphIndex, query::InvocationBoundaryRegion, search::ClassIdentity,
};
use std::collections::HashMap;

pub(crate) const MEMBERS_PER_PAGE: usize = 12;

#[derive(Clone, Debug)]
pub(crate) struct BoundaryBox {
    pub key: String,
    pub name: String,
    pub members: Vec<usize>,
    pub position: [f32; 2],
    pub size: [f32; 2],
}

pub(crate) fn project(
    graph: &GraphIndex,
    region: InvocationBoundaryRegion,
    pages: usize,
    overview: bool,
) -> Result<GraphView> {
    let mut view = GraphView {
        focus_valid: true,
        horizontal: true,
        omitted_nodes: region.omitted_members,
        omitted_edges: region.omitted_edges,
        pages,
        ..Default::default()
    };
    let mut classes = ClassCards::default();
    let labels = class_labels(graph, &region);
    for identity in &region.members {
        classes.insert(&mut view, identity, labels.get(identity).copied());
    }
    let members = (0..view.nodes.len()).collect();
    let gateway = classes
        .get(&region.gateway)
        .context("Boundary result omitted its gateway class")?;
    view.boundary_boxes.push(BoundaryBox::new(
        &mut view.nodes[gateway],
        &region.gateway,
        members,
        overview,
    ));
    let links = region
        .edges
        .into_iter()
        .map(|edge| {
            let from = classes.insert(
                &mut view,
                &edge.from_class,
                labels.get(&edge.from_class).copied(),
            );
            let to = classes.insert(
                &mut view,
                &edge.to_class,
                labels.get(&edge.to_class).copied(),
            );
            (from, to, edge.relationship)
        })
        .collect::<Vec<_>>();
    view.edges = display_edges(links);
    super::within_class::collect(&mut view);
    for summary in region.within_class_edges {
        let class = classes
            .get(&summary.class)
            .context("Boundary summary references a class outside the preview")?;
        view.nodes[class].record_within_class(summary.classification, summary.count, []);
    }
    Ok(view)
}

fn class_labels<'a>(
    graph: &'a GraphIndex,
    region: &InvocationBoundaryRegion,
) -> HashMap<ClassIdentity, &'a str> {
    region
        .edges
        .iter()
        .flat_map(|edge| {
            [
                (&edge.from_class, &edge.relationship.from),
                (&edge.to_class, &edge.relationship.to),
            ]
        })
        .filter_map(|(class, symbol)| {
            class_label(graph, symbol).map(|label| (class.clone(), label))
        })
        .collect()
}

impl BoundaryBox {
    pub(super) fn new(
        gateway: &mut ViewNode,
        identity: &ClassIdentity,
        members: Vec<usize>,
        openable: bool,
    ) -> Self {
        gateway.detail = "Gateway".into();
        if openable {
            gateway.boundary_gateway = Some(identity.clone());
        }
        Self::group(
            super::class_key(identity),
            format!("{} boundary", gateway.label),
            members,
        )
    }

    pub(super) fn group(key: String, name: String, members: Vec<usize>) -> Self {
        Self {
            key,
            name,
            members,
            position: [0.0; 2],
            size: [0.0; 2],
        }
    }

    pub(super) fn measure(&mut self, nodes: &[ViewNode]) {
        const PADDING: f32 = 16.0;
        const HEADER: f32 = 24.0;
        let mut min = [f32::INFINITY, f32::INFINITY];
        let mut max = [f32::NEG_INFINITY, f32::NEG_INFINITY];
        for &index in &self.members {
            let node = &nodes[index];
            for axis in 0..2 {
                min[axis] = min[axis].min(node.position[axis]);
                max[axis] = max[axis].max(node.position[axis] + node.size[axis]);
            }
        }
        self.position = [min[0] - PADDING, min[1] - PADDING - HEADER];
        self.size = [
            max[0] - min[0] + 2.0 * PADDING,
            max[1] - min[1] + 2.0 * PADDING + HEADER,
        ];
    }
}
