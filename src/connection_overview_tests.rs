use crate::projection::{
    GraphView,
    connection_fixture::position as position_fixture,
    connection_overview::{boundaries, entry_points},
};
use codecallnavigator::{
    architecture::style::{Assessment, Connection, ConnectionKind, Group, Style},
    graph::GraphIndex,
    model::{Edge, EntryPoints, GraphData, Node, TargetResolution},
    query::{EntryPointSelection, InvocationBoundarySelection, Query, execute},
};
use std::sync::Arc;

fn graph(nodes: &[(&str, &str)], calls: &[(u32, u32, &str)], starts: &[&str]) -> GraphIndex {
    GraphIndex::new(Arc::new(GraphData {
        nodes: nodes
            .iter()
            .map(|&(method, class)| Node {
                id: method.into(),
                label: method.into(),
                container: class.into(),
                kind: "method".into(),
                ..Default::default()
            })
            .collect(),
        edges: calls
            .iter()
            .map(|&(from, to, certainty)| Edge {
                from,
                to,
                kind: "call".into(),
                certainty: certainty.into(),
                provenance: String::new(),
                count: 1,
                evidence: Vec::new(),
            })
            .collect(),
        entry_points: Some(EntryPoints {
            application_starts: starts.iter().copied().map(str::to_owned).collect(),
            ..Default::default()
        }),
        ..Default::default()
    }))
    .unwrap()
}

#[test]
fn entry_canvas_shares_classes_and_keeps_internal_and_return_links() {
    let graph = graph(
        &[
            ("start", "App"),
            ("launch", "App"),
            ("idle", "App"),
            ("work", "Worker"),
            ("save", "Worker"),
        ],
        &[
            (0, 3, "direct"),
            (1, 4, "possible"),
            (3, 4, "direct"),
            (4, 0, "direct"),
        ],
        &["start", "launch", "idle"],
    );
    let response = execute(
        &graph,
        &Query::EntryPoints {
            selection: EntryPointSelection::Overview { depth: None },
            filter: Default::default(),
        },
    )
    .unwrap();
    let mut view = entry_points(&graph, serde_json::from_value(response).unwrap()).unwrap();
    position_fixture(&mut view);
    let worker = view
        .nodes
        .iter()
        .position(|node| node.label == "Worker")
        .unwrap();
    let root = |name| view.nodes.iter().position(|node| node.key == name).unwrap();
    assert_eq!(view.nodes.len(), 4);
    assert_eq!(view.nodes[worker].count, 2);
    assert!(
        view.nodes[..worker]
            .iter()
            .all(|node| { node.entry_root && node.position[0] < view.nodes[worker].position[0] })
    );
    let connector = |from, to| {
        view.edges
            .iter()
            .find(|edge| edge.from == from && edge.to == to)
            .unwrap()
    };
    assert_eq!(
        connector(root("launch"), worker).classification.resolution,
        TargetResolution::Possible
    );
    assert!(
        view.edges
            .iter()
            .all(|edge| edge.from != worker || edge.to != worker)
    );
    let mut within = view.nodes[worker].within_class.counts.iter();
    let (classification, count) = within.next().expect("Worker within-class relationship");
    assert_eq!(classification.resolution, TargetResolution::Direct);
    assert_eq!(*count, 1);
    assert!(within.next().is_none());
    assert_eq!(connector(worker, root("start")).snapshot_edges, [3]);
}

