use self::EdgeType::{Direct, Possible, Reference};
use super::*;
use crate::{
    boundary::{BoundaryInventory, RouteFact},
    model::{Edge, EntryPoints, GraphData, Node, RelationshipKind, SourceSite, TargetResolution},
    query::{Query, execute},
};
use std::sync::Arc;

fn node(label: &str, container: &str) -> Node {
    Node {
        id: label.into(),
        label: label.into(),
        build: "orders".into(),
        project: "backend".into(),
        container: container.into(),
        ..Node::default()
    }
}

enum EdgeType {
    Direct,
    Possible,
    Reference,
}

fn edge(from: u32, to: u32, relation: EdgeType) -> Edge {
    let (kind, certainty) = match relation {
        Direct => ("call", "direct"),
        Possible => ("call", "possible"),
        Reference => ("_LM", "reference"),
    };
    Edge {
        from,
        to,
        kind: kind.into(),
        certainty: certainty.into(),
        provenance: "fixture".into(),
        count: 1,
        evidence: Vec::new(),
    }
}

fn route_inventory() -> BoundaryInventory {
    let routes = [
        ("POST", "/orders", "spring"),
        ("PUT", "/orders/replace", "spring"),
        ("POST", "/orders", "jax_rs"),
        ("M-SEARCH", "/orders/discover", "jax_rs"),
    ]
    .into_iter()
    .map(|(method, path, framework)| RouteFact {
        symbol: Some("handle".into()),
        build: "orders".into(),
        application: "backend".into(),
        framework: framework.into(),
        kind: "http".into(),
        path: Some(path.into()),
        methods: vec![method.into()],
        site: SourceSite {
            file: "Routes.java".into(),
            line: 1,
            column: None,
            span: None,
        },
        restrictions: Vec::new(),
        order: None,
    })
    .collect();
    BoundaryInventory {
        version: 1,
        routes,
        uses: Vec::new(),
    }
}

fn graph() -> GraphData {
    GraphData {
        nodes: vec![
            node("handle", "Routes"),
            node("load", "Orders"),
            node("unrelated", "Orders"),
            node("write", "Storage"),
            node("main", "App"),
            node("callback", "Background"),
        ],
        edges: vec![
            edge(0, 1, Possible),
            edge(2, 3, Direct),
            edge(0, 5, Reference),
            edge(1, 0, Direct),
        ],
        entry_points: Some(EntryPoints {
            candidates: vec!["unrelated".into()],
            application_starts: vec!["main".into()],
            framework_entries: vec!["handle".into()],
        }),
        boundaries: Some(route_inventory()),
        ..GraphData::default()
    }
}

fn catalog(index: &GraphIndex, offset: usize, limit: usize, filter: Filter) -> EntryPointCatalog {
    let result = execute(
        index,
        &Query::EntryPoints {
            selection: EntryPointSelection::Catalog { offset, limit },
            filter,
        },
    )
    .unwrap();
    serde_json::from_value(result).unwrap()
}

fn focus(index: &GraphIndex, symbol: &str, filter: Filter) -> Option<EntryPointFocus> {
    let result = execute(
        index,
        &Query::EntryPoints {
            selection: EntryPointSelection::Focus {
                symbol: symbol.into(),
                depth: 4,
                witness: Vec::new(),
            },
            filter,
        },
    )
    .unwrap();
    serde_json::from_value::<EntryPointFocusResult>(result)
        .unwrap()
        .focus
}

#[test]
fn catalog_pages_recognized_entries_and_collapses_route_aliases() {
    let index = GraphIndex::new(Arc::new(graph())).unwrap();
    let page = catalog(&index, 0, 1, Filter::default());
    assert_eq!((page.more, page.rows.len()), (true, 1));
    let row = &page.rows[0];
    assert_eq!(row.entry.kind, EntryPointKind::ApplicationStart);
    assert!(row.classes.is_empty());
    let page = catalog(&index, 1, 1, Filter::default());
    assert!(!page.more);
    let row = &page.rows[0];
    assert_eq!(
        (row.entry.kind, row.classes.len()),
        (EntryPointKind::Http, 2)
    );
    assert_eq!(
        row.entry.routes,
        [
            "M-SEARCH /orders/discover",
            "POST /orders",
            "PUT /orders/replace"
        ]
    );
    let reference = &row.classes[0].edges[0];
    assert_eq!(reference.to, "callback");
    assert_eq!(
        reference.classification.kind,
        RelationshipKind::FunctionReference
    );
    let class = &row.classes[1];
    let edge = &class.edges[0];
    assert_eq!(
        (
            &class.identity.container[..],
            &edge.to[..],
            &edge.provenance[..]
        ),
        ("Orders", "load", "fixture")
    );
    let calls = catalog(&index, 1, 1, calls_only());
    assert_eq!(calls.rows[0].classes.len(), 1);
    assert_eq!(calls.rows[0].classes[0].identity.container, "Orders");
}

