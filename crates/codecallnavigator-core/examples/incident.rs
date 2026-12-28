//! Headless differential probe for the core's ordered incident relationships.
use anyhow::{Context, Result, bail};
use codecallnavigator_core::{
    graph::{Direction, Filter, GraphIndex},
    model::{Edge, GraphData, Node},
};
use std::{
    io::{self, Read},
    process::ExitCode,
    sync::Arc,
};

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

fn read_graph(input: &str) -> Result<GraphIndex> {
    let mut lines = input.lines();
    let count: u32 = lines.next().context("Missing node count")?.trim().parse()?;
    let edges = lines.map(edge).collect::<Result<Vec<_>>>()?;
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

fn symbol_ids(input: &str) -> Result<String> {
    let rows: Vec<Vec<String>> = serde_json::from_str(input)?;
    let root = rows
        .first()
        .and_then(|row| row.first())
        .context("Missing root")?;
    let mut graph = GraphData::default();
    for row in rows.iter().skip(1) {
        let [
            language,
            id,
            build,
            file,
            container,
            kind,
            label,
            signature,
            key,
        ] = row.as_slice()
        else {
            bail!("Expected nine symbol fields");
        };
        graph.nodes.push(Node {
            language: language.clone(),
            id: id.clone(),
            build: build.clone(),
            file: file.clone(),
            container: container.clone(),
            kind: kind.clone(),
            label: label.clone(),
            signature: signature.clone(),
            ..Node::default()
        });
        if !key.is_empty() {
            graph.export_identities.insert(id.clone(), key.clone());
        }
    }
    let artifact = codecallnavigator_core::artifact::canonical_with_identities(
        &graph,
        &[("repo".into(), root.into())],
        &graph.export_identities,
    )?;
    let nodes = artifact.graph["nodes"]
        .as_array()
        .context("Missing nodes")?;
    let mut ids = nodes
        .iter()
        .map(|n| n["id"].as_str().context("Missing ID"))
        .collect::<Result<Vec<_>>>()?;
    ids.sort_unstable();
    Ok(serde_json::to_string(&ids)?)
}

fn run() -> Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    if input.starts_with('{') {
        print!("{}", serde_json::from_str::<Request>(&input)?.evaluate()?);
        return Ok(());
    }
    if input.starts_with('[') {
        print!("{}", symbol_ids(&input)?);
        return Ok(());
    }
    let graph = read_graph(&input)?;
    for index in graph.incident_edges(0, Direction::Both, &Filter::default()) {
        let edge = &graph.data.edges[index as usize];
        println!(
            "{index} {} {} {} {}",
            edge.from, edge.to, edge.count, edge.certainty
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::from(2)
        }
    }
}

use codecallnavigator_core::query::{self, Limits, Query, SelectionKind};
use serde_json::{Value, json};

#[derive(serde::Deserialize)]
struct Request {
    op: String,
    ids: Vec<String>,
    links: Vec<(u32, u32)>,
    start: String,
    target: String,
    depth: u32,
    direction: Direction,
    node_limit: usize,
    edge_limit: usize,
    render: bool,
}

impl Request {
    fn graph(&self) -> Result<GraphIndex> {
        let nodes = self
            .ids
            .iter()
            .enumerate()
            .map(|(i, id)| Node {
                id: id.clone(),
                is_test: id == "test",
                file: format!("f{}", i % 2),
                container: format!("C{}", i % 3),
                ..Node::default()
            })
            .collect();
        let edges = self
            .links
            .iter()
            .map(|&(from, to)| Edge {
                from,
                to,
                kind: "call".into(),
                count: 1,
                certainty: "direct".into(),
                provenance: String::new(),
                evidence: Vec::new(),
            })
            .collect();
        GraphIndex::new(Arc::new(GraphData {
            nodes,
            edges,
            ..GraphData::default()
        }))
    }

    fn kind(&self) -> Result<SelectionKind> {
        let direction = self.direction;
        let depth = self.depth;
        Ok(match self.op.as_str() {
            "overview" => SelectionKind::Overview,
            "file" => SelectionKind::File { file: "f0".into() },
            "class" => SelectionKind::Class {
                build: String::new(),
                project: String::new(),
                container: "C0".into(),
            },
            "path" => SelectionKind::Path {
                from: self.start.clone(),
                to: self.target.clone(),
            },
            "entries" => SelectionKind::EntryPoints { direction, depth },
            "walk" | "neighbors" => SelectionKind::Neighborhood {
                symbols: vec![self.start.clone()],
                direction,
                depth: if self.op == "neighbors" { 1 } else { depth },
            },
            _ => bail!("Unknown operation"),
        })
    }

    fn evaluate(&self) -> Result<Value> {
        let graph = self.graph()?;
        let filter = Filter::default();
        if self.op == "cycles" {
            let summary = graph.filter_summary(&filter);
            return Ok(json!([
                graph.cycles(&filter),
                summary.hidden_nodes,
                summary.hidden_edges
            ]));
        }
        if self.op == "inspect" {
            let query = Query::Inspect {
                symbol: self.start.clone(),
                filter,
            };
            let v = query::execute(&graph, &query).map_err(|e| anyhow::anyhow!(e.code))?;
            return Ok(json!([v["incoming"], v["outgoing"], v["snapshot_edges"]]));
        }
        let kind = self.kind()?;
        let limits = Limits {
            nodes: self.node_limit,
            edges: self.edge_limit,
        };
        let s = if self.render {
            query::select_render(&graph, &kind, &filter)
        } else {
            query::select(&graph, &kind, &filter, limits)
        }
        .map_err(|e| anyhow::anyhow!(e.code))?;
        Ok(json!([
            s.nodes,
            s.edges,
            s.roots,
            s.omitted_nodes,
            s.omitted_edges
        ]))
    }
}
