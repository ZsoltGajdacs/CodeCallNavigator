//! Headless differential probe for the core's ordered incident relationships.
use anyhow::{Context, Result, bail};
use codecallnavigator_core::{
    graph::{Direction, Filter, GraphIndex},
    model::{Edge, GraphData, Node},
};
use std::{io, process::ExitCode, sync::Arc};

fn edge(line: &str) -> Result<Edge> {
    let fields = line.split_whitespace().collect::<Vec<_>>();
    let [from, to, count, certainty] = fields.as_slice() else {
        bail!("Expected source, target, count and certainty");
    };
    if !matches!(*certainty, "direct" | "possible" | "dispatch") {
        bail!("Unsupported fixture certainty");
    }
    Ok(Edge {
        from: from.parse()?,
        to: to.parse()?,
        count: count.parse()?,
        certainty: (*certainty).to_owned(),
        kind: "call".into(),
        evidence: Vec::new(),
        provenance: String::new(),
    })
}

fn read_graph() -> Result<GraphIndex> {
    let mut lines = io::stdin().lines();
    let count: u32 = lines
        .next()
        .context("Missing node count")??
        .trim()
        .parse()?;
    let edges = lines.map(|line| edge(&line?)).collect::<Result<Vec<_>>>()?;
    let nodes = (0..count)
        .map(|index| Node {
            id: index.to_string(),
            ..Node::default()
        })
        .collect();
    GraphIndex::new(Arc::new(GraphData {
        nodes,
        edges,
        ..GraphData::default()
    }))
}

fn main() -> ExitCode {
    let graph = match read_graph() {
        Ok(graph) => graph,
        Err(error) => {
            eprintln!("{error:#}");
            return ExitCode::from(2);
        }
    };
    for index in graph.incident_edges(0, Direction::Both, &Filter::default()) {
        let edge = &graph.data.edges[index as usize];
        println!(
            "{index} {} {} {} {}",
            edge.from, edge.to, edge.count, edge.certainty
        );
    }
    ExitCode::SUCCESS
}
