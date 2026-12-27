//! Bounded presentation of analyzed relationships, separate from graph layout.
use codecallnavigator::graph::{Direction, Filter, GraphIndex};
use serde::{Deserialize, Serialize};

#[path = "projection/architecture_boundaries.rs"]
pub(crate) mod architecture_boundaries;
#[path = "projection/boundaries.rs"]
pub(crate) mod boundaries;
#[path = "projection/boundary_overview.rs"]
pub(crate) mod boundary_overview;
#[path = "projection/card_metrics.rs"]
pub(crate) mod card_metrics;
#[path = "projection/connection_cards.rs"]
mod connection_cards;
#[path = "projection/connection_fixture.rs"]
pub(crate) mod connection_fixture;
#[path = "projection/connection_overview.rs"]
pub(crate) mod connection_overview;
#[path = "projection/entry_points.rs"]
pub(crate) mod entry_points;
#[path = "projection/within_class.rs"]
pub(crate) mod within_class;
use std::collections::HashSet;

#[path = "projection/aggregation.rs"]
mod aggregation;
#[path = "projection/focus.rs"]
pub(crate) mod focus;
#[path = "projection/focus_level.rs"]
mod focus_level;
#[path = "projection/geometry.rs"]
pub(crate) mod geometry;
#[path = "projection/groups.rs"]
mod groups;
#[path = "projection/navigation_inventory.rs"]
mod navigation_inventory;
#[path = "projection/route_geometry.rs"]
pub(crate) mod route_geometry;
pub(crate) type NavigationInventory = navigation_inventory::NavigationInventory;
#[path = "projection/labels.rs"]
pub(crate) mod labels;
#[path = "projection/ordering.rs"]
mod ordering;
#[path = "projection/selection.rs"]
mod selection;

pub use geometry::layout;
pub(crate) fn query_kind(
    graph: &GraphIndex,
    request: &Request,
) -> codecallnavigator::query::SelectionKind {
    selection::kind(graph, request)
}
pub(crate) fn prepare_selection(
    request: &Request,
    selected: codecallnavigator::query::Selection,
    summary: Summary,
) -> Selection {
    selection::prepared(request, selected, summary)
}
pub(crate) fn fixture_selection(graph: &GraphIndex, request: &Request) -> Selection {
    selection::fixture(graph, request)
}
pub(crate) fn class_key(identity: &codecallnavigator::search::ClassIdentity) -> String {
    groups::class_key(identity)
}
const NODE_LIMIT: usize = 1_500;
const EDGE_LIMIT: usize = 6_000;

/// Presentation has exactly two directions; engine queries may still use Both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlowDirection {
    #[serde(alias = "Incoming")]
    Callers,
    #[default]
    #[serde(alias = "Outgoing", alias = "Both")]
    Callees,
}

