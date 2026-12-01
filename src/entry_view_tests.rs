use crate::projection::entry_points::{focus, preview};
use codecallnavigator::{
    graph::GraphIndex,
    model::{Edge, EntryPoints, GraphData, Node, TargetResolution},
    query::{EntryPointCatalog, EntryPointFocusResult, EntryPointSelection, Query, execute},
};
use std::sync::Arc;

fn graph() -> GraphIndex {
    GraphIndex::new(Arc::new(GraphData {
        nodes: [
            ("start", "App"),
            ("save", "OrderService"),
            ("idle", "Worker"),
        ]
        .into_iter()
        .map(|(id, container)| Node {
            id: id.into(),
            label: id.into(),
            container: container.into(),
            kind: "method".into(),
            ..Default::default()
        })
        .collect(),
        edges: vec![Edge {
            from: 0,
            to: 1,
            kind: "call".into(),
            certainty: "possible".into(),
            provenance: "test".into(),
            count: 1,
            evidence: Vec::new(),
        }],
        entry_points: Some(EntryPoints {
            application_starts: vec!["start".into()],
            framework_entries: vec!["idle".into()],
            ..Default::default()
        }),
        ..Default::default()
    }))
    .unwrap()
}

#[test]
fn entry_rows_keep_an_empty_entry_and_place_calls_to_its_right() {
    let graph = graph();
    let catalog = execute(
        &graph,
        &Query::EntryPoints {
            selection: EntryPointSelection::Catalog {
                offset: 0,
                limit: 12,
            },
            filter: Default::default(),
        },
    )
    .unwrap();
    let catalog: EntryPointCatalog = serde_json::from_value(catalog).unwrap();
    let mut cards = catalog
        .rows
        .into_iter()
        .map(|row| {
            let symbol = row.entry.symbol.clone();
            (symbol, preview(&graph, row).unwrap())
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let first = cards.remove("start").unwrap();
    let second = cards.remove("idle").unwrap();
    assert!(cards.is_empty());
    assert!(first.nodes[0].entry_root);
    assert!(second.nodes[0].entry_root);
    assert_eq!(first.nodes[0].position[0], second.nodes[0].position[0]);
    assert_eq!(second.nodes.len(), 1);
    assert!(second.edges.is_empty());
    let [edge] = first.edges.as_slice() else {
        panic!("expected one preview edge");
    };
    assert!(first.nodes[edge.from].position[0] < first.nodes[edge.to].position[0]);
    assert_eq!(edge.classification.resolution, TargetResolution::Possible);
}

#[test]
fn entry_focus_has_one_leftmost_root_and_preserves_call_certainty() {
    let graph = graph();
    let response = execute(
        &graph,
        &Query::EntryPoints {
            selection: EntryPointSelection::Focus {
                symbol: "start".into(),
                depth: 1,
                witness: Vec::new(),
            },
            filter: Default::default(),
        },
    )
    .unwrap();
    let result: EntryPointFocusResult = serde_json::from_value(response).unwrap();
    let view = focus(&graph, result.focus.unwrap()).unwrap();
    assert!(view.horizontal);
    assert_eq!(view.focus_keys, ["start"]);
    assert_eq!(view.ordering[0].rank, 0);
    assert_eq!(view.ordering[1].rank, 1);
    assert_eq!(view.nodes[1].label, "OrderService");
    assert_eq!(
        view.edges[0].classification.resolution,
        TargetResolution::Possible
    );
}

#[test]
fn boundary_projection_draws_only_region_members_inside_the_box() {
    use codecallnavigator::query::{InvocationBoundaryCatalog, InvocationBoundarySelection};

    let graph = GraphIndex::new(Arc::new(GraphData {
        nodes: ["Caller", "Gateway", "FirstDao", "SecondDao", "Audit"]
            .into_iter()
            .map(|name| Node {
                id: name.into(),
                label: name.into(),
                container: name.into(),
                kind: "method".into(),
                ..Default::default()
            })
            .collect(),
        edges: [(0, 1), (1, 2), (1, 3), (2, 4), (0, 4)]
            .into_iter()
            .map(|(from, to)| Edge {
                from,
                to,
                kind: "call".into(),
                certainty: "direct".into(),
                provenance: String::new(),
                count: 1,
                evidence: Vec::new(),
            })
            .collect(),
        ..Default::default()
    }))
    .unwrap();
    let result = execute(
        &graph,
        &Query::InvocationBoundaries {
            filter: None,
            selection: InvocationBoundarySelection::Catalog {
                offset: 0,
                limit: 1,
            },
        },
    )
    .unwrap();
    let catalog: InvocationBoundaryCatalog = serde_json::from_value(result).unwrap();
    let view = crate::projection::boundaries::project(
        &graph,
        catalog.regions.into_iter().next().unwrap(),
        1,
        true,
    )
    .unwrap();
    let inside = &view.boundary_boxes.first().unwrap().members;
    assert_eq!(inside.len(), 3);
    assert_eq!(view.nodes[inside[0]].label, "Gateway");
    assert!(view.nodes[inside[0]].boundary_gateway.is_some());
    assert!(view.edges.iter().any(|edge| {
        view.nodes[edge.from].label == "Caller"
            && !inside.contains(&edge.from)
            && edge.to == inside[0]
    }));
    assert!(view.edges.iter().any(|edge| {
        inside.contains(&edge.from)
            && !inside.contains(&edge.to)
            && view.nodes[edge.to].label == "Audit"
    }));
}
