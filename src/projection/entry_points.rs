//! Card projection of CLI entry-point results.
use super::{
    GraphView, NodeOrder, ViewEdge, ViewNode, card_metrics,
    connection_cards::{class_card, class_label, display_edges},
};
use anyhow::{Context, Result};
use codecallnavigator::{
    graph::GraphIndex,
    query::{EntryPointDescriptor, EntryPointEdge, EntryPointFocus, EntryPointKind, EntryPointRow},
    search::ClassIdentity,
};
use std::collections::{BTreeMap, HashMap};

const MARGIN: f32 = 24.0;
const GAP: f32 = 36.0;
const COLUMN_GAP: f32 = 108.0;

pub(crate) fn preview(graph: &GraphIndex, row: EntryPointRow) -> Result<GraphView> {
    let row_height = row.classes.len().max(1) as f32 * (card_metrics::HEIGHT + GAP) - GAP;
    let class_x = MARGIN + card_metrics::WIDTH + COLUMN_GAP;
    let mut root = entry_card(graph, &row.entry)?;
    root.position = [MARGIN, MARGIN + (row_height - root.size[1]) / 2.0];
    let mut view = GraphView {
        nodes: vec![root],
        size: [
            class_x + card_metrics::WIDTH + MARGIN,
            row_height + 2.0 * MARGIN,
        ],
        omitted_nodes: row.omitted_classes,
        omitted_edges: row.omitted_edges,
        ..Default::default()
    };
    for (index, reachable) in row.classes.into_iter().enumerate() {
        let label = reachable
            .edges
            .first()
            .and_then(|edge| class_label(graph, &edge.to));
        let mut card = class_card(&reachable.identity, &row.entry.symbol, label);
        card.position = [
            class_x,
            MARGIN + index as f32 * (card_metrics::HEIGHT + GAP),
        ];
        let target = view.nodes.len();
        let points = preview_route(&view.nodes[0], &card);
        view.nodes.push(card);
        let links = reachable.edges.into_iter().map(|edge| (0, target, edge));
        view.edges
            .extend(display_edges(links).into_iter().map(|mut link| {
                link.points = points.into();
                link
            }));
    }
    Ok(view)
}

fn preview_route(root: &ViewNode, target: &ViewNode) -> [[f32; 2]; 4] {
    let start = [
        root.position[0] + root.size[0],
        root.position[1] + root.size[1] / 2.0,
    ];
    let end = [
        target.position[0],
        target.position[1] + target.size[1] / 2.0,
    ];
    let mid = (start[0] + end[0]) / 2.0;
    [start, [mid, start[1]], [mid, end[1]], end]
}

pub(crate) fn focus(graph: &GraphIndex, result: EntryPointFocus) -> Result<GraphView> {
    let mut root = entry_card(graph, &result.entry)?;
    root.entry_root = false;
    let mut view = GraphView {
        horizontal: true,
        focus_valid: true,
        focus_keys: vec![root.key.clone()],
        nodes: vec![root],
        ordering: vec![NodeOrder::default()],
        omitted_nodes: result.omitted_nodes,
        omitted_edges: result.omitted_edges,
        pages: 1,
        ..Default::default()
    };
    let mut class_indices = BTreeMap::new();
    let mut symbols = HashMap::from([(result.entry.symbol.as_str(), 0)]);
    for member in &result.members {
        let symbol = &member.symbol;
        if symbol == &result.entry.symbol {
            continue;
        }
        let index = graph
            .node_index(symbol)
            .context("CLI returned an unknown entry-point member")?;
        let node = &graph.data.nodes[index as usize];
        let identity = ClassIdentity::from_node(node);
        let rank = member.depth as i32;
        let representative = *class_indices.entry(identity.clone()).or_insert_with(|| {
            let index = view.nodes.len();
            view.nodes.push(class_card(
                &identity,
                "",
                Some(codecallnavigator::search::class_name(node)),
            ));
            view.ordering.push(NodeOrder { rank, parent: None });
            index
        });
        view.nodes[representative].count += 1;
        view.ordering[representative].rank = view.ordering[representative].rank.min(rank);
        symbols.insert(symbol.as_str(), representative);
    }
    view.edges = focus_edges(&mut view, &symbols, result.edges)?;
    super::within_class::collect(&mut view);
    Ok(view)
}

fn focus_edges(
    view: &mut GraphView,
    symbols: &HashMap<&str, usize>,
    edges: Vec<EntryPointEdge>,
) -> Result<Vec<ViewEdge>> {
    let mut visible = Vec::new();
    for edge in edges {
        let from = *symbols
            .get(edge.from.as_str())
            .context("CLI returned an unknown edge source")?;
        let to = *symbols
            .get(edge.to.as_str())
            .context("CLI returned an unknown edge target")?;
        if from == to {
            view.nodes[from].internal_edges += 1;
            if view.nodes[from].group_kind != Some(super::GroupKind::Class) {
                continue;
            }
        }
        if view.ordering[from].rank < view.ordering[to].rank {
            view.ordering[to].parent = Some(from);
        }
        visible.push((from, to, edge));
    }
    Ok(display_edges(visible))
}

pub(super) fn entry_card(graph: &GraphIndex, entry: &EntryPointDescriptor) -> Result<ViewNode> {
    let member = graph
        .node_index(&entry.symbol)
        .context("CLI returned an unknown entry point")?;
    let detail = match entry.kind {
        EntryPointKind::ApplicationStart | EntryPointKind::Http => entry.handler.clone(),
        EntryPointKind::Framework => format!("Framework · {}", entry.handler),
    };
    Ok(ViewNode {
        key: entry.symbol.clone(),
        label: entry.name.clone(),
        description: entry.handler.clone(),
        detail,
        member: Some(member),
        count: 1,
        application_start: entry.kind == EntryPointKind::ApplicationStart,
        entry_root: true,
        size: card_metrics::size(0),
        ..Default::default()
    })
}