impl From<FlowDirection> for Direction {
    fn from(value: FlowDirection) -> Self {
        match value {
            FlowDirection::Callers => Self::Incoming,
            FlowDirection::Callees => Self::Outgoing,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    Overview,
    Focus(u32),
    Path(u32, u32),
}

#[derive(Clone)]
pub struct Request {
    pub focus_target: Option<FocusTarget>,
    pub expanded: HashSet<String>,
    pub scope: Scope,
    pub direction: FlowDirection,
    pub depth: u32,
    pub filter: Filter,
    pub page: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusTarget {
    FileClasses(String),
    Method(String),
    Group(String),
    ClassMethods(String),
    GroupChildren(String),
}

/// Preflight uses the same node visibility as focused projection.
pub(crate) fn fixture_file_classes_visible(
    graph: &GraphIndex,
    request: &Request,
    path: &str,
) -> bool {
    graph.data.nodes.iter().any(|node| {
        crate::source_path::identity(&node.file) == path && request.filter.accepts_node(node)
    })
}

#[derive(Clone, Debug)]
pub struct MethodRow {
    pub name: String,
    pub description: String,
    pub member: u32,
    pub id: String,
    pub label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupKind {
    Project,
    Class,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourcePath {
    pub label: String,
    pub path: String,
    pub language: String,
}

#[derive(Clone, Debug, Default)]
pub struct ViewNode {
    pub description: String,
    pub methods: Vec<MethodRow>,
    pub key: String,
    pub label: String,
    pub detail: String,
    pub member: Option<u32>,
    pub group_kind: Option<GroupKind>,
    pub files: Vec<SourcePath>,
    pub count: usize,
    pub internal_edges: usize,
    pub(crate) within_class: within_class::Summary,
    pub cyclic: bool,
    pub application_start: bool,
    pub entry_root: bool,
    pub boundary_gateway: Option<codecallnavigator::search::ClassIdentity>,
    pub(crate) architecture_group: Option<String>,
    pub(crate) architecture_entry: bool,
    pub(crate) architecture_feature_entry: bool,
    pub position: [f32; 2],
    pub size: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct ViewEdge {
    pub classification: codecallnavigator::model::RelationshipClassification,
    pub from: usize,
    pub to: usize,
    pub count: u64,
    pub points: Vec<[f32; 2]>,
    /// Generation-bound references to the analyzed evidence represented by this connector.
    pub snapshot_edges: Vec<u32>,
}

/// A node's traversal level and owning parent, independent of geometry.
#[derive(Clone, Debug, Default)]
pub struct NodeOrder {
    pub rank: i32,
    pub parent: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct GraphView {
    pub focus_keys: Vec<String>,
    pub horizontal: bool,
    pub boundary_boxes: Vec<boundaries::BoundaryBox>,
    pub connection_overview: bool,
    pub(crate) boundary_overview: Option<boundary_overview::BoundaryOverview>,
    pub(crate) architecture_summary: Option<architecture_boundaries::Summary>,
    pub focus_valid: bool,
    pub nodes: Vec<ViewNode>,
    pub edges: Vec<ViewEdge>,
    pub ordering: Vec<NodeOrder>,
    pub size: [f32; 2],
    pub omitted_nodes: usize,
    pub omitted_edges: usize,
    pub hidden_nodes: usize,
    pub hidden_edges: usize,
    pub collapsed_edges: usize,
    pub message: String,
    pub pages: usize,
}

#[derive(Clone, Default)]
pub struct Summary {
    pub cyclic: HashSet<u32>,
    pub hidden_nodes: usize,
    pub hidden_edges: usize,
}

#[derive(Clone)]
pub struct Selection {
    nodes: Vec<u32>,
    edges: Vec<u32>,
    roots: Vec<u32>,
    direction: FlowDirection,
    message: String,
    omitted_nodes: usize,
    omitted_edges: usize,
    pub summary: Summary,
    pub classifications:
        std::collections::HashMap<u32, codecallnavigator::model::RelationshipClassification>,
}

pub fn project_prepared(graph: &GraphIndex, request: &Request, selection: Selection) -> GraphView {
    if let Some(target) = focus_target(graph, request) {
        return aggregation::focused(graph, request, &target, selection);
    }
    aggregation::project_page(graph, request, selection)
}

#[cfg(test)]
pub fn project(graph: &GraphIndex, request: &Request) -> GraphView {
    project_prepared(graph, request, selection::fixture(graph, request))
}

#[cfg(test)]
#[path = "projection/focus_tests.rs"]
mod focus_tests;

pub(crate) fn needs_overview_fallback(
    graph: &GraphIndex,
    request: &Request,
    selection: &Selection,
) -> bool {
    let Some(target) = focus_target(graph, request) else {
        return false;
    };
    focus_level::FocusProjection::resolve(graph, &selection.nodes, &target).is_none()
}

pub fn focus_target(graph: &GraphIndex, request: &Request) -> Option<FocusTarget> {
    if matches!(request.scope, Scope::Path(..)) {
        return None;
    }
    request
        .focus_target
        .clone()
        .or_else(|| match request.scope {
            Scope::Focus(node) => graph
                .data
                .nodes
                .get(node as usize)
                .map(|n| FocusTarget::Method(n.id.clone())),
            _ => None,
        })
}
