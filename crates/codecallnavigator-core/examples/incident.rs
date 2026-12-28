//! Headless differential probe for core graph and search operations.
#[path = "incident/artifacts.rs"]
mod artifacts;
#[path = "incident/comparison.rs"]
mod comparison;
#[path = "incident/flows.rs"]
mod flows;
#[path = "incident/inputs.rs"]
mod inputs;
#[path = "incident/layers.rs"]
mod layers;
#[path = "incident/regions.rs"]
mod regions;
#[path = "incident/routes.rs"]
mod routes;
#[path = "incident/storage.rs"]
mod storage;
#[path = "incident/styles.rs"]
mod styles;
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
    if let Some(data) = input.strip_prefix("storage:") {
        print!("{}", storage::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("artifact:") {
        print!("{}", artifacts::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("comparison:") {
        print!("{}", comparison::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("flows:") {
        print!("{}", flows::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("inputs:") {
        print!("{}", inputs::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("layers:") {
        print!("{}", layers::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("styles:") {
        print!("{}", styles::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("routes:") {
        print!("{}", routes::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("region:") {
        print!("{}", regions::evaluate(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("legacy:") {
        print!("{}", regions::legacy(data)?);
        return Ok(());
    }
    if let Some(data) = input.strip_prefix("search:") {
        print!(
            "{}",
            serde_json::from_str::<SearchFixture>(data)?.evaluate()?
        );
        return Ok(());
    }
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
    fn data(&self) -> Arc<GraphData> {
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
        Arc::new(GraphData {
            nodes,
            edges,
            ..GraphData::default()
        })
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
        let data = self.data();
        let start = std::time::Instant::now();
        let graph = GraphIndex::new(data)?;
        if self.op == "benchmark" {
            let indexing = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            let mut digest = 0;
            for i in 0..30 {
                let part =
                    graph.multi_neighborhood(&codecallnavigator_core::graph::MultiNeighborhood {
                        roots: &[i],
                        direction: Direction::Both,
                        depth: 2,
                        filter: &Filter::default(),
                    });
                digest += part.nodes.len() + part.edges.len();
            }
            return Ok(json!([indexing, start.elapsed().as_nanos(), digest]));
        }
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

use codecallnavigator_core::{
    boundary::BoundaryInventory,
    model::EntryPoints,
    query::EntryPointSelection,
    search::{NameSearchIndex, NameSearchQuery, SearchCategory, SearchTarget},
};

#[derive(serde::Deserialize)]
struct SearchFixture {
    rows: Vec<[String; 6]>,
    links: Vec<(u32, u32)>,
    op: String,
    text: String,
    offset: usize,
    limit: usize,
    metadata: bool,
    witness: Vec<String>,
    depth: u32,
}

impl SearchFixture {
    fn graph(&self) -> Result<GraphIndex> {
        let nodes = self
            .rows
            .iter()
            .map(|[id, label, signature, container, build, language]| Node {
                id: id.clone(),
                label: label.clone(),
                signature: signature.clone(),
                container: container.clone(),
                build: build.clone(),
                language: language.clone(),
                project: "app".into(),
                is_test: id == "hidden",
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
                certainty: "direct".into(),
                count: 1,
                provenance: String::new(),
                evidence: vec![],
            })
            .collect();
        let mut data = GraphData {
            nodes,
            edges,
            ..GraphData::default()
        };
        if self.metadata {
            data.entry_points = Some(EntryPoints {
                application_starts: vec!["main".into()],
                framework_entries: vec!["handler".into()],
                candidates: vec!["unused".into()],
            });
            data.boundaries = Some(serde_json::from_value::<BoundaryInventory>(
                json!({"version":1,"routes":[{
                    "symbol":"handler","build":"web","application":"app","framework":"axum","kind":"http",
                    "path":"/orders","methods":["GET"],"site":{"file":"main.rs","line":1},"order":0
                }]}),
            )?);
        }
        GraphIndex::new(Arc::new(data))
    }

    fn names(&self, graph: &GraphIndex) -> Value {
        let category = match self.op.as_str() {
            "classes" => SearchCategory::Classes,
            "methods" => SearchCategory::Methods,
            _ => SearchCategory::All,
        };
        let page = NameSearchIndex::new(&graph.data).search(&NameSearchQuery {
            text: &self.text,
            category,
            offset: self.offset,
            limit: self.limit,
        });
        let hits: Vec<_> = page
            .hits
            .iter()
            .map(|hit| {
                let members = match &hit.target {
                    SearchTarget::Class { members, .. } => members.to_vec(),
                    SearchTarget::Method { member, .. } => vec![*member],
                };
                json!([hit.name, hit.detail, hit.kind_label(), members])
            })
            .collect();
        json!([page.more, hits])
    }

    fn evaluate(&self) -> Result<Value> {
        let graph = self.graph()?;
        let offset = self.offset;
        let limit = self.limit;
        let depth = self.depth;
        let selection = match self.op.as_str() {
            "catalog" => EntryPointSelection::Catalog { offset, limit },
            "entry" => EntryPointSelection::Search {
                text: self.text.clone(),
                offset,
                limit,
            },
            "focus" => EntryPointSelection::Focus {
                symbol: self.text.clone(),
                depth,
                witness: self.witness.clone(),
            },
            "overview" => EntryPointSelection::Overview { depth: Some(depth) },
            _ => return Ok(self.names(&graph)),
        };
        let query = Query::EntryPoints {
            selection,
            filter: Filter::default(),
        };
        let result = query::execute(&graph, &query).map_err(|e| anyhow::anyhow!(e.code))?;
        Ok(entry_projection(&self.op, &result))
    }
}

fn entry_projection(op: &str, result: &Value) -> Value {
    let available = &result["metadata_available"];
    let more = &result["more"];
    match op {
        "overview" => json!([
            available,
            result["snapshot_nodes"],
            result["snapshot_edges"]
        ]),
        "catalog" => {
            let rows: Vec<_> = result["rows"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    let e = &row["entry"];
                    json!([
                        e["symbol"],
                        e["name"],
                        e["handler"],
                        e["kind"],
                        e["routes"],
                        row["omitted_classes"],
                        row["omitted_edges"]
                    ])
                })
                .collect();
            json!([available, more, result["total_rows"], rows])
        }
        "focus" => {
            let view = &result["focus"];
            if view.is_null() {
                return Value::Null;
            }
            let members: Vec<_> = view["members"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| json!([m["symbol"], m["depth"]]))
                .collect();
            json!([members, view["omitted_nodes"], view["omitted_edges"]])
        }
        _ => {
            let hits: Vec<_> = result["hits"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| {
                    let w = &h["witness"];
                    json!([
                        h["entry"]["symbol"],
                        w["symbols"],
                        w["certainty"],
                        w["truncated"]
                    ])
                })
                .collect();
            json!([available, more, result["complete"], hits])
        }
    }
}