fn calls_only() -> Filter {
    Filter {
        relationship_kinds: [RelationshipKind::Call].into(),
        ..Filter::default()
    }
}

#[test]
fn focus_traverses_invocations_before_any_class_grouping() {
    let mut input = graph();
    input.nodes.push(Node {
        is_generated: true,
        ..node("work", "GeneratedStepWork")
    });
    input.edges.push(edge(5, 6, Direct));
    let index = GraphIndex::new(Arc::new(input)).unwrap();
    let view = focus(&index, "handle", Filter::default()).unwrap();
    let members = view
        .members
        .iter()
        .map(|member| (member.symbol.as_str(), member.depth))
        .collect::<Vec<_>>();
    assert_eq!(members, [("handle", 0), ("callback", 1), ("load", 1)]);
    assert_eq!(view.edges.len(), 3);
    assert_eq!(
        view.edges[0].classification.resolution,
        TargetResolution::Possible
    );
    let mut filter = Filter::default();
    filter
        .target_resolutions
        .remove(&TargetResolution::Possible);
    let certain = focus(&index, "handle", filter).unwrap();
    assert_eq!(certain.members.len(), 2);
    assert_eq!(certain.members[1].symbol, "callback");
    let include_generated = Filter {
        include_generated: true,
        ..Filter::default()
    };
    let with_generated = focus(&index, "handle", include_generated.clone()).unwrap();
    assert_eq!(with_generated.members[3].symbol, "work");
    assert_eq!(with_generated.members[3].depth, 2);
    let mut no_reference = include_generated;
    no_reference
        .relationship_kinds
        .remove(&RelationshipKind::FunctionReference);
    let without_reference = focus(&index, "handle", no_reference).unwrap();
    assert_eq!(without_reference.members.len(), 2);
    assert_eq!(without_reference.members[1].symbol, "load");
    assert!(focus(&index, "unrelated", Filter::default()).is_none());
}

fn long_entry_path() -> (GraphIndex, u32, u32) {
    let mut data = graph();
    let second = data.nodes.len() as u32;
    data.nodes.push(node("second", "Worker"));
    data.entry_points
        .as_mut()
        .unwrap()
        .framework_entries
        .push("second".into());
    let first_deep = second + 1;
    let last = first_deep + crate::graph::MAX_CANVAS_NODES as u32;
    data.nodes
        .extend((first_deep..=last).map(|id| node(&format!("method{id}"), "Deep")));
    data.edges.push(edge(5, first_deep, Direct));
    data.edges
        .extend((first_deep..last).map(|id| edge(id, id + 1, Direct)));
    data.edges.push(edge(second, last, Direct));
    (GraphIndex::new(Arc::new(data)).unwrap(), second, last)
}

