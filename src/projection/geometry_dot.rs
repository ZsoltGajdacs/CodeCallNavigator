//! Graphviz input for traversal and connection layouts.
use crate::projection::{GraphView, boundaries::BoundaryBox, card_metrics};
use std::{collections::BTreeMap, fmt::Write};

pub(super) fn input(view: &GraphView) -> String {
    let direction = if view.horizontal { "LR" } else { "TB" };
    let mut source = format!(
        "digraph G {{ graph [rankdir={direction},nodesep=0.35,ranksep=0.8]; node [label=\"\",shape=box,fixedsize=true,width=3.3,height=0.85];\n",
    );
    append_nodes(&mut source, view);
    append_ranks(&mut source, view);
    append_edges(&mut source, view);
    source.push('}');
    source
}

pub(crate) fn append_nodes(source: &mut String, view: &GraphView) {
    for (index, node) in view.nodes.iter().enumerate() {
        let width = node.size[0].max(card_metrics::WIDTH) / 72.0;
        let height = node.size[1].max(card_metrics::HEIGHT) / 72.0;
        let _ = writeln!(source, "n{index} [width={width},height={height}];");
    }
}

fn append_ranks(source: &mut String, view: &GraphView) {
    if !view.boundary_boxes.is_empty() {
        for group in &view.boundary_boxes {
            append_cluster(source, group);
        }
    } else if view.connection_overview {
        append_entry_roots(source, view);
    } else {
        traversal_constraints(view, source);
    }
}

fn append_edges(source: &mut String, view: &GraphView) {
    let clustered = !view.boundary_boxes.is_empty();
    for (index, edge) in view.edges.iter().enumerate() {
        let constraints =
            clustered || (view.connection_overview && !view.nodes[edge.to].entry_root);
        let _ = writeln!(
            source,
            "n{} -> n{} [id=\"e{index}\",constraint={constraints}];",
            edge.from, edge.to
        );
    }
}

pub(crate) fn append_cluster(source: &mut String, group: &BoundaryBox) {
    let name = cluster_name(group);
    let _ = writeln!(
        source,
        "subgraph {name} {{ margin=20; labelloc=t; label=\" \";"
    );
    for member in &group.members {
        let _ = writeln!(source, "n{member};");
    }
    source.push_str("}\n");
}

fn append_entry_roots(source: &mut String, view: &GraphView) {
    source.push_str("{rank=source; ");
    for (index, _) in view
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.entry_root)
    {
        let _ = write!(source, "n{index}; ");
    }
    source.push_str("}\n");
}

pub(super) fn cluster_name(group: &BoundaryBox) -> String {
    let mut name = String::from("cluster_");
    for byte in group.key.bytes() {
        let _ = write!(name, "{byte:02x}");
    }
    name
}

fn traversal_constraints(view: &GraphView, source: &mut String) {
    let mut ranks: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (index, order) in view.ordering.iter().enumerate() {
        source.push_str(&format!("n{index};\n"));
        ranks.entry(order.rank).or_default().push(index);
        if let Some(parent) = order.parent {
            let (above, below) = if view.ordering[parent].rank < order.rank {
                (parent, index)
            } else {
                (index, parent)
            };
            source.push_str(&format!("n{above} -> n{below} [style=invis,weight=100];\n"));
        }
    }
    // Explicit same-rank order keeps each parent's children adjacent even when
    // shared methods and recursive cross-links would otherwise rearrange them.
    for members in ranks.values() {
        append_rank(source, members);
    }
    // Preserve vertical order for pages whose owning parents are on another page.
    let representatives: Vec<_> = ranks.values().map(|members| members[0]).collect();
    for pair in representatives.windows(2) {
        source.push_str(&format!(
            "n{} -> n{} [style=invis,weight=0];\n",
            pair[0], pair[1]
        ));
    }
}

fn append_rank(source: &mut String, members: &[usize]) {
    source.push_str("{rank=same; ");
    for index in members {
        source.push_str(&format!("n{index}; "));
    }
    for pair in members.windows(2) {
        source.push_str(&format!(
            "n{} -> n{} [style=invis,weight=1000]; ",
            pair[0], pair[1]
        ));
    }
    source.push_str("}\n");
}
