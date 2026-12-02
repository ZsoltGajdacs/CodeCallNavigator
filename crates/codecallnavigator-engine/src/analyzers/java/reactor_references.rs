//! Publish compiler-bound Reactor stage references without creating invocation edges.
use crate::{
    flow::{
        CallSite, ExecutionTiming, FlowInventory, InvocationDispatch, SourceSpan, visit_calls_mut,
    },
    model::{Edge, GraphData, RelationshipEvidence, SourceSite},
};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const RULE: &str = "java.javac.reactor-method-reference";

type Sites = BTreeMap<(u32, u32, &'static str), BTreeSet<SourceSpan>>;

pub(super) fn attach(graph: &mut GraphData, inventory: &mut FlowInventory) -> Result<()> {
    let indices = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| Ok((node.id.as_str(), u32::try_from(index)?)))
        .collect::<Result<HashMap<_, _>>>()?;
    let mut references = Sites::new();
    for function in &mut inventory.functions {
        if let Some(&from) = indices.get(function.symbol.as_str()) {
            visit_calls_mut(function, &mut |call| {
                collect_sites(&mut references, from, call, &indices);
            });
        }
    }
    publish(graph, references)
}

fn collect_sites(references: &mut Sites, from: u32, call: &CallSite, indices: &HashMap<&str, u32>) {
    let certainty = match (call.invocation.timing, call.invocation.dispatch) {
        (ExecutionTiming::Deferred, InvocationDispatch::Direct) => "direct",
        (ExecutionTiming::Deferred, InvocationDispatch::Virtual) => "dispatch",
        _ => return,
    };
    for target in &call.targets {
        if target.certainty == "reference"
            && let Some(&to) = indices.get(target.symbol.as_str())
        {
            references
                .entry((from, to, certainty))
                .or_default()
                .insert(call.span);
        }
    }
}

fn publish(graph: &mut GraphData, references: Sites) -> Result<()> {
    let sources: HashMap<_, _> = graph
        .architecture
        .iter()
        .flat_map(|facts| &facts.files)
        .map(|file| (file.file.as_str(), file.content.as_str()))
        .collect();
    let mut edges = Vec::new();
    for ((from, to, certainty), sites) in references {
        let file = &graph.nodes[from as usize].file;
        let source = sources.get(file.as_str()).copied();
        let count = u32::try_from(sites.len())?;
        edges.push(Edge {
            from,
            to,
            kind: "reference".into(),
            certainty: certainty.into(),
            count,
            provenance: RULE.into(),
            evidence: sites
                .into_iter()
                .filter_map(|span| source_evidence(file, source, span))
                .collect(),
        });
    }
    // Bytecode edges aggregate occurrences without source spans. A compiler
    // reference cannot establish which occurrence belongs to the same site.
    graph.edges.extend(edges);
    Ok(())
}

fn source_evidence(
    file: &str,
    source: Option<&str>,
    span: SourceSpan,
) -> Option<RelationshipEvidence> {
    let prefix = source?.get(..span.start)?;
    let line = u32::try_from(prefix.bytes().filter(|byte| *byte == b'\n').count() + 1).ok()?;
    Some(RelationshipEvidence {
        rule: RULE.into(),
        version: 1,
        invocation: SourceSite {
            file: file.into(),
            line,
            column: None,
            span: Some(span),
        },
        registration: None,
        supporting_symbols: Vec::new(),
        channel: None,
        qualifiers: BTreeMap::new(),
        semantics: "deferred".into(),
    })
}