#[test]
fn overview_unions_complete_filtered_call_paths_from_recognized_entries() {
    let (graph, second, last) = long_entry_path();
    let last_edge = graph.data.edges.len() - 1;
    let overview = |filter: Filter, depth| {
        execute(
            &graph,
            &Query::EntryPoints {
                selection: EntryPointSelection::Overview { depth },
                filter,
            },
        )
    };

    let result = overview(Filter::default(), None).unwrap();
    assert_eq!(result["metadata_available"], true);
    assert_eq!(result["entries"].as_array().unwrap().len(), 3);
    assert!(
        result["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| { entry["symbol"] == "handle" && entry["routes"][1] == "POST /orders" })
    );
    let expected_nodes = [0, 1, 4, 5]
        .into_iter()
        .chain(second..=last)
        .collect::<Vec<_>>();
    assert_eq!(result["snapshot_nodes"], serde_json::json!(expected_nodes));
    let expected_edges = [0, 2, 3]
        .into_iter()
        .chain(4..graph.data.edges.len())
        .collect::<Vec<_>>();
    assert_eq!(result["snapshot_edges"], serde_json::json!(expected_edges));

    let mut filter = calls_only();
    filter
        .target_resolutions
        .remove(&TargetResolution::Possible);
    let result = overview(filter, None).unwrap();
    assert_eq!(
        result["snapshot_nodes"],
        serde_json::json!([0, 4, second, last])
    );
    assert_eq!(result["snapshot_edges"], serde_json::json!([last_edge]));
    let calls = overview(calls_only(), None).unwrap();
    assert_eq!(
        calls["snapshot_nodes"],
        serde_json::json!([0, 1, 4, second, last])
    );

    let cutoff = overview(Filter::default(), Some(1)).unwrap();
    assert_eq!(
        cutoff["snapshot_nodes"],
        serde_json::json!([0, 1, 4, 5, second, last])
    );
    assert_eq!(
        cutoff["snapshot_edges"],
        serde_json::json!([0, 2, 3, last_edge])
    );
    let second_hop = overview(Filter::default(), Some(2)).unwrap();
    assert_eq!(
        second_hop["snapshot_nodes"],
        serde_json::json!([0, 1, 4, 5, second, second + 1, last])
    );
    assert_eq!(
        overview(Filter::default(), Some(0)).unwrap_err().code,
        "invalid_request"
    );
}

#[test]
fn catalog_distinguishes_missing_and_known_empty_metadata() {
    let graph = GraphData {
        nodes: vec![node("orphan", "App")],
        ..GraphData::default()
    };
    let missing = GraphIndex::new(Arc::new(graph.clone())).unwrap();
    let known = GraphIndex::new(Arc::new(GraphData {
        entry_points: Some(EntryPoints::default()),
        ..graph
    }))
    .unwrap();
    assert!(!catalog(&missing, 0, 1, Filter::default()).metadata_available);
    let catalog = catalog(&known, 0, 1, Filter::default());
    assert!(catalog.metadata_available);
    assert!(catalog.rows.is_empty());
}

fn search(index: &GraphIndex, text: &str, filter: Filter) -> EntryPointSearch {
    let value = execute(
        index,
        &Query::EntryPoints {
            selection: EntryPointSelection::Search {
                text: text.into(),
                offset: 0,
                limit: 10,
            },
            filter,
        },
    )
    .unwrap();
    serde_json::from_value(value).unwrap()
}

#[test]
fn entry_search_favors_proven_witness_and_checks_methods_not_class_links() {
    let mut input = graph();
    input.nodes.push(node("direct", "RouteHelper"));
    input.edges.extend([edge(0, 6, Direct), edge(6, 1, Direct)]);
    let index = GraphIndex::new(Arc::new(input)).unwrap();
    let hits = search(&index, "Orders", Filter::default());
    assert_eq!(hits.hits.len(), 1);
    let hit = &hits.hits[0];
    let witness = hit.witness.as_ref().unwrap();
    assert_eq!(
        (
            &hit.entry.symbol[..],
            &witness.class.container[..],
            witness.certainty
        ),
        ("handle", "Orders", EntryPointReachability::Direct)
    );
    assert_eq!(witness.symbols, ["handle", "direct", "load"]);
    let storage = search(&index, "Storage", Filter::default());
    assert!(storage.hits.is_empty());
    let callback = search(&index, "Background", Filter::default());
    let witness = callback.hits[0].witness.as_ref().unwrap();
    assert_eq!(witness.symbols, ["handle", "callback"]);
    assert_eq!(witness.certainty, EntryPointReachability::Possible);
    assert!(search(&index, "Background", calls_only()).hits.is_empty());
    let route = search(&index, "PUT /orders/replace", Filter::default());
    assert_eq!(route.hits[0].entry.symbol, "handle");
    assert!(route.hits[0].witness.is_none());
    let declared_route = search(&index, "M-SEARCH /orders/discover", Filter::default());
    assert_eq!(declared_route.hits[0].entry.symbol, "handle");
}

#[test]
fn bounded_focus_preserves_a_valid_witness_and_ignores_a_stale_one() {
    let mut input = graph();
    let root = 0;
    for index in 0..crate::graph::MAX_CANVAS_NODES as u32 {
        input
            .edges
            .push(edge(root, input.nodes.len() as u32, Direct));
        input.nodes.push(node(&format!("extra{index}"), "Extras"));
    }
    input.edges.push(edge(1, 3, Possible));
    let index = GraphIndex::new(Arc::new(input)).unwrap();
    let view = |witness: &[&str]| {
        let result = execute(
            &index,
            &Query::EntryPoints {
                selection: EntryPointSelection::Focus {
                    symbol: "handle".into(),
                    depth: 1,
                    witness: witness.iter().map(|id| (*id).into()).collect(),
                },
                filter: Filter::default(),
            },
        )
        .unwrap();
        serde_json::from_value::<EntryPointFocusResult>(result)
            .unwrap()
            .focus
            .unwrap()
    };
    let focused = view(&["handle", "load", "write"]);
    let selected = &focused.members[..3];
    let selected = selected
        .iter()
        .map(|member| (member.symbol.as_str(), member.depth))
        .collect::<Vec<_>>();
    assert_eq!(selected, [("handle", 0), ("load", 1), ("write", 2)]);
    assert!(
        focused
            .edges
            .iter()
            .any(|edge| edge.from == "load" && edge.to == "write")
    );
    assert!(focused.omitted_nodes > 0);
    let stale = view(&["handle", "write"]);
    assert_eq!(stale.members[0].symbol, "handle");
    assert!(!stale.members.iter().any(|member| member.symbol == "write"));
}
