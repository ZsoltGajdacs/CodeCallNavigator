//! Exercise the same architecture evaluation used by saved-generation queries.
use anyhow::Result;
use codecallnavigator_core::{
    architecture::style::{self, Mode},
    graph::GraphIndex,
    model::{Edge, GraphData, Node, Visibility},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Deserialize)]
struct Fixture {
    mode: String,
    classes: Vec<String>,
    links: Vec<(u32, u32)>,
    possible: bool,
    split: bool,
    sources: usize,
    language: String,
}

impl Fixture {
    fn graph(&self) -> Result<GraphIndex> {
        let nodes = self
            .classes
            .iter()
            .enumerate()
            .map(|(i, name)| Node {
                id: name.clone(),
                label: name.clone(),
                language: self.language.clone(),
                container: name.clone(),
                build: if self.split && i % 2 == 1 {
                    "alt"
                } else {
                    "shop"
                }
                .into(),
                project: "orders".into(),
                file: format!("{name}.java"),
                namespace: name.rsplit_once('.').map_or("", |x| x.0).into(),
                visibility: Some(Visibility::Public),
                container_visibility: Some(Visibility::Public),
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
                certainty: if self.possible { "possible" } else { "direct" }.into(),
                provenance: "compiler".into(),
                evidence: vec![],
            })
            .collect();
        GraphIndex::new(Arc::new(GraphData {
            nodes,
            edges,
            ..GraphData::default()
        }))
    }
}

pub(super) fn evaluate(input: &str) -> Result<Value> {
    let f: Fixture = serde_json::from_str(input)?;
    let mode = match f.mode.as_str() {
        "auto" => Mode::Auto,
        "calls" => Mode::Calls,
        name => Mode::Explicit {
            style: serde_json::from_value(json!(name))?,
        },
    };
    let report = style::evaluate(&f.graph()?, mode, Some(f.sources));
    let candidates: Vec<_> = report
        .candidates
        .iter()
        .map(|c| {
            json!([
                c.style,
                c.score,
                c.supporting,
                c.conflicting,
                c.unclassified,
                c.distinguishing_evidence,
                c.auto_assessment.as_ref().map(|a| json!([
                    a.signature_complete,
                    a.covered_entries,
                    a.total_entries,
                    a.violations,
                    a.missing
                ]))
            ])
        })
        .collect();
    let groups: Vec<_> = report
        .groups
        .iter()
        .map(|g| json!([g.id, g.label, g.members, g.entries]))
        .collect();
    let evidence: Vec<_> = report
        .evidence
        .iter()
        .map(|e| json!([e.from, e.to, e.assessment, e.reason]))
        .collect();
    Ok(json!([
        report.selected,
        candidates,
        groups,
        evidence,
        report.gaps,
        report.message,
        report.auto_available
    ]))
}
