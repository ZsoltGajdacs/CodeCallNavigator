//! Feed compiler-shaped route facts to the real Rust resolver twice to test regeneration.
use anyhow::Result;
use codecallnavigator_core::{
    boundary::{self, BoundaryInventory, BoundaryUse, Configuration, RouteFact},
    model::{GraphData, Node, SourceSite},
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture {
    kind: String,
    framework: String,
    path: String,
    templates: Vec<Option<String>>,
    method: Option<String>,
    mapped: bool,
}

fn site(line: u32) -> SourceSite {
    SourceSite {
        file: "fixture".into(),
        line,
        column: None,
        span: None,
    }
}

impl Fixture {
    fn inventory(&self) -> BoundaryInventory {
        let routes = self
            .templates
            .iter()
            .enumerate()
            .map(|(i, path)| RouteFact {
                symbol: Some(format!("r{i}")),
                build: if self.mapped { "api" } else { "web" }.into(),
                application: "app".into(),
                framework: self.framework.clone(),
                kind: self.kind.clone(),
                path: path.clone(),
                methods: vec!["GET".into()],
                site: site(i as u32 + 2),
                restrictions: vec![],
                order: Some(0),
            })
            .collect();
        let usage = BoundaryUse {
            symbol: "caller".into(),
            build: "web".into(),
            application: "app".into(),
            kind: self.kind.clone(),
            path: self.path.clone(),
            method: self.method.clone(),
            site: site(1),
            rule: "fetch".into(),
            flow: false,
        };
        BoundaryInventory {
            version: 1,
            routes,
            uses: vec![usage],
        }
    }
}

pub(super) fn evaluate(input: &str) -> Result<Value> {
    let f: Fixture = serde_json::from_str(input)?;
    let mut nodes = vec![Node {
        id: "caller".into(),
        ..Node::default()
    }];
    nodes.extend((0..f.templates.len()).map(|i| Node {
        id: format!("r{i}"),
        ..Node::default()
    }));
    let mut graph = GraphData {
        nodes,
        boundaries: Some(f.inventory()),
        ..GraphData::default()
    };
    let config = if f.mapped {
        serde_json::from_value(json!({"version":1,"http":[{"client":"web","servers":["api"]}]}))?
    } else {
        Configuration::default()
    };
    for _ in 0..2 {
        boundary::resolve(&mut graph, &config)?;
    }
    let links: Vec<_> = graph
        .edges
        .iter()
        .map(|e| {
            let fact = &e.evidence[0];
            json!([
                e.from,
                e.to,
                e.kind,
                e.certainty,
                e.provenance,
                e.count,
                fact.channel,
                fact.supporting_symbols,
                fact.qualifiers
            ])
        })
        .collect();
    Ok(json!([links, graph.diagnostics]))
}
