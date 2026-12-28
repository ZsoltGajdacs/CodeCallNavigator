//! Exercise the public invocation query and the legacy response reader.
use anyhow::Result;
use codecallnavigator_core::{
    graph::GraphIndex,
    model::{Edge, GraphData, Node},
    query::{
        self, InvocationBoundaryOverview, InvocationBoundaryRegion,
        InvocationBoundarySelection as Selection, Query,
    },
    search::ClassIdentity,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Deserialize)]
struct Fixture {
    op: String,
    ids: Vec<String>,
    links: Vec<(u32, u32)>,
    gateway: String,
    depth: u32,
    offset: usize,
    limit: usize,
}

impl Fixture {
    fn graph(&self) -> Result<GraphIndex> {
        let nodes = self
            .ids
            .iter()
            .map(|id| Node {
                id: id.clone(),
                container: id.clone(),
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
                evidence: vec![],
            })
            .collect();
        GraphIndex::new(Arc::new(GraphData {
            nodes,
            edges,
            ..GraphData::default()
        }))
    }

    fn selection(&self) -> Result<Selection> {
        let gateway = ClassIdentity {
            build: String::new(),
            project: String::new(),
            container: self.gateway.clone(),
        };
        let depth = self.depth;
        let offset = self.offset;
        let limit = self.limit;
        Ok(match self.op.as_str() {
            "overview" => Selection::Overview {
                depth: (depth != 0).then_some(depth),
            },
            "catalog" => Selection::Catalog { offset, limit },
            "detail" => Selection::Detail {
                gateway,
                offset,
                limit,
            },
            "neighborhood" => Selection::Neighborhood {
                gateway,
                depth,
                offset,
                limit,
            },
            _ => anyhow::bail!("unknown region operation"),
        })
    }
}

fn projection(region: InvocationBoundaryRegion) -> Value {
    let edges: Vec<_> = region
        .edges
        .iter()
        .map(|e| json!([e.from_class.container, e.to_class.container]))
        .collect();
    let within: Vec<_> = region
        .within_class_edges
        .iter()
        .map(|c| json!([c.class.container, c.count]))
        .collect();
    json!([
        region.gateway,
        region.members,
        edges,
        within,
        region.total_members,
        region.omitted_members,
        region.omitted_edges,
        region.more
    ])
}

pub(super) fn evaluate(input: &str) -> Result<Value> {
    let f: Fixture = serde_json::from_str(input)?;
    let q = Query::InvocationBoundaries {
        selection: f.selection()?,
        filter: None,
    };
    let value = query::execute(&f.graph()?, &q).map_err(|e| anyhow::anyhow!(e.code))?;
    match f.op.as_str() {
        "overview" => Ok(value),
        "catalog" => {
            let rows: Vec<InvocationBoundaryRegion> =
                serde_json::from_value(value["regions"].clone())?;
            Ok(json!([
                value["total_regions"],
                value["more"],
                rows.into_iter().map(projection).collect::<Vec<_>>()
            ]))
        }
        _ => {
            let row: Option<InvocationBoundaryRegion> =
                serde_json::from_value(value["region"].clone())?;
            Ok(json!([value["eligible_members"], row.map(projection)]))
        }
    }
}

pub(super) fn legacy(input: &str) -> Result<Value> {
    let v: InvocationBoundaryOverview = serde_json::from_str(input)?;
    Ok(json!([v.regions, v.snapshot_edges, v.standalone]))
}