#[test]
fn boundary_canvas_keeps_crossing_links_between_separate_boxes() {
    let names = [
        "Caller", "GatewayA", "A1", "A2", "GatewayB", "B1", "B2", "Audit",
    ];
    let nodes: Vec<_> = names.into_iter().map(|name| (name, name)).collect();
    let graph = graph(
        &nodes,
        &[
            (0, 1, "direct"),
            (1, 2, "direct"),
            (1, 3, "direct"),
            (0, 4, "direct"),
            (4, 5, "direct"),
            (4, 6, "direct"),
            (2, 4, "possible"),
            (3, 7, "direct"),
            (6, 7, "direct"),
            (0, 7, "direct"),
        ],
        &["Caller"],
    );
    let response = execute(
        &graph,
        &Query::InvocationBoundaries {
            filter: None,
            selection: InvocationBoundarySelection::Overview { depth: None },
        },
    )
    .unwrap();
    let mut snapshot: codecallnavigator::query::InvocationBoundaryOverview =
        serde_json::from_value(response).unwrap();
    let map = boundaries(&graph, snapshot.clone()).unwrap();
    assert_eq!(
        map.boundary_overview.unwrap().layout,
        crate::projection::boundary_overview::LayoutKind::CallMap
    );
    assert!(map.edges.iter().any(|edge| edge.snapshot_edges == [9]));

    snapshot.standalone = None;
    let mut view = boundaries(&graph, snapshot).unwrap();
    assert_eq!(
        view.boundary_overview.as_ref().unwrap().layout,
        crate::projection::boundary_overview::LayoutKind::Adaptive
    );
    position_fixture(&mut view);
    let [first, second] = view.boundary_boxes.as_slice() else {
        panic!("expected two boxes");
    };
    assert_eq!(first.members.len(), 3);
    assert_eq!(second.members.len(), 3);
    assert_ne!(first.key, second.key);
    assert!(first.position[1] + first.size[1] < second.position[1]);
    let connector = view
        .edges
        .iter()
        .find(|edge| edge.snapshot_edges == [6])
        .unwrap();
    assert!(first.members.contains(&connector.from));
    assert!(second.members.contains(&connector.to));
    assert_eq!(view.nodes[connector.to].label, "GatewayB");
    assert_eq!(
        view.nodes
            .iter()
            .filter(|node| node.label == "Audit")
            .count(),
        1
    );
    assert!(view.edges.iter().all(|edge| edge.snapshot_edges != [9]));
}

fn architecture_fixture() -> (
    GraphIndex,
    [codecallnavigator::architecture::style::Group; 2],
) {
    use codecallnavigator::{architecture::style::Group, search::ClassIdentity};

    let names = [
        "Caller", "PublicA", "StageA", "PublicB", "StageB", "Deep", "Isolated",
    ];
    let nodes: Vec<_> = names.into_iter().map(|name| (name, name)).collect();
    let graph = graph(
        &nodes,
        &[
            (0, 1, "direct"),
            (0, 3, "direct"),
            (1, 2, "direct"),
            (3, 4, "possible"),
            (2, 5, "direct"),
        ],
        &["Caller"],
    );
    let identity = |index: usize| ClassIdentity::from_node(&graph.data.nodes[index]);
    let groups = [
        Group {
            id: "inventory-group".into(),
            label: "Inventory".into(),
            members: (1..=5).map(identity).collect(),
            entries: vec![identity(1), identity(3)],
            roles: Vec::new(),
        },
        Group {
            id: "isolated-group".into(),
            label: "Isolated".into(),
            members: vec![identity(6)],
            entries: Vec::new(),
            roles: Vec::new(),
        },
    ];
    (graph, groups)
}

#[test]
fn architecture_canvas_uses_each_entry_and_keeps_stable_group_identity() {
    use crate::projection::architecture_boundaries::{Display, DisplayKind, project};
    use codecallnavigator::architecture::style::Style;
    use codecallnavigator::graph::Filter;

    let (graph, groups) = architecture_fixture();
    let filter = Filter::default();
    let mut no_calls = filter.clone();
    no_calls
        .relationship_kinds
        .remove(&codecallnavigator::model::RelationshipKind::Call);
    let draw = |filter, style, kind| {
        project(
            &graph,
            &groups,
            &[],
            Display {
                depth: Some(1),
                filter,
                style,
                kind,
            },
        )
        .unwrap()
    };
    let original = draw(&filter, Style::ModularMonolith, DisplayKind::Overview);
    let filtered = draw(&no_calls, Style::ModularMonolith, DisplayKind::Overview);
    let slices = draw(&filter, Style::VerticalSlice, DisplayKind::Overview);
    assert_architecture_layout(
        &original,
        &slices,
        &draw(&filter, Style::VerticalSlice, DisplayKind::Focus),
    );

    for view in [&original, &filtered, &slices] {
        let [first, second] = view.boundary_boxes.as_slice() else {
            panic!("expected both architecture groups");
        };
        assert_eq!(first.key, "inventory-group");
        assert_eq!(first.members.len(), 4);
        assert_eq!(second.key, "isolated-group");
        let entries: Vec<_> = first
            .members
            .iter()
            .filter_map(|&index| {
                let node = &view.nodes[index];
                node.architecture_entry
                    .then_some((node.label.as_str(), node.architecture_group.as_deref()))
            })
            .collect();
        assert_eq!(
            entries,
            [
                ("PublicA", Some("inventory-group")),
                ("PublicB", Some("inventory-group"))
            ]
        );
        let no_entry = &view.nodes[second.members[0]];
        assert!(!no_entry.architecture_entry);
        assert_eq!(
            no_entry.architecture_group.as_deref(),
            Some("isolated-group")
        );
        assert!(view.nodes.iter().all(|node| node.label != "Deep"));
    }
    assert_eq!(original.edges.len(), 4);
    assert!(filtered.edges.is_empty());
}

