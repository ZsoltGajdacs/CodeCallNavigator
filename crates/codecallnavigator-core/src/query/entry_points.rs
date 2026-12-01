//! Entry-point query types and dispatch. Graph access is bound to a saved generation.
mod catalog;
mod focus;
mod overview;
mod search;
#[cfg(test)]
mod tests;

use super::{Error, Result};
pub use crate::entry_points::EntryPointReachability;
use crate::{
    graph::{Filter, GraphIndex},
    model::{RelationshipClassification, RelationshipEvidence},
    search::ClassIdentity,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_ENTRY_POINT_PAGE: usize = 200;
pub const MAX_ENTRY_POINT_DEPTH: u32 = 64;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EntryPointSelection {
    Overview {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        depth: Option<u32>,
    },
    Catalog {
        offset: usize,
        limit: usize,
    },
    Focus {
        symbol: String,
        depth: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        witness: Vec<String>,
    },
    Search {
        text: String,
        offset: usize,
        limit: usize,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointOverview {
    pub metadata_available: bool,
    pub entries: Vec<EntryPointDescriptor>,
    pub snapshot_nodes: Vec<u32>,
    pub snapshot_edges: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointCatalog {
    pub metadata_available: bool,
    pub rows: Vec<EntryPointRow>,
    pub total_rows: usize,
    pub more: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointRow {
    pub entry: EntryPointDescriptor,
    pub classes: Vec<EntryPointClass>,
    pub omitted_classes: usize,
    pub omitted_edges: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointDescriptor {
    pub symbol: String,
    pub name: String,
    pub handler: String,
    pub kind: EntryPointKind,
    pub routes: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryPointKind {
    ApplicationStart,
    Http,
    Framework,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointClass {
    pub identity: ClassIdentity,
    pub edges: Vec<EntryPointEdge>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointFocusResult {
    pub focus: Option<EntryPointFocus>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointFocus {
    pub entry: EntryPointDescriptor,
    pub members: Vec<EntryPointMember>,
    pub edges: Vec<EntryPointEdge>,
    pub omitted_nodes: usize,
    pub omitted_edges: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointMember {
    pub symbol: String,
    pub depth: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointSearch {
    pub metadata_available: bool,
    pub hits: Vec<EntryPointSearchHit>,
    pub more: bool,
    pub complete: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointSearchHit {
    pub entry: EntryPointDescriptor,
    pub witness: Option<EntryPointWitness>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointWitness {
    pub class: ClassIdentity,
    pub symbols: Vec<String>,
    pub certainty: EntryPointReachability,
    pub truncated: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EntryPointEdge {
    pub from: String,
    pub to: String,
    pub classification: RelationshipClassification,
    pub kind: String,
    pub certainty: String,
    pub provenance: String,
    pub count: u32,
    pub evidence: Vec<RelationshipEvidence>,
}

impl EntryPointEdge {
    pub(super) fn from_graph(graph: &GraphIndex, index: u32) -> Self {
        let edge = &graph.data.edges[index as usize];
        Self {
            from: graph.data.nodes[edge.from as usize].id.clone(),
            to: graph.data.nodes[edge.to as usize].id.clone(),
            classification: graph.classification(index),
            kind: edge.kind.clone(),
            certainty: edge.certainty.clone(),
            provenance: edge.provenance.clone(),
            count: edge.count,
            evidence: edge.evidence.clone(),
        }
    }
}

pub(super) fn execute(
    graph: &GraphIndex,
    selection: &EntryPointSelection,
    filter: &Filter,
) -> Result<Value> {
    selection.validate()?;
    let catalog = catalog::Catalog::new(graph);
    match selection {
        EntryPointSelection::Overview { depth } => {
            super::operations::encode(&overview::select(graph, &catalog, filter, *depth))
        }
        EntryPointSelection::Catalog { offset, limit } => {
            super::operations::encode(&catalog.page(*offset, *limit, filter))
        }
        EntryPointSelection::Focus {
            symbol,
            depth,
            witness,
        } => {
            let focus = focus::neighborhood(
                graph,
                &catalog,
                focus::Request {
                    symbol,
                    depth: *depth,
                    witness,
                    filter,
                },
            );
            super::operations::encode(&EntryPointFocusResult { focus })
        }
        EntryPointSelection::Search {
            text,
            offset,
            limit,
        } => super::operations::encode(&search::page(
            graph,
            &catalog,
            search::Request {
                text,
                offset: *offset,
                limit: *limit,
                filter,
            },
        )),
    }
}

impl EntryPointSelection {
    fn validate(&self) -> Result<()> {
        let page_limits = 1..=MAX_ENTRY_POINT_PAGE;
        let error = match self {
            Self::Catalog { limit, .. } | Self::Search { limit, .. }
                if !page_limits.contains(limit) =>
            {
                "Entry-point page limit is out of range"
            }
            Self::Search { text, .. } if text.len() > 16 * 1024 => {
                "Entry-point search text is too long"
            }
            Self::Focus { depth, .. } | Self::Overview { depth: Some(depth) }
                if !(1..=MAX_ENTRY_POINT_DEPTH).contains(depth) =>
            {
                "Entry-point depth must be 1..=64"
            }
            Self::Focus { witness, .. } if witness.len() > MAX_ENTRY_POINT_DEPTH as usize + 1 => {
                "Entry-point witness is too long"
            }
            _ => return Ok(()),
        };
        Err(Error::new("invalid_request", error))
    }
}
