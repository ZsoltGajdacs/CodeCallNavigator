use super::*;
use crate::{
    model::{
        Edge, EntryPoints, GraphData, Node, RelationshipEvidence, SourceSite, TargetResolution,
    },
    query::Query,
};
use std::sync::Arc;

fn node(id: &str, build: &str, class: &str) -> Node {
    Node {
        id: id.into(),
        project: "orders".into(),
        build: build.into(),
        container: class.into(),
        ..Default::default()
    }
}

fn invocation(from: u32, to: u32, certainty: &str) -> Edge {
    Edge {
        from,
        to,
        kind: "call".into(),
        certainty: certainty.into(),
        provenance: "example-compiler".into(),
        count: 1,
        evidence: Vec::new(),
    }
}

fn orders_data() -> GraphData {
    let mut import = invocation(1, 3, "dispatch");
    import.evidence.push(RelationshipEvidence {
        rule: "interface-binding".into(),
        version: 1,
        invocation: SourceSite {
            file: "Jobs.java".into(),
            line: 20,
            column: None,
            span: None,
        },
        registration: None,
        supporting_symbols: vec!["db.import".into()],
        channel: None,
        qualifiers: Default::default(),
        semantics: "possible-invocation".into(),
    });
    GraphData {
        nodes: vec![
            node("web.order", "web", "Web"),
            node("jobs.sync", "jobs", "Jobs"),
            node("db.save", "persistence", "DbService"),
            node("db.import", "persistence", "DbService"),
            node("dao.save", "storage", "OrderDao"),
            node("mapper.convert", "persistence", "OrderMapper"),
            node("shared.log", "platform", "AuditLogger"),
        ],
        edges: vec![
            invocation(0, 2, "direct"),
            import,
            invocation(2, 4, "direct"),
            invocation(3, 5, "direct"),
            invocation(4, 6, "direct"),
            invocation(0, 6, "direct"),
        ],
        entry_points: Some(EntryPoints {
            application_starts: vec!["web.order".into(), "jobs.sync".into()],
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn run<T: serde::de::DeserializeOwned>(
    graph: &GraphIndex,
    selection: InvocationBoundarySelection,
) -> T {
    run_filtered(graph, selection, None)
}

fn run_filtered<T: serde::de::DeserializeOwned>(
    graph: &GraphIndex,
    selection: InvocationBoundarySelection,
    filter: Option<Filter>,
) -> T {
    let wire = serde_json::to_value(Query::InvocationBoundaries { selection, filter }).unwrap();
    let query = serde_json::from_value(wire).unwrap();
    serde_json::from_value(crate::query::execute(graph, &query).unwrap()).unwrap()
}

fn catalog(data: GraphData) -> InvocationBoundaryCatalog {
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    run(
        &graph,
        InvocationBoundarySelection::Catalog {
            offset: 0,
            limit: 50,
        },
    )
}

#[test]
fn discovers_one_gateway_across_builds_and_keeps_shared_dependencies_outside() {
    let result = catalog(orders_data());
    assert_eq!(result.total_regions, 1);
    let region = &result.regions[0];
    assert_eq!(region.gateway.container, "DbService");
    assert_eq!(
        region
            .members
            .iter()
            .map(|member| member.container.as_str())
            .collect::<Vec<_>>(),
        ["DbService", "OrderMapper", "OrderDao"],
    );
    assert!(region.edges.iter().any(|edge| {
        edge.from_class.container == "OrderDao" && edge.to_class.container == "AuditLogger"
    }));
    assert!(region.edges.iter().any(|edge| {
        edge.to_class == region.gateway
            && edge.relationship.to == "db.import"
            && edge.relationship.classification.resolution == TargetResolution::VirtualDispatch
            && edge.relationship.evidence[0].invocation.file == "Jobs.java"
    }));
    assert_eq!(
        region
            .edges
            .iter()
            .filter(|edge| edge.to_class == region.gateway)
            .count(),
        2,
    );
}

#[test]
fn disqualifies_a_gateway_when_a_possible_call_bypasses_it() {
    let mut data = orders_data();
    data.edges.push(invocation(1, 4, "possible"));
    assert!(catalog(data).regions.is_empty());
}

#[test]
fn ignores_test_calls_and_function_references_when_computing_membership() {
    let mut data = orders_data();
    let mut test = node("test.order", "tests", "OrdersTest");
    test.is_test = true;
    data.nodes.push(test);
    data.edges.push(invocation(7, 4, "direct"));
    let mut reference = invocation(1, 5, "direct");
    reference.kind = "reference".into();
    data.edges.push(reference);
    let mut internal_reference = invocation(2, 4, "possible");
    internal_reference.kind = "reference".into();
    data.edges.push(internal_reference);
    data.nodes[6].is_generated = true;
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let overview = |depth, filter| -> InvocationBoundaryOverview {
        run_filtered(
            &graph,
            InvocationBoundarySelection::Overview { depth },
            filter,
        )
    };
    let legacy = overview(None, None);
    let gateway = legacy.regions[0].gateway.clone();
    assert_eq!(legacy.regions.len(), 1);
    assert_eq!(gateway.container, "DbService");
    assert_eq!(legacy.snapshot_edges, [0, 1, 2, 3, 4]);

    let filter = Filter {
        include_tests: true,
        ..Filter::default()
    };
    let filtered = overview(None, Some(filter.clone()));
    assert_eq!(filtered.regions[0].members, legacy.regions[0].members);
    assert_eq!(filtered.snapshot_edges, [0, 1, 2, 3, 6, 7, 8]);

    let mut references = filter;
    references.relationship_kinds = [crate::model::RelationshipKind::FunctionReference].into();
    references
        .target_resolutions
        .remove(&TargetResolution::Possible);
    let filtered = overview(Some(1), Some(references.clone()));
    assert_eq!(
        filtered.regions[0].members,
        overview(Some(1), None).regions[0].members
    );
    assert_eq!(filtered.snapshot_edges, [7]);

    assert_filtered_member_pages(&graph, gateway, references);
}

fn assert_filtered_member_pages(graph: &GraphIndex, gateway: ClassIdentity, references: Filter) {
    let catalog: InvocationBoundaryCatalog = run_filtered(
        graph,
        InvocationBoundarySelection::Catalog {
            offset: 0,
            limit: 1,
        },
        Some(references.clone()),
    );
    assert_eq!(
        catalog.regions[0].edges[0].relationship.to,
        "mapper.convert"
    );
    let page: InvocationBoundaryNeighborhood = run_filtered(
        graph,
        InvocationBoundarySelection::Neighborhood {
            gateway,
            depth: 1,
            offset: 1,
            limit: 1,
        },
        Some(references),
    );
    assert_eq!(page.eligible_members, 3);
    let page = page.region.unwrap();
    assert_eq!(page.members[1].container, "OrderDao");
    assert!(page.edges.is_empty());
    assert_eq!(page.omitted_edges, 1);
}

#[test]
fn overview_keeps_filtered_standalone_classes_and_edges_without_regions() {
    let mut generated_method = node("worker.generated", "main", "Worker");
    generated_method.is_generated = true;
    let mut generated = node("generated.run", "main", "GeneratedOnly");
    generated.is_generated = true;
    let mut test = node("test.run", "main", "TestOnly");
    test.is_test = true;
    let graph = GraphIndex::new(Arc::new(GraphData {
        nodes: vec![
            node("worker.run", "main", "Worker"),
            generated_method,
            node("consumer.run", "main", "Consumer"),
            node("isolated.run", "main", "Isolated"),
            generated,
            test,
        ],
        edges: vec![
            invocation(0, 2, "direct"),
            invocation(2, 0, "direct"),
            invocation(1, 0, "direct"),
            invocation(4, 2, "direct"),
            invocation(5, 2, "direct"),
        ],
        entry_points: Some(EntryPoints {
            application_starts: vec!["worker.run".into()],
            ..Default::default()
        }),
        ..Default::default()
    }))
    .unwrap();
    let overview = |filter| {
        run_filtered::<InvocationBoundaryOverview>(
            &graph,
            InvocationBoundarySelection::Overview { depth: None },
            Some(filter),
        )
    };
    let result = overview(Filter::default());
    assert!(result.regions.is_empty());
    assert!(result.snapshot_edges.is_empty());
    let standalone = result.standalone.unwrap();
    assert_eq!(
        standalone
            .classes
            .iter()
            .map(|class| class.container.as_str())
            .collect::<Vec<_>>(),
        ["Consumer", "Isolated", "Worker"],
    );
    assert_eq!(standalone.snapshot_edges, [0, 1]);

    let standalone = overview(Filter {
        include_generated: true,
        include_tests: true,
        ..Filter::default()
    })
    .standalone
    .unwrap();
    assert_eq!(standalone.classes.len(), 5);
    assert_eq!(standalone.snapshot_edges, [0, 1, 2, 3, 4]);
}

#[test]
fn overview_accepts_legacy_responses_without_standalone_data() {
    let legacy = serde_json::json!({"regions": [], "snapshot_edges": [3]});
    let overview: InvocationBoundaryOverview = serde_json::from_value(legacy.clone()).unwrap();
    assert!(overview.standalone.is_none());
    assert_eq!(serde_json::to_value(overview).unwrap(), legacy);
}

#[test]
fn treats_recognized_entry_classes_as_independent_starts() {
    let mut data = orders_data();
    data.entry_points
        .as_mut()
        .unwrap()
        .framework_entries
        .push("dao.save".into());
    assert!(catalog(data).regions.is_empty());
}

#[test]
fn keeps_only_outermost_region_for_nested_gateways() {
    let mut data = orders_data();
    data.nodes.extend([
        node("writer.send", "storage", "QueryWriter"),
        node("writer.count", "storage", "QueryCounter"),
    ]);
    data.edges
        .extend([invocation(4, 7, "direct"), invocation(4, 8, "direct")]);
    let result = catalog(data);
    assert_eq!(result.total_regions, 1);
    assert_eq!(result.regions[0].gateway.container, "DbService");
    assert_eq!(result.regions[0].total_members, 5);
}

#[test]
fn does_not_treat_a_source_cycle_as_a_single_entry_class() {
    let nodes = ["CycleA", "CycleB", "Store", "Mapper"]
        .into_iter()
        .map(|name| node(name, "build", name))
        .collect();
    let data = GraphData {
        nodes,
        edges: vec![
            invocation(0, 1, "direct"),
            invocation(1, 0, "direct"),
            invocation(0, 2, "direct"),
            invocation(1, 3, "direct"),
        ],
        ..Default::default()
    };
    assert!(catalog(data).regions.is_empty());
}

#[test]
fn detail_pages_repeat_the_gateway_and_count_all_omissions() {
    let graph = GraphIndex::new(Arc::new(orders_data())).unwrap();
    let first: InvocationBoundaryCatalog = run(
        &graph,
        InvocationBoundarySelection::Catalog {
            offset: 0,
            limit: 1,
        },
    );
    let gateway = first.regions[0].gateway.clone();
    let detail = |offset| -> InvocationBoundaryRegion {
        let result: InvocationBoundaryDetail = run(
            &graph,
            InvocationBoundarySelection::Detail {
                gateway: gateway.clone(),
                offset,
                limit: 1,
            },
        );
        result.region.unwrap()
    };
    let first = detail(0);
    let second = detail(1);
    let past_end = detail(2);
    assert_eq!(first.members[0], gateway);
    assert_eq!(second.members[0], gateway);
    assert_eq!(past_end.members, [gateway]);
    assert_eq!(first.total_members, 3);
    assert_eq!(first.omitted_members, 1);
    assert_eq!(past_end.omitted_members, 2);
    assert_ne!(first.members[1], second.members[1]);
    assert!(first.more);
    assert!(!second.more);
    assert_eq!(first.omitted_edges, 2);
    assert_eq!(second.omitted_edges, 1);
    assert_eq!(past_end.edges.len(), 2);
    assert_eq!(past_end.omitted_edges, 3);
}

#[test]
fn member_pages_summarize_filtered_within_class_relationships() {
    use crate::model::RelationshipKind::{Call, FunctionReference};

    let mut data = orders_data();
    data.edges.extend([
        Edge {
            count: 3,
            ..invocation(2, 3, "direct")
        },
        Edge {
            count: 4,
            ..invocation(3, 2, "direct")
        },
        Edge {
            kind: "reference".into(),
            ..invocation(2, 3, "possible")
        },
        invocation(4, 4, "direct"),
        invocation(6, 6, "direct"),
    ]);
    let legacy = catalog(data.clone());
    let legacy = &legacy.regions[0];
    let counts = |region: &InvocationBoundaryRegion| {
        region
            .within_class_edges
            .iter()
            .map(|edge| {
                (
                    edge.class.container.clone(),
                    edge.classification.kind,
                    edge.count,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        counts(legacy),
        [
            ("DbService".to_owned(), Call, 7),
            ("OrderDao".to_owned(), Call, 1)
        ]
    );
    assert_eq!((legacy.edges.len(), legacy.omitted_edges), (5, 0));

    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let detail: InvocationBoundaryDetail = run_filtered(
        &graph,
        InvocationBoundarySelection::Detail {
            gateway: legacy.gateway.clone(),
            offset: 0,
            limit: 1,
        },
        Some(Filter::default()),
    );
    let detail = detail.region.unwrap();
    assert_eq!(
        counts(&detail),
        [
            ("DbService".to_owned(), Call, 7),
            ("DbService".to_owned(), FunctionReference, 1)
        ]
    );
    assert_eq!((detail.edges.len(), detail.omitted_edges), (3, 2));
}

#[test]
fn neighborhood_computes_depth_across_member_pages() {
    let mut data = orders_data();
    data.edges[3] = invocation(4, 5, "possible");
    data.edges.push(invocation(5, 6, "direct"));
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let gateway = ClassIdentity::from_node(&graph.data.nodes[2]);
    let request = |depth, offset| -> Result<InvocationBoundaryNeighborhood> {
        let query = serde_json::from_value(serde_json::json!({
            "kind": "invocation_boundaries",
            "selection": {
                "kind": "neighborhood",
                "gateway": gateway,
                "depth": depth,
                "offset": offset,
                "limit": 1
            }
        }))
        .unwrap();
        crate::query::execute(&graph, &query).map(|result| serde_json::from_value(result).unwrap())
    };
    let shallow = request(1, 0).unwrap();
    assert_eq!(shallow.eligible_members, 2);
    let shallow = shallow.region.unwrap();
    assert_eq!(shallow.members[1].container, "OrderDao");
    assert_eq!(shallow.total_members, 3);
    assert!(!shallow.more);

    let deep = request(2, 0).unwrap();
    assert_eq!(deep.eligible_members, 3);
    let deep = deep.region.unwrap();
    assert_eq!(deep.members, shallow.members);
    assert_eq!(deep.total_members, shallow.total_members);
    assert!(deep.more);

    let second = request(2, 1).unwrap().region.unwrap();
    let mapper = ClassIdentity::from_node(&graph.data.nodes[5]);
    assert_eq!(second.members, [gateway.clone(), mapper]);
    assert!(!second.more);
    let crossing_keeps_provenance = second.edges.iter().any(|edge| {
        edge.from_class.container == "OrderMapper"
            && edge.to_class.container == "AuditLogger"
            && edge.relationship.provenance == "example-compiler"
    });
    assert!(crossing_keeps_provenance);

    let ingress_keeps_evidence = second.edges.iter().any(|edge| {
        edge.to_class == gateway
            && edge.relationship.classification.resolution == TargetResolution::VirtualDispatch
            && edge.relationship.evidence[0].invocation.file == "Jobs.java"
    });
    assert!(ingress_keeps_evidence);
    assert_eq!(request(0, 0).unwrap_err().code, "invalid_request");
}

#[test]
fn overview_includes_all_region_members_and_each_touching_call_once() {
    let graph = GraphIndex::new(Arc::new(large_overview_graph())).unwrap();
    let result: InvocationBoundaryOverview = run(
        &graph,
        InvocationBoundarySelection::Overview { depth: None },
    );

    assert_eq!(
        region_sizes(&result),
        [
            (String::from("SecondGateway"), MAX_BOUNDARY_DETAIL_PAGE + 4),
            (String::from("DbService"), 3)
        ]
    );
    assert!(
        result
            .regions
            .iter()
            .all(|region| region.gateway == region.members[0])
    );
    let edge_count = graph.data.edges.len() as u32;
    let expected_edges = (0..5).chain(6..edge_count).collect::<Vec<_>>();
    assert_eq!(result.snapshot_edges, expected_edges);
    assert_eq!(
        (
            graph.classification(1).resolution,
            graph.data.edges[1].evidence[0].invocation.file.as_str()
        ),
        (TargetResolution::VirtualDispatch, "Jobs.java")
    );

    let shallow = |depth| {
        run::<InvocationBoundaryOverview>(
            &graph,
            InvocationBoundarySelection::Overview { depth: Some(depth) },
        )
    };
    let first_hop = shallow(1);
    assert_eq!(
        region_sizes(&first_hop),
        [
            (String::from("SecondGateway"), MAX_BOUNDARY_DETAIL_PAGE + 3),
            (String::from("DbService"), 2)
        ]
    );
    // Keep visible crossing calls and omit all incident calls of hidden members.
    let expected_edges = [0, 1, 2, 4, 6, 7, 8]
        .into_iter()
        .chain(11..edge_count - 2)
        .collect::<Vec<_>>();
    assert_eq!(first_hop.snapshot_edges, expected_edges);
    assert_standalone_ignores_depth(&result, &first_hop);
    assert_eq!(shallow(2).snapshot_edges, result.snapshot_edges);
    assert_eq!(
        execute(
            &graph,
            &InvocationBoundarySelection::Overview {
                depth: Some(MAX_BOUNDARY_DEPTH + 1)
            },
            None,
        )
        .unwrap_err()
        .code,
        "invalid_request"
    );
}

fn region_sizes(overview: &InvocationBoundaryOverview) -> Vec<(String, usize)> {
    overview
        .regions
        .iter()
        .map(|region| (region.gateway.container.clone(), region.members.len()))
        .collect()
}

fn assert_standalone_ignores_depth(
    all: &InvocationBoundaryOverview,
    shallow: &InvocationBoundaryOverview,
) {
    let all = all.standalone.as_ref().unwrap();
    let shallow = shallow.standalone.as_ref().unwrap();
    assert_eq!(shallow.classes, all.classes);
    assert_eq!(shallow.snapshot_edges, all.snapshot_edges);
    assert_eq!(shallow.snapshot_edges, [5]);
}

fn large_overview_graph() -> GraphData {
    let mut data = orders_data();
    data.edges[3] = invocation(4, 5, "possible");
    let gateway = data.nodes.len() as u32;
    data.nodes
        .push(node("second.gateway", "storage", "SecondGateway"));
    data.edges.extend([
        invocation(0, gateway, "direct"),
        invocation(4, gateway, "direct"),
        invocation(2, 3, "direct"),
        invocation(5, gateway, "direct"),
        invocation(5, 6, "direct"),
    ]);
    let members = MAX_BOUNDARY_DETAIL_PAGE as u32 + 2;
    for id in 1..=members {
        let index = gateway + id;
        let name = format!("Worker{id}");
        data.nodes.push(node(&name, "storage", &name));
        data.edges.extend([
            invocation(gateway, index, "direct"),
            invocation(gateway, index, "possible"),
            invocation(index, 6, "direct"),
        ]);
    }
    let deep = data.nodes.len() as u32;
    data.nodes
        .push(node("deep.worker", "storage", "DeepWorker"));
    data.edges.extend([
        invocation(gateway + 1, deep, "direct"),
        invocation(deep, 6, "direct"),
    ]);
    data
}
