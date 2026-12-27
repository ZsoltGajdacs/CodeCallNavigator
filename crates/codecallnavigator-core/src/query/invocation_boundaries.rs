//! Stable, generation-bound access to call-derived class boundaries.
mod depth;
mod detection;
mod overview;
mod page;
mod relationships;
#[cfg(test)]
mod tests;

use super::{EntryPointEdge, Error, Result, operations::encode};
use crate::{
    graph::{Filter, GraphIndex},
    model::RelationshipClassification,
    search::ClassIdentity,
};
use page::PageLimits;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_BOUNDARY_CATALOG_PAGE: usize = 50;
pub const MAX_BOUNDARY_DETAIL_PAGE: usize = 200;
pub const MAX_BOUNDARY_DEPTH: u32 = 64;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InvocationBoundarySelection {
    Overview {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        depth: Option<u32>,
    },
    Catalog {
        offset: usize,
        limit: usize,
    },
    Detail {
        gateway: ClassIdentity,
        offset: usize,
        limit: usize,
    },
    Neighborhood {
        gateway: ClassIdentity,
        depth: u32,
        offset: usize,
        limit: usize,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryOverview {
    pub regions: Vec<InvocationBoundaryMembership>,
    pub snapshot_edges: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standalone: Option<InvocationBoundaryStandalone>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryStandalone {
    /// Eligible classes that are outside every detected region, including isolated classes.
    pub classes: Vec<ClassIdentity>,
    /// Additional relationships with both endpoints outside all detected regions.
    pub snapshot_edges: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryMembership {
    pub gateway: ClassIdentity,
    /// The gateway appears first, followed by every other member.
    pub members: Vec<ClassIdentity>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryCatalog {
    pub regions: Vec<InvocationBoundaryRegion>,
    pub total_regions: usize,
    pub more: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryDetail {
    pub region: Option<InvocationBoundaryRegion>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct InvocationBoundaryNeighborhood {
    pub region: Option<InvocationBoundaryRegion>,
    /// Region members within the requested depth, including the gateway.
    pub eligible_members: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryRegion {
    pub gateway: ClassIdentity,
    /// The gateway is repeated first on every page. Offsets count other members only.
    pub members: Vec<ClassIdentity>,
    pub edges: Vec<InvocationBoundaryEdge>,
    /// Filtered same-class counts for members on this page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub within_class_edges: Vec<InvocationBoundaryWithinClass>,
    pub total_members: usize,
    pub omitted_members: usize,
    pub omitted_edges: usize,
    pub more: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryEdge {
    pub from_class: ClassIdentity,
    pub to_class: ClassIdentity,
    pub relationship: EntryPointEdge,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InvocationBoundaryWithinClass {
    pub class: ClassIdentity,
    pub classification: RelationshipClassification,
    pub count: u64,
}

pub(super) fn execute(
    graph: &GraphIndex,
    selection: &InvocationBoundarySelection,
    filter: Option<&Filter>,
) -> Result<Value> {
    let legacy;
    let filter = match filter {
        Some(filter) => filter,
        None => {
            legacy = relationships::production_filter();
            &legacy
        }
    };
    match selection {
        InvocationBoundarySelection::Overview { depth } => {
            validate_depth(*depth)?;
            encode(&overview::select(graph, *depth, filter))
        }
        InvocationBoundarySelection::Catalog { offset, limit } => {
            validate_limit(*limit, MAX_BOUNDARY_CATALOG_PAGE)?;
            encode(&page::catalog(graph, filter, *offset, *limit))
        }
        InvocationBoundarySelection::Detail {
            gateway,
            offset,
            limit,
        } => {
            validate_limit(*limit, MAX_BOUNDARY_DETAIL_PAGE)?;
            let page = page::detail_page(
                graph,
                filter,
                gateway,
                PageLimits::detail(*offset, *limit, None),
            );
            encode(&InvocationBoundaryDetail {
                region: page.region,
            })
        }
        InvocationBoundarySelection::Neighborhood {
            gateway,
            depth,
            offset,
            limit,
        } => {
            validate_limit(*limit, MAX_BOUNDARY_DETAIL_PAGE)?;
            validate_depth(Some(*depth))?;
            encode(&page::detail_page(
                graph,
                filter,
                gateway,
                PageLimits::detail(*offset, *limit, Some(*depth)),
            ))
        }
    }
}

fn validate_depth(depth: Option<u32>) -> Result<()> {
    if depth.is_some_and(|depth| !(1..=MAX_BOUNDARY_DEPTH).contains(&depth)) {
        return Err(Error::new(
            "invalid_request",
            format!("Boundary depth must be 1..={MAX_BOUNDARY_DEPTH}"),
        ));
    }
    Ok(())
}

fn validate_limit(limit: usize, maximum: usize) -> Result<()> {
    if (1..=maximum).contains(&limit) {
        return Ok(());
    }
    Err(Error::new(
        "invalid_request",
        format!("Boundary pagination limit must be 1..={maximum}"),
    ))
}
