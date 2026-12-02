//! Argument types validate wire shape and bounds, never graph meaning.
pub mod scope;
pub mod views;
use crate::wire::{MAX_TRAVERSAL_DEPTH, validate_generation};
use anyhow::{Result, bail, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GraphArgs {
    pub expected_generation: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompareArgs {
    pub base: String,
    #[serde(default = "comparison_head")]
    pub head: String,
    pub base_snapshot: Option<String>,
    pub head_snapshot: Option<String>,
    #[serde(default)]
    pub offset: u32,
    #[serde(default = "comparison_limit")]
    #[schemars(range(min = 1, max = 500))]
    pub limit: u32,
    pub expected_comparison: Option<String>,
    pub expected_generation: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlowComparisonArgs {
    pub base: String,
    #[serde(default = "comparison_head")]
    pub head: String,
    pub base_snapshot: Option<String>,
    pub head_snapshot: Option<String>,
    pub expected_comparison: Option<String>,
    pub selection: FlowComparisonSelection,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompareChangesArgs {
    pub base: String,
    #[serde(default = "comparison_head")]
    pub head: String,
    pub base_snapshot: Option<String>,
    pub head_snapshot: Option<String>,
    pub expected_comparison: Option<String>,
    pub expected_generation: Option<String>,
    pub selection: CompareChangesSelection,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompareSourceChangesArgs {
    pub base: String,
    #[serde(default = "comparison_head")]
    pub head: String,
    pub base_snapshot: Option<String>,
    pub head_snapshot: Option<String>,
    pub expected_comparison: Option<String>,
    pub selection: CompareChangesSelection,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClassFlowComparisonArgs {
    pub base: String,
    #[serde(default = "comparison_head")]
    pub head: String,
    pub base_snapshot: Option<String>,
    pub head_snapshot: Option<String>,
    pub expected_comparison: String,
    pub expected_generation: Option<String>,
    pub id: String,
    /// Caller and callee hops from the class. Defaults to one.
    #[schemars(range(min = 1, max = 64))]
    pub depth: Option<u32>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CompareChangesSelection {
    List {
        #[serde(default)]
        offset: u32,
        #[serde(default = "comparison_limit")]
        #[schemars(range(min = 1, max = 500))]
        limit: u32,
    },
    SourceDiff {
        id: String,
    },
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImpactPreviewArgs {
    pub base: String,
    #[serde(default = "comparison_head")]
    pub head: String,
    pub base_snapshot: Option<String>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FlowComparisonSelection {
    Catalog {
        #[serde(default)]
        text: String,
        #[serde(default)]
        offset: u32,
        #[serde(default = "flow_catalog_limit")]
        #[schemars(range(min = 1, max = 500))]
        limit: u32,
    },
    Detail {
        symbol: String,
        head_symbol: Option<String>,
    },
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotStatusArgs {
    pub revision: String,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrepareSnapshotArgs {
    pub revision: String,
    /// Project-relative build paths at the requested revision. Empty uses CLI defaults.
    #[serde(default)]
    pub targets: Vec<String>,
    pub cargo: Option<CargoArgs>,
}
impl PrepareSnapshotArgs {
    pub fn validate(&self) -> Result<()> {
        text(&self.revision)?;
        ensure!(self.targets.len() <= 1000, "Too many snapshot build paths");
        for target in &self.targets {
            text(target)?;
            ensure!(
                !target.contains('\0')
                    && std::path::Path::new(target)
                        .components()
                        .all(|part| matches!(
                            part,
                            std::path::Component::Normal(_) | std::path::Component::CurDir
                        )),
                "Snapshot build paths must be project-relative"
            );
        }
        validate_cargo(self.cargo.as_ref())
    }
}
fn comparison_head() -> String {
    "WORKTREE".into()
}
fn comparison_limit() -> u32 {
    100
}
fn flow_catalog_limit() -> u32 {
    50
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchArgs {
    pub text: String,
    #[serde(default)]
    pub category: Category,
    #[serde(default)]
    pub offset: u32,
    #[serde(default = "search_limit")]
    #[schemars(range(min = 1, max = 200))]
    pub limit: u32,
    pub expected_generation: Option<String>,
}
#[derive(Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    #[default]
    All,
    Classes,
    Methods,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SymbolArgs {
    pub symbol: String,
    pub expected_generation: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceArgs {
    pub symbol: String,
    #[serde(default)]
    pub origin: Origin,
    pub expected_generation: Option<String>,
}
#[derive(Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    #[default]
    Analyzed,
    Live,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DirectoryArgs {
    pub path: String,
    #[serde(default)]
    pub offset: u32,
    #[serde(default = "directory_limit")]
    #[schemars(range(min = 1, max = 1000))]
    pub limit: u32,
    pub expected_generation: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SectionArgs {
    pub selection: Selection,
    pub filter: Option<Filter>,
    pub limits: Option<Limits>,
    pub expected_generation: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NeighborArgs {
    pub symbol: String,
    pub filter: Option<Filter>,
    pub limits: Option<Limits>,
    pub expected_generation: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RefreshArgs {
    /// Omit to use exactly the CLI's default_selection identities.
    pub targets: Option<Vec<BuildIdentity>>,
    pub cargo: Option<CargoArgs>,
}
impl RefreshArgs {
    pub fn validate(&self) -> Result<()> {
        validate_cargo(self.cargo.as_ref())
    }
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CargoArgs {
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub no_default_features: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_triple: Option<String>,
}
fn validate_cargo(cargo: Option<&CargoArgs>) -> Result<()> {
    if let Some(cargo) = cargo {
        ensure!(cargo.features.len() <= 1000, "Too many Cargo features");
        for value in cargo.features.iter().chain(&cargo.target_triple) {
            text(value)?;
            ensure!(!value.contains('\0'), "Cargo settings cannot contain NUL");
        }
    }
    Ok(())
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildIdentity {
    pub path: String,
    pub kind: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Selection {
    Overview,
    EntryPoints {
        direction: Direction,
        #[schemars(range(max = 64))]
        depth: u32,
    },
    Neighborhood {
        symbols: Vec<String>,
        direction: Direction,
        #[schemars(range(max = 64))]
        depth: u32,
    },
    Path {
        from: String,
        to: String,
    },
    File {
        file: String,
    },
    Class {
        build: String,
        project: String,
        container: String,
    },
}
#[derive(Deserialize, Serialize, JsonSchema)]
pub enum Direction {
    Incoming,
    Outgoing,
    Both,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    pub version: u32,
    #[serde(default)]
    pub include_tests: bool,
    #[serde(default)]
    pub include_generated: bool,
    #[serde(default)]
    pub include_unavailable: bool,
    pub relationship_kinds: Vec<Relationship>,
    pub target_resolutions: Vec<Resolution>,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Relationship {
    Call,
    FunctionReference,
    FrameworkLifecycle,
    HttpNavigation,
    Other,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Direct,
    VirtualDispatch,
    Possible,
    Other,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[schemars(range(min = 1, max = 1500))]
    pub nodes: u32,
    #[schemars(range(min = 1, max = 6000))]
    pub edges: u32,
}
fn search_limit() -> u32 {
    50
}
fn directory_limit() -> u32 {
    1000
}

pub struct Query {
    pub query: Value,
    pub generation: Option<String>,
}
impl Query {
    fn new(query: Value, generation: Option<String>) -> Result<Self> {
        validate_generation(generation.as_deref())?;
        Ok(Self { query, generation })
    }
}

pub fn parse(name: &str, value: Value) -> Result<Query> {
    match name {
        "compare_graphs" => comparison(serde_json::from_value(value)?),
        "compare_changes" => {
            comparison_changes("comparison_changes", serde_json::from_value(value)?)
        }
        "compare_source_changes" => compare_source_changes(serde_json::from_value(value)?),
        "compare_class_flows" => class_flow_comparison(serde_json::from_value(value)?),
        "compare_function_flows" => flow_comparison(serde_json::from_value(value)?),
        "preview_graph_impact" => impact_preview(serde_json::from_value(value)?),
        "graph_snapshot_status" => {
            let args: SnapshotStatusArgs = serde_json::from_value(value)?;
            text(&args.revision)?;
            Query::new(
                json!({"kind":"snapshot_status","revision":args.revision}),
                None,
            )
        }
        "graph_status" | "graph_freshness" => {
            let args: GraphArgs = serde_json::from_value(value)?;
            let query = if name == "graph_freshness" {
                json!({"kind":"freshness","observation_version":1})
            } else {
                json!({"kind":"status"})
            };
            Query::new(query, args.expected_generation)
        }
        "find_symbols" => search(serde_json::from_value(value)?),
        "symbol_details" | "function_flow" => {
            let args: SymbolArgs = serde_json::from_value(value)?;
            text(&args.symbol)?;
            let kind = if name == "symbol_details" {
                "symbol"
            } else {
                "flow"
            };
            Query::new(
                json!({"kind":kind,"symbol":args.symbol}),
                args.expected_generation,
            )
        }
        "symbol_source" => {
            let args: SourceArgs = serde_json::from_value(value)?;
            text(&args.symbol)?;
            Query::new(
                json!({"kind":"source","symbol":args.symbol,"origin":args.origin}),
                args.expected_generation,
            )
        }
        "explore_directory" => directory(serde_json::from_value(value)?),
        "graph_section" => section(serde_json::from_value(value)?),
        "neighbors" => neighbors(serde_json::from_value(value)?),
        "entry_points" => views::entry_points(serde_json::from_value(value)?),
        "invocation_boundaries" => views::invocation_boundaries(serde_json::from_value(value)?),
        "architecture_boundaries" => views::architecture_boundaries(serde_json::from_value(value)?),
        _ => bail!("Unknown graph tool: {name}"),
    }
}
fn impact_preview(args: ImpactPreviewArgs) -> Result<Query> {
    text(&args.base)?;
    text(&args.head)?;
    ensure!(
        args.base != "WORKTREE",
        "Impact preview base must name a commit"
    );
    let mut query = json!({"kind":"impact_preview","base":args.base,"head":args.head});
    snapshot_selectors(&mut query, args.base_snapshot, None)?;
    Query::new(query, None)
}
fn comparison(args: CompareArgs) -> Result<Query> {
    text(&args.base)?;
    text(&args.head)?;
    ensure!(
        (1..=500).contains(&args.limit),
        "Comparison limit must be 1..500"
    );
    ensure!(
        args.offset == 0 || args.expected_comparison.is_some(),
        "Paged comparisons require expected_comparison"
    );
    validate_generation(args.expected_comparison.as_deref())?;
    let mut query = json!({"kind":"compare","base":args.base,"head":args.head,"offset":args.offset,"limit":args.limit,"expected_comparison":args.expected_comparison});
    snapshot_selectors(&mut query, args.base_snapshot, args.head_snapshot)?;
    Query::new(query, args.expected_generation)
}
fn compare_source_changes(args: CompareSourceChangesArgs) -> Result<Query> {
    ensure!(
        args.head != "WORKTREE" || args.head_snapshot.is_none(),
        "A Worktree comparison cannot select a head snapshot"
    );
    comparison_changes(
        "git_comparison_changes",
        CompareChangesArgs {
            base: args.base,
            head: args.head,
            base_snapshot: args.base_snapshot,
            head_snapshot: args.head_snapshot,
            expected_comparison: args.expected_comparison,
            expected_generation: None,
            selection: args.selection,
        },
    )
}

fn comparison_changes(kind: &str, args: CompareChangesArgs) -> Result<Query> {
    text(&args.base)?;
    text(&args.head)?;
    ensure!(
        args.base != "WORKTREE",
        "Comparison base must name a commit"
    );
    validate_generation(args.expected_comparison.as_deref())?;
    let follow_up = match &args.selection {
        CompareChangesSelection::List { offset, limit } => {
            ensure!((1..=500).contains(limit), "Comparison limit must be 1..500");
            *offset > 0
        }
        CompareChangesSelection::SourceDiff { id } => {
            flow_symbol(id)?;
            true
        }
    };
    ensure!(
        !follow_up || args.expected_comparison.is_some(),
        "Comparison follow-ups require expected_comparison"
    );
    let mut query = json!({
        "kind": kind, "base": args.base, "head": args.head,
        "expected_comparison": args.expected_comparison, "selection": args.selection
    });
    snapshot_selectors(&mut query, args.base_snapshot, args.head_snapshot)?;
    Query::new(query, args.expected_generation)
}
fn flow_comparison(args: FlowComparisonArgs) -> Result<Query> {
    text(&args.base)?;
    text(&args.head)?;
    validate_generation(args.expected_comparison.as_deref())?;
    match &args.selection {
        FlowComparisonSelection::Catalog {
            text,
            offset,
            limit,
        } => {
            ensure!(text.len() <= 1024, "Flow catalog text exceeds 1024 bytes");
            ensure!(
                (1..=500).contains(limit),
                "Flow catalog limit must be 1..500"
            );
            ensure!(
                *offset == 0 || args.expected_comparison.is_some(),
                "Paged flow catalogs require expected_comparison"
            );
        }
        FlowComparisonSelection::Detail {
            symbol,
            head_symbol,
        } => {
            flow_symbol(symbol)?;
            if let Some(symbol) = head_symbol {
                flow_symbol(symbol)?;
            }
        }
    }
    let mut query = json!({"kind":"flow_comparison","base":args.base,"head":args.head,"expected_comparison":args.expected_comparison,"selection":args.selection});
    snapshot_selectors(&mut query, args.base_snapshot, args.head_snapshot)?;
    Query::new(query, None)
}
fn class_flow_comparison(args: ClassFlowComparisonArgs) -> Result<Query> {
    text(&args.base)?;
    text(&args.head)?;
    ensure!(
        args.base != "WORKTREE",
        "Comparison base must name a commit"
    );
    validate_generation(Some(&args.expected_comparison))?;
    flow_symbol(&args.id)?;
    let mut query = json!({
        "kind": "class_flow_comparison", "base": args.base, "head": args.head,
        "expected_comparison": args.expected_comparison, "id": args.id
    });
    if let Some(depth) = args.depth {
        ensure!(
            (1..=MAX_TRAVERSAL_DEPTH).contains(&depth),
            "Class depth must be between 1 and {MAX_TRAVERSAL_DEPTH}"
        );
        if depth > 1 {
            query["depth"] = json!(depth);
        }
    }
    snapshot_selectors(&mut query, args.base_snapshot, args.head_snapshot)?;
    Query::new(query, args.expected_generation)
}
fn flow_symbol(symbol: &str) -> Result<()> {
    text(symbol)?;
    ensure!(!symbol.contains(['\0', '\n', '\r']), "Invalid flow symbol");
    Ok(())
}
fn snapshot_selectors(query: &mut Value, base: Option<String>, head: Option<String>) -> Result<()> {
    for (field, selector) in [("base_snapshot", base), ("head_snapshot", head)] {
        if let Some(selector) = selector {
            ensure!(crate::wire::generation(&selector), "Invalid {field} digest");
            query[field] = json!(selector);
        }
    }
    Ok(())
}
fn search(args: SearchArgs) -> Result<Query> {
    ensure!(args.text.len() <= 16384, "Search text exceeds 16 KiB");
    ensure!(
        (1..=200).contains(&args.limit),
        "Search limit must be 1..200"
    );
    Query::new(
        json!({"kind":"search","text":args.text,"category":args.category,"offset":args.offset,"limit":args.limit}),
        args.expected_generation,
    )
}
fn directory(args: DirectoryArgs) -> Result<Query> {
    text(&args.path)?;
    ensure!(
        (1..=1000).contains(&args.limit),
        "Directory limit must be 1..1000"
    );
    Query::new(
        json!({"kind":"explorer","path":args.path,"offset":args.offset,"limit":args.limit}),
        args.expected_generation,
    )
}
fn section(args: SectionArgs) -> Result<Query> {
    validate_selection(&args.selection)?;
    let mut query = json!({"kind":"selection","selection":args.selection});
    options(&mut query, args.filter, args.limits)?;
    Query::new(query, args.expected_generation)
}
fn neighbors(args: NeighborArgs) -> Result<Query> {
    text(&args.symbol)?;
    let mut query = json!({"kind":"neighbors","symbol":args.symbol});
    options(&mut query, args.filter, args.limits)?;
    Query::new(query, args.expected_generation)
}
fn options(query: &mut Value, filter: Option<Filter>, limits: Option<Limits>) -> Result<()> {
    if let Some(filter) = filter {
        ensure!(filter.version == 2, "Explicit filters require version 2");
        query["filter"] = serde_json::to_value(filter)?;
    }
    if let Some(limits) = limits {
        ensure!(
            (1..=1500).contains(&limits.nodes) && (1..=6000).contains(&limits.edges),
            "Graph limits exceed CLI bounds"
        );
        query["limits"] = serde_json::to_value(limits)?;
    }
    Ok(())
}
fn text(value: &str) -> Result<()> {
    ensure!(
        !value.trim().is_empty() && value.len() <= 16384,
        "Identity/path must contain 1..16384 bytes"
    );
    Ok(())
}
fn validate_selection(selection: &Selection) -> Result<()> {
    match selection {
        Selection::Overview => Ok(()),
        Selection::EntryPoints { depth, .. } => depth_limit(*depth),
        Selection::Neighborhood { symbols, depth, .. } => {
            ensure!(
                !symbols.is_empty() && symbols.len() <= 1500,
                "Neighborhood requires 1..1500 symbols"
            );
            for symbol in symbols {
                text(symbol)?;
            }
            depth_limit(*depth)
        }
        Selection::Path { from, to } => {
            text(from)?;
            text(to)
        }
        Selection::File { file } => text(file),
        Selection::Class {
            build,
            project,
            container,
        } => {
            text(build)?;
            text(project)?;
            text(container)
        }
    }
}
fn depth_limit(depth: u32) -> Result<()> {
    ensure!(
        depth <= MAX_TRAVERSAL_DEPTH,
        "Traversal depth exceeds {MAX_TRAVERSAL_DEPTH}"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn class_comparison_omits_default_depth_and_validates_requested_depth() {
        let mut request =
            json!({"base":"HEAD","id":"class-A","expected_comparison":"a".repeat(64)});
        assert!(
            parse("compare_class_flows", request.clone())
                .unwrap()
                .query
                .get("depth")
                .is_none()
        );
        request["depth"] = json!(1);
        assert!(
            parse("compare_class_flows", request.clone())
                .unwrap()
                .query
                .get("depth")
                .is_none()
        );
        for depth in [2, 64] {
            request["depth"] = json!(depth);
            assert_eq!(
                parse("compare_class_flows", request.clone()).unwrap().query["depth"],
                depth
            );
        }
        for depth in [0, 65] {
            request["depth"] = json!(depth);
            assert!(parse("compare_class_flows", request.clone()).is_err());
        }
    }
    #[test]
    fn rejects_unknown_fields_bad_generations_limits_and_legacy_filters() {
        for (tool, value) in [
            ("graph_status", json!({"project":"override"})),
            (
                "symbol_details",
                json!({"symbol":"s","expected_generation":"bad"}),
            ),
            ("find_symbols", json!({"text":"x","limit":201})),
            (
                "compare_source_changes",
                json!({"base":"HEAD","selection":{"kind":"list"},"expected_generation":"a".repeat(64)}),
            ),
            (
                "compare_source_changes",
                json!({"base":"HEAD","selection":{"kind":"list"},"head_snapshot":"a".repeat(64)}),
            ),
            (
                "compare_source_changes",
                json!({"base":"HEAD","selection":{"kind":"source_diff","id":"file"}}),
            ),
            (
                "graph_section",
                json!({"selection":{"kind":"overview"},"filter":{"version":1,"relationship_kinds":[],"target_resolutions":[]}}),
            ),
            (
                "graph_section",
                json!({"selection":{"kind":"overview"},"limits":{"nodes":1501,"edges":1}}),
            ),
            ("entry_points", json!({"selection":{"kind":"overview"}})),
            (
                "invocation_boundaries",
                json!({"expected_generation":"a".repeat(64),"selection":{"kind":"catalog","offset":0,"limit":51}}),
            ),
            (
                "architecture_boundaries",
                json!({"expected_generation":"a".repeat(64),"selection":{"kind":"overview"},"mode":{"kind":"explicit","style":"unknown"}}),
            ),
        ] {
            assert!(parse(tool, value).is_err());
        }
    }
    #[test]
    fn independent_relationship_arrays_and_generation_are_forwarded() {
        let generation = "a".repeat(64);
        let request = parse("neighbors",json!({"symbol":"s","expected_generation":generation,"filter":{"version":2,"relationship_kinds":[],"target_resolutions":["possible"]}})).unwrap();
        assert_eq!(request.query["filter"]["relationship_kinds"], json!([]));
        assert_eq!(request.generation.as_deref(), Some(generation.as_str()));
        let request = parse(
            "architecture_boundaries",
            json!({"expected_generation":generation,"selection":{"kind":"evidence","offset":4,"limit":8},"mode":{"kind":"explicit","style":"functional_core_imperative_shell"}}),
        ).unwrap();
        assert_eq!(request.generation.as_deref(), Some(generation.as_str()));
        assert_eq!(request.query["kind"], "architecture_boundaries");
        assert_eq!(
            request.query["mode"]["style"],
            "functional_core_imperative_shell"
        );
        assert_eq!(request.query["selection"]["offset"], 4);
    }
}
