//! Generation-bound connection-view arguments for the installed CLI.
use super::{Filter, Query, options, text};
use crate::wire::MAX_TRAVERSAL_DEPTH;
use anyhow::{Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ViewArgs<S> {
    pub selection: S,
    pub filter: Option<Filter>,
    pub expected_generation: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EntrySelection {
    Overview {
        #[serde(skip_serializing_if = "Option::is_none")]
        depth: Option<u32>,
    },
    Catalog {
        offset: u32,
        limit: u32,
    },
    Focus {
        symbol: String,
        depth: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        witness: Vec<String>,
    },
    Search {
        text: String,
        offset: u32,
        limit: u32,
    },
}

pub(super) fn entry_points(args: ViewArgs<EntrySelection>) -> Result<Query> {
    match &args.selection {
        EntrySelection::Overview { depth } => validate_depth(*depth)?,
        EntrySelection::Catalog { limit, .. } => validate_limit(*limit, 200)?,
        EntrySelection::Focus {
            symbol,
            depth,
            witness,
        } => {
            text(symbol)?;
            validate_depth(Some(*depth))?;
            ensure!(
                witness.len() <= MAX_TRAVERSAL_DEPTH as usize + 1,
                "Entry-point witness is too long"
            );
            for symbol in witness {
                text(symbol)?;
            }
        }
        EntrySelection::Search { text, limit, .. } => {
            ensure!(
                text.len() <= 16 * 1024,
                "Entry-point search text is too long"
            );
            validate_limit(*limit, 200)?;
        }
    }
    view_query("entry_points", args)
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClassIdentity {
    build: String,
    project: String,
    container: String,
}

impl ClassIdentity {
    fn validate(&self) -> Result<()> {
        text(&self.build)?;
        text(&self.project)?;
        text(&self.container)
    }
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InvocationSelection {
    Overview {
        #[serde(skip_serializing_if = "Option::is_none")]
        depth: Option<u32>,
    },
    Catalog {
        offset: u32,
        limit: u32,
    },
    Detail {
        gateway: ClassIdentity,
        offset: u32,
        limit: u32,
    },
    Neighborhood {
        gateway: ClassIdentity,
        depth: u32,
        offset: u32,
        limit: u32,
    },
}

pub(super) fn invocation_boundaries(args: ViewArgs<InvocationSelection>) -> Result<Query> {
    match &args.selection {
        InvocationSelection::Overview { depth } => validate_depth(*depth)?,
        InvocationSelection::Catalog { limit, .. } => validate_limit(*limit, 50)?,
        InvocationSelection::Detail { gateway, limit, .. } => {
            gateway.validate()?;
            validate_limit(*limit, 200)?;
        }
        InvocationSelection::Neighborhood {
            gateway,
            depth,
            limit,
            ..
        } => {
            gateway.validate()?;
            validate_depth(Some(*depth))?;
            validate_limit(*limit, 200)?;
        }
    }
    view_query("invocation_boundaries", args)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureArgs {
    selection: ArchitectureSelection,
    mode: Option<ArchitectureMode>,
    filter: Option<Filter>,
    expected_generation: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ArchitectureSelection {
    Overview,
    Detail {
        group: String,
        offset: u32,
        limit: u32,
    },
    Evidence {
        offset: u32,
        limit: u32,
    },
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ArchitectureMode {
    Auto,
    Calls,
    Explicit { style: ArchitectureStyle },
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum ArchitectureStyle {
    BuildModules,
    Hexagonal,
    CleanOnion,
    Layered,
    VerticalSlice,
    BoundedContext,
    ModularMonolith,
    FunctionalCoreImperativeShell,
}

pub(super) fn architecture_boundaries(args: ArchitectureArgs) -> Result<Query> {
    match &args.selection {
        ArchitectureSelection::Overview => (),
        ArchitectureSelection::Detail { group, limit, .. } => {
            text(group)?;
            validate_limit(*limit, 200)?;
        }
        ArchitectureSelection::Evidence { limit, .. } => validate_limit(*limit, 200)?,
    }
    let mut query = view_query(
        "architecture_boundaries",
        ViewArgs {
            selection: args.selection,
            filter: args.filter,
            expected_generation: args.expected_generation,
        },
    )?;
    if let Some(mode) = args.mode {
        query.query["mode"] = serde_json::to_value(mode)?;
    }
    Ok(query)
}

fn view_query(kind: &str, args: ViewArgs<impl Serialize>) -> Result<Query> {
    let mut query = json!({"kind":kind,"selection":args.selection});
    options(&mut query, args.filter, None)?;
    Query::new(query, Some(args.expected_generation))
}

fn validate_depth(depth: Option<u32>) -> Result<()> {
    ensure!(
        depth.is_none_or(|depth| (1..=MAX_TRAVERSAL_DEPTH).contains(&depth)),
        "Depth must be 1..={MAX_TRAVERSAL_DEPTH}"
    );
    Ok(())
}

fn validate_limit(limit: u32, maximum: u32) -> Result<()> {
    ensure!(
        (1..=maximum).contains(&limit),
        "Page limit must be 1..={maximum}"
    );
    Ok(())
}
