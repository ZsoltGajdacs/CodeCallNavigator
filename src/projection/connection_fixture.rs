//! Deterministic placement for tooling scenes without a Graphviz process.
use crate::projection::{FlowDirection, GraphView, ViewNode, card_metrics, ordering};
use std::collections::BTreeMap;

const COLUMN: f32 = card_metrics::WIDTH + 120.0;
const ROW: f32 = card_metrics::HEIGHT + 72.0;

pub(crate) fn position(view: &mut GraphView) {
    let [width, height] = place_cards(view);
    for group in &mut view.boundary_boxes {
        group.measure(&view.nodes);
    }
    for edge in &mut view.edges {
        edge.points = route(&view.nodes[edge.from], &view.nodes[edge.to]);
    }
    view.size = [width.max(400.0), height.max(300.0)];
}

fn place_cards(view: &mut GraphView) -> [f32; 2] {
    let roots = view
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(index, node)| node.entry_root.then_some(index))
        .collect();
    let order = ordering::traversal(&view.nodes, &view.edges, roots, FlowDirection::Callees);
    let groups = groups(view);
    let mut rows = BTreeMap::<_, usize>::new();
    let mut height = vec![0; view.boundary_boxes.len() + 1];
    let mut width: f32 = 0.0;
    for (index, order) in order {
        let group = groups[index];
        let row = rows.entry((group, order.rank)).or_default();
        let x = 72.0 + order.rank as f32 * COLUMN;
        view.nodes[index].position = [x, *row as f32 * ROW];
        *row += 1;
        height[group] = height[group].max(*row);
        width = width.max(x + COLUMN);
    }
    let mut next_top = 64.0;
    let tops: Vec<_> = height
        .into_iter()
        .map(|rows| {
            let top = next_top;
            next_top += rows as f32 * ROW + 80.0;
            top
        })
        .collect();
    for (node, group) in view.nodes.iter_mut().zip(groups) {
        node.position[1] += tops[group];
    }
    [width, next_top]
}

fn groups(view: &GraphView) -> Vec<usize> {
    let mut groups = vec![0; view.nodes.len()];
    for (group, boundary) in view.boundary_boxes.iter().enumerate() {
        for &member in &boundary.members {
            groups[member] = group + 1;
        }
    }
    groups
}

fn route(from: &ViewNode, to: &ViewNode) -> Vec<[f32; 2]> {
    let forward = from.position[0] <= to.position[0];
    let start = port(from, forward);
    let end = port(to, !forward);
    let bend = if forward { 46.0 } else { -46.0 };
    let rise = if std::ptr::eq(from, to) { 64.0 } else { 0.0 };
    vec![
        start,
        [start[0] + bend, start[1] - rise],
        [end[0] - bend, end[1] - rise],
        end,
    ]
}

fn port(node: &ViewNode, right: bool) -> [f32; 2] {
    [
        node.position[0] + node.size[0] * f32::from(u8::from(right)),
        node.position[1] + node.size[1] / 2.0,
    ]
}