fn assert_architecture_layout(default: &GraphView, slices: &GraphView, focus: &GraphView) {
    use crate::projection::boundary_overview::LayoutKind;

    assert_ne!(
        default.boundary_overview.as_ref().unwrap().layout,
        LayoutKind::VerticalSlice
    );
    assert_eq!(
        slices.boundary_overview.as_ref().unwrap().layout,
        LayoutKind::VerticalSlice
    );
    assert!(focus.boundary_overview.is_none());
}

struct BuildModuleCanvas {
    graph: GraphIndex,
    groups: [Group; 2],
    evidence: [Connection; 2],
    implementation_index: u32,
}

fn build_module_canvas_fixture() -> BuildModuleCanvas {
    let (graph, groups) = architecture_fixture();
    let mut data = (*graph.data).clone();
    let mut production_method = data.nodes[2].clone();
    production_method.id = "StageA.production".into();
    data.nodes.push(production_method);
    data.nodes[2].is_test = true;
    let mut implementation = data.edges[3].clone();
    implementation.kind = "implements".into();
    implementation.certainty = "direct".into();
    let implementation_index = data.edges.len() as u32;
    data.edges.push(implementation);
    let graph = GraphIndex::new(std::sync::Arc::new(data)).unwrap();

    let evidence = [
        Connection {
            from: groups[0].members[2].clone(),
            to: groups[0].members[3].clone(),
            kind: ConnectionKind::Implementation,
            assessment: Assessment::Unclassified,
            reason: String::new(),
            provenance: Default::default(),
            resolutions: [TargetResolution::Direct].into(),
        },
        Connection {
            from: groups[0].members[0].clone(),
            to: groups[0].members[4].clone(),
            kind: ConnectionKind::TypeDependency,
            assessment: Assessment::Unclassified,
            reason: String::new(),
            provenance: Default::default(),
            resolutions: Default::default(),
        },
    ];
    BuildModuleCanvas {
        graph,
        groups,
        evidence,
        implementation_index,
    }
}

#[test]
fn build_module_depth_uses_code_visibility_and_preview_stays_in_page() {
    use crate::projection::architecture_boundaries::{Display, DisplayKind, project};
    use codecallnavigator::graph::Filter;

    let fixture = build_module_canvas_fixture();
    let hidden = Filter::default();
    let allowed = Filter {
        include_tests: true,
        ..Filter::default()
    };
    let draw = |filter, kind, depth, groups| {
        project(
            &fixture.graph,
            groups,
            &fixture.evidence,
            Display {
                filter,
                style: Style::BuildModules,
                kind,
                depth,
            },
        )
        .unwrap()
    };
    let limited = draw(&hidden, DisplayKind::Overview, Some(1), &fixture.groups);
    let tests_shown = draw(&allowed, DisplayKind::Overview, Some(1), &fixture.groups);
    let full = draw(&hidden, DisplayKind::Focus, None, &fixture.groups);
    assert!(limited.nodes.iter().all(|node| node.label != "StageA"));
    assert!(tests_shown.nodes.iter().any(|node| node.label == "StageA"));
    assert!(full.nodes.iter().any(|node| node.label == "Deep"));
    assert_module_connection_sources(&full, fixture.implementation_index);

    let mut preview_group = fixture.groups[0].clone();
    preview_group.members.truncate(1);
    let preview_groups = [preview_group];
    let preview = draw(&allowed, DisplayKind::Preview, None, &preview_groups);
    assert_eq!(preview.nodes.len(), 1);
    assert_eq!(preview.nodes[0].label, "PublicA");
    assert!(preview.edges.is_empty());
}

fn assert_module_connection_sources(
    view: &crate::projection::GraphView,
    implementation_index: u32,
) {
    assert_eq!(
        view.edges
            .iter()
            .find(|edge| edge.snapshot_edges == [implementation_index])
            .unwrap()
            .count,
        1,
        "recorded implementation must not be synthesized again"
    );
    assert!(view.edges.iter().any(|edge| {
        edge.snapshot_edges.is_empty()
            && view.nodes[edge.from].label == "PublicA"
            && view.nodes[edge.to].label == "Deep"
    }));
}
