//! Observable focused grouping, independent of overview expansion state.
use super::*;

fn key(parts: &[&str]) -> String {
    serde_json::to_string(parts).unwrap()
}

fn folder_graph() -> GraphIndex {
    let specifications = [
        ("app", "callers/ui/deep", "Caller"),
        ("app", "services/core", "Center"),
        ("app", "utilities/data/deep", "Sink"),
        ("other", "shared", "Shallow"),
        ("third", "", "Root"),
        ("app", "utilities/unrelated", "Unrelated"),
        ("app", "elsewhere", "Detached"),
    ];
    let nodes = specifications
        .into_iter()
        .enumerate()
        .map(|(index, (project, folder, container))| Node {
            id: format!("m{index}"),
            label: format!("method{index}"),
            build: "/build".into(),
            project: project.into(),
            container: container.into(),
            namespace: container.into(),
            file: if folder.is_empty() {
                format!("/build/{container}.java")
            } else {
                format!("/build/{folder}/{container}.java")
            },
            ..Default::default()
        })
        .collect();
    let edges = [(0, 1), (1, 2), (1, 3), (1, 4), (5, 6)]
        .into_iter()
        .map(|(from, to)| Edge {
            evidence: Vec::new(),
            from,
            to,
            kind: "call".into(),
            certainty: "direct".into(),
            count: 2,
            provenance: String::new(),
        })
        .collect();
    GraphIndex::new(Arc::new(GraphData {
        nodes,
        edges,
        ..Default::default()
    }))
    .unwrap()
}

#[test]
fn explicit_group_children_choose_one_level_independent_of_expansions() {
    let graph = folder_graph();
    let req = request(FocusTarget::GroupChildren(key(&[
        "project", "/build", "app",
    ])));
    let view = project(&graph, &req);
    assert!(view.focus_valid);
    assert!(
        view.nodes
            .iter()
            .all(|node| node.group_kind == Some(GroupKind::Class))
    );
}

#[test]
fn method_focus_ignores_group_expansion_and_uses_method_hops() {
    let graph = folder_graph();
    let mut req = request(FocusTarget::Method("m1".into()));
    req.expanded.insert(key(&["project", "/build", "app"]));
    let view = project(&graph, &req);
    assert_eq!(view.nodes.len(), 5);
    assert!(view.nodes.iter().all(|node| node.member.is_some()));
    assert_eq!(view.edges.len(), 4);
}

#[test]
fn project_focus_collapses_connected_projects_even_when_they_are_expanded() {
    let graph = folder_graph();
    let mut req = request(FocusTarget::Group(key(&["project", "/build", "app"])));
    req.expanded.extend([
        key(&["project", "/build", "app"]),
        key(&["project", "/build", "other"]),
    ]);
    let view = project(&graph, &req);
    assert!(view.focus_valid);
    assert_eq!(view.nodes.len(), 3);
    assert!(
        view.nodes
            .iter()
            .all(|node| node.group_kind == Some(GroupKind::Project))
    );
    assert_eq!(view.edges.len(), 2);
}
