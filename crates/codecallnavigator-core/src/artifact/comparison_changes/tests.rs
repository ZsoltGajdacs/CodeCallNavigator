use super::*;
use crate::{
    architecture::{ArchitectureFacts, FACTS_VERSION, FileFacts},
    flow::{FlowInventory, FunctionFlowIR, SourceSpan},
    model::{Edge, EntryPoints, Visibility},
};

pub(super) fn snapshot(source: &str, certainty: &str) -> GraphData {
    let node = |id: &str, line| Node {
        id: id.into(),
        label: id.into(),
        signature: format!("{id}()"),
        language: "csharp".into(),
        kind: "method".into(),
        build: "@repo/App.csproj".into(),
        project: "App".into(),
        container: "Example.OrderService".into(),
        file: "@repo/OrderService.cs".into(),
        line,
        ..Node::default()
    };
    let file = FileFacts {
        build: "@repo/App.csproj".into(),
        project: "App".into(),
        language: "csharp".into(),
        file: "@repo/OrderService.cs".into(),
        names: vec!["Example.OrderService".into(), "OrderService".into()],
        kinds: vec!["class".into()],
        content: source.into(),
        ..FileFacts::default()
    };
    let flow = |symbol: &str, text: &str| {
        let start = source.find(text).unwrap();
        FunctionFlowIR {
            symbol: symbol.into(),
            build: file.build.clone(),
            project: file.project.clone(),
            language: file.language.clone(),
            file: file.file.clone(),
            span: SourceSpan {
                start,
                end: start + text.len(),
            },
            ..FunctionFlowIR::default()
        }
    };
    let functions = vec![flow("entry", "Run();"), flow("run", "return")];
    GraphData {
        nodes: vec![node("entry", 3), node("run", 4)],
        edges: vec![Edge {
            from: 0,
            to: 1,
            kind: "call".into(),
            certainty: certainty.into(),
            count: 1,
            provenance: "fixture".into(),
            evidence: vec![],
        }],
        entry_points: Some(EntryPoints {
            framework_entries: vec!["entry".into()],
            ..EntryPoints::default()
        }),
        architecture: Some(ArchitectureFacts {
            version: FACTS_VERSION,
            files: vec![file],
        }),
        flow_inventory: Some(FlowInventory {
            version: 1,
            functions,
        }),
        ..GraphData::default()
    }
}

#[test]
fn offset_only_flow_is_unchanged_but_class_declaration_is_listed() {
    let before = "class OrderService {\nint limit = 10;\nvoid Entry() { Run(); }\nvoid Run() { return; }\n}\n";
    let after = "class OrderService {\nint limit = 200;\nvoid Entry() { Run(); }\nvoid Run() { return; }\n}\n";
    let diff =
        Comparison::from_graphs(snapshot(before, "direct"), snapshot(after, "direct")).unwrap();
    assert_eq!(diff.changes.len(), 1);
    assert_eq!(diff.changes[0].kind, ChangeKind::Class);
    assert_eq!(diff.changes[0].changes_in, [Facet::Declaration]);
    assert_eq!(
        diff.changes[0].entry_points[0].before,
        Some(Certainty::Direct)
    );
    let source = diff.source_diff(&diff.changes[0].id).unwrap();
    assert_eq!(source.hunks.len(), 1);
    assert!(
        source.hunks[0]
            .lines
            .iter()
            .any(|line| line.kind == LineKind::Insert && line.text.contains("200"))
    );
}

#[test]
fn ambiguous_declarations_produce_a_file_preview() {
    let before = "class OrderService {\nint limit = 10;\nvoid Entry() { Run(); }\nvoid Run() { return; }\n}\nclass Other {}\n";
    let after = before.replace("limit = 10", "limit = 20");
    let multi = |source: &str| {
        let mut graph = snapshot(source, "direct");
        graph.architecture.as_mut().unwrap().files[0]
            .names
            .push("Example.Other".into());
        graph
    };
    let diff = Comparison::from_graphs(multi(before), multi(&after)).unwrap();
    assert_eq!(diff.changes.len(), 1);
    assert_eq!(diff.changes[0].kind, ChangeKind::File);
    assert!(diff.changes[0].entry_points.is_empty());
    assert_eq!(
        diff.source_diff(&diff.changes[0].id).unwrap().hunks[0]
            .before
            .start,
        1
    );
}

#[test]
fn call_certainty_is_bound_to_each_snapshot() {
    let source = "class OrderService {\nint limit = 10;\nvoid Entry() { Run(); }\nvoid Run() { return; }\n}\n";
    let mut before = snapshot(source, "possible");
    let mut after = snapshot(source, "direct");
    before.nodes[0].visibility = Some(Visibility::Public);
    after.nodes[0].visibility = Some(Visibility::Public);
    let diff = Comparison::from_graphs(before, after).unwrap();
    let changed = diff
        .changes
        .iter()
        .find(|row| row.kind == ChangeKind::Method)
        .unwrap();
    assert_eq!(changed.name, "entry()");
    let name = changed.name_details.as_ref().unwrap();
    assert_eq!(
        (
            name.label.as_str(),
            name.description.as_str(),
            name.visibility
        ),
        ("entry", "entry()", Some(Visibility::Public))
    );
    assert_eq!(changed.changes_in, [Facet::Flow]);
    let class = diff
        .changes
        .iter()
        .find(|row| row.kind == ChangeKind::Class)
        .unwrap();
    assert_eq!(class.id, changed.class_id.clone().unwrap());
    assert_eq!(class.entry_points[0].before, Some(Certainty::Direct));
    assert_eq!(class.entry_points[0].after, Some(Certainty::Direct));

    let before = snapshot(source, "possible");
    let after = snapshot(&source.replace("return;", "return 42;"), "direct");
    let mut before = before;
    let mut after = after;
    for graph in [&mut before, &mut after] {
        let flow = &mut graph.flow_inventory.as_mut().unwrap().functions[1];
        flow.span.end = graph.architecture.as_ref().unwrap().files[0]
            .content
            .rfind(';')
            .unwrap()
            + 1;
    }
    let diff = Comparison::from_graphs(before, after).unwrap();
    let changed = diff.changes.iter().find(|row| row.name == "run()").unwrap();
    assert_eq!(changed.entry_points[0].before, Some(Certainty::Possible));
    assert_eq!(changed.entry_points[0].after, Some(Certainty::Direct));
}

#[test]
fn unified_hunks_preserve_crlf_and_missing_final_newline() {
    let before = "alpha\r\nbeta\r\nend";
    let after = "alpha\r\nupdated\r\nend";
    let patch = source::patch(before, after);
    let hunk = &patch.hunks()[0];
    assert_eq!(hunk.old_range().start(), 1);
    assert_eq!(hunk.new_range().start(), 1);
    assert_eq!(source::changed_lines(&patch, true).collect::<Vec<_>>(), [2]);
    assert_eq!(
        source::changed_lines(&patch, false).collect::<Vec<_>>(),
        [2]
    );
    assert!(patch.to_string().contains("\\ No newline at end of file"));
    assert_eq!(hunk.lines()[1], diffy::Line::Delete("beta\r\n"));
    assert_eq!(hunk.lines()[2], diffy::Line::Insert("updated\r\n"));
}

#[test]
fn typescript_methods_use_saved_semantic_class_owners() {
    use serde_json::json;

    let node = |class: &str| {
        let base = json!(["<module>", "ClassDeclaration", class, ""]).to_string();
        let owner = json!([base, 0]).to_string();
        let base = json!([owner, "MethodDeclaration", "run", "()"]).to_string();
        let method = json!([base, 0]).to_string();
        Node {
            id: json!(["typescript", "@repo/tsconfig.json", "@repo/main.ts", method]).to_string(),
            language: "typescript".into(),
            project: "App".into(),
            build: "@repo/tsconfig.json".into(),
            file: "@repo/main.ts".into(),
            container: "main.ts".into(),
            label: "run".into(),
            signature: "()".into(),
            kind: "function".into(),
            ..Node::default()
        }
    };
    let a = node("First");
    let b = node("Second");
    let first = Class::from_node(&a).unwrap();
    let second = Class::from_node(&b).unwrap();
    assert_ne!(first.id(), second.id());
    assert_eq!(first.name(), "First");
    assert_eq!(second.name(), "Second");
    let historical = Node {
        id: "historical".into(),
        ..a.clone()
    };
    assert!(Class::from_node(&historical).is_none());

    let mut modified = a.clone();
    modified.body_unavailable = true;
    let before = GraphData {
        nodes: vec![a, b.clone()],
        ..GraphData::default()
    };
    let after = GraphData {
        nodes: vec![modified, b],
        ..GraphData::default()
    };
    let diff = Comparison::from_graphs(before, after).unwrap();
    assert_eq!(diff.changes.len(), 2);
    assert_eq!(diff.changes[0].name, "First");
    assert_eq!(
        diff.changes[1].class_id.as_deref(),
        Some(diff.changes[0].id.as_str())
    );
}

#[test]
fn class_graph_compares_directional_neighbor_calls_and_resolution_counts() {
    use crate::model::TargetResolution::{Direct, Possible, VirtualDispatch};

    let [before, after] = class_redirect_fixture();
    let [root, old_id, current_id, entry_id] =
        [0, 2, 3, 4].map(|index| Class::from_node(&before.nodes[index]).unwrap().id());
    let missing = BTreeSet::new();
    let old = Snapshot::new(&before, &missing).unwrap();
    let new = Snapshot::new(&after, &missing).unwrap();
    let graph = class_graph::graph(&old, &new, &root).unwrap();
    let class = graph.nodes.iter().find(|node| node.id == root).unwrap();
    assert_eq!(class.short_name.as_deref(), Some("OrderService"));
    assert_eq!(class.before_visibility, Some(Visibility::Internal));
    assert_eq!(class.after_visibility, Some(Visibility::Public));
    let link = |from: &str, to: &str| {
        graph
            .links
            .iter()
            .find(|link| link.from == from && link.to == to)
            .unwrap()
    };
    assert_eq!((graph.links.len(), graph.nodes.len()), (3, 4));
    assert_eq!(
        [link(&root, &old_id).status, link(&root, &current_id).status],
        [GraphChange::Removed, GraphChange::Added]
    );
    assert_eq!(link(&root, &current_id).after[&VirtualDispatch], 2);
    let incoming = link(&entry_id, &root);
    assert_eq!(incoming.status, GraphChange::Modified);
    assert_eq!(
        (
            incoming.before[&Direct],
            incoming.after[&Direct],
            incoming.after[&Possible]
        ),
        (1, 4, 2)
    );
    let unchanged = class_graph::graph(&old, &old, &root).unwrap();
    assert!(
        unchanged
            .links
            .iter()
            .all(|link| link.status == GraphChange::Unchanged)
    );
}

#[test]
fn class_graph_summarizes_within_class_calls_per_revision() {
    use crate::model::TargetResolution::{Direct, Possible};

    let [mut before, mut after] = class_redirect_fixture();
    let add = |graph: &mut GraphData, [from, to]: [u32; 2], kind: &str, certainty: &str, count| {
        graph.edges.push(Edge {
            from,
            to,
            kind: kind.into(),
            certainty: certainty.into(),
            count,
            provenance: String::new(),
            evidence: Vec::new(),
        });
    };
    add(&mut before, [4, 4], "call", "direct", 3);
    add(&mut before, [3, 3], "call", "direct", 8);
    add(&mut after, [4, 4], "call", "possible", 2);
    add(&mut after, [1, 0], "call", "direct", 4);
    add(&mut after, [1, 0], "reference", "direct", 50);

    let [root, current, caller] =
        [0, 3, 4].map(|index| Class::from_node(&before.nodes[index]).unwrap().id());
    let missing = BTreeSet::new();
    let old = Snapshot::new(&before, &missing).unwrap();
    let new = Snapshot::new(&after, &missing).unwrap();
    let graph = class_graph::graph(&old, &new, &root).unwrap();
    let node = |id: &str| graph.nodes.iter().find(|node| node.id == id).unwrap();
    let assert_counts = |id: &str, before, after| {
        let node = node(id);
        assert_eq!(
            node.before_within_class_calls, before,
            "Before counts for {id}"
        );
        assert_eq!(
            node.after_within_class_calls, after,
            "After counts for {id}"
        );
    };
    assert_counts(
        &root,
        BTreeMap::from([(Direct, 1)]),
        BTreeMap::from([(Direct, 5)]),
    );
    assert_counts(
        &caller,
        BTreeMap::from([(Direct, 3)]),
        BTreeMap::from([(Possible, 2)]),
    );
    assert_counts(&current, BTreeMap::new(), BTreeMap::new());
    assert!(graph.links.iter().all(|link| link.from != link.to));

    let legacy_node = serde_json::to_value(node(&current)).unwrap();
    assert!(legacy_node.get("before_within_class_calls").is_none());
    assert!(legacy_node.get("after_within_class_calls").is_none());
    assert_eq!(
        serde_json::from_value::<ClassNode>(legacy_node).unwrap(),
        *node(&current)
    );
}

#[test]
fn class_graph_expands_per_revision_without_switching_directions() {
    use crate::model::TargetResolution::Direct;

    let [mut before, after] = class_redirect_fixture();
    let [root, old_id, current_id, entry_id] =
        [0, 2, 3, 4].map(|index| Class::from_node(&before.nodes[index]).unwrap().id());
    let mut sibling = before.nodes[4].clone();
    sibling.id = "sibling".into();
    sibling.container = "Example.UnrelatedCallee".into();
    let sibling_id = Class::from_node(&sibling).unwrap().id();
    before.nodes.push(sibling);
    before.edges.extend([
        Edge {
            from: 3,
            to: 0,
            ..before.edges[1].clone()
        },
        Edge {
            from: 4,
            to: 5,
            ..before.edges[1].clone()
        },
        Edge {
            from: 3,
            to: 4,
            ..before.edges[1].clone()
        },
    ]);
    let missing = BTreeSet::new();
    let old = Snapshot::new(&before, &missing).unwrap();
    let new = Snapshot::new(&after, &missing).unwrap();
    let one = class_graph::graph(&old, &new, &root).unwrap();
    assert!(
        !one.links
            .iter()
            .any(|link| link.from == old_id && link.to == current_id)
    );
    let two = class_graph::graph_at_depth(&old, &new, &root, 2).unwrap();
    let chain = two
        .links
        .iter()
        .find(|link| link.from == old_id && link.to == current_id)
        .expect("depth two includes calls from an immediate callee");
    assert_eq!(
        (chain.before[&Direct], chain.status),
        (99, GraphChange::Removed)
    );
    let incoming = two
        .links
        .iter()
        .find(|link| link.from == current_id && link.to == entry_id);
    assert!(
        incoming.is_some(),
        "depth two includes callers of immediate callers"
    );
    let sibling = two.nodes.iter().find(|node| node.id == sibling_id);
    assert!(
        sibling.is_none(),
        "incoming paths do not switch to outgoing calls"
    );
    let deep = class_graph::graph_at_depth(&old, &new, &root, 64).unwrap();
    let cycle = deep
        .links
        .iter()
        .find(|link| link.from == current_id && link.to == root)
        .expect("a cycle retains its return call");
    assert_eq!((cycle.before[&Direct], deep.links.len()), (1, 7));
}

fn class_redirect_fixture() -> [GraphData; 2] {
    let source = "class OrderService {\nint limit = 10;\nvoid Entry() { Run(); }\nvoid Run() { return; }\n}\n";
    let mut before = snapshot(source, "direct");
    before.nodes[0].container_visibility = Some(Visibility::Internal);
    let neighbor = |id: &str, name: &str| Node {
        id: id.into(),
        label: id.into(),
        container: name.into(),
        ..before.nodes[0].clone()
    };
    let old = neighbor("old", "Example.LegacyTax");
    let current = neighbor("current", "Example.TaxService");
    let entry = neighbor("caller", "Example.Web");
    before.nodes.extend([old, current, entry]);
    let call = |from, to, certainty: &str, count| Edge {
        from,
        to,
        kind: "call".into(),
        certainty: certainty.into(),
        count,
        provenance: String::new(),
        evidence: Vec::new(),
    };
    before.edges.extend([
        call(0, 2, "direct", 1),
        call(4, 0, "direct", 1),
        call(4, 1, "possible", 2),
        Edge {
            kind: "reference".into(),
            ..call(4, 1, "direct", 10)
        },
        call(2, 3, "direct", 99),
    ]);
    let mut after = before.clone();
    after.nodes[0].container_visibility = Some(Visibility::Public);
    after.edges[1] = call(0, 3, "dispatch", 2);
    after.edges[2] = call(4, 0, "direct", 4);
    [before, after]
}

#[test]
fn class_graph_retains_declaration_only_class_and_distinguishes_absence() {
    let source = "class OrderService {\nint limit = 10;\nvoid Entry() { Run(); }\nvoid Run() { return; }\n}\n";
    let original = snapshot(source, "direct");
    let root = Class::from_node(&original.nodes[0]).unwrap().id();
    let mut declaration_only = original;
    declaration_only.nodes.clear();
    declaration_only.edges.clear();
    declaration_only.flow_inventory = None;
    declaration_only.entry_points = None;
    let removed = GraphData::default();
    let missing = BTreeSet::new();
    let old = Snapshot::new(&declaration_only, &missing).unwrap();
    let new = Snapshot::new(&removed, &missing).unwrap();
    let graph = class_graph::graph(&old, &new, &root).unwrap();
    assert_eq!(
        graph,
        ClassGraph {
            nodes: vec![ClassNode {
                id: root.clone(),
                name: "Example.OrderService".into(),
                short_name: Some("OrderService".into()),
                before_visibility: None,
                after_visibility: None,
                before: true,
                after: false,
                before_within_class_calls: BTreeMap::new(),
                after_within_class_calls: BTreeMap::new(),
                status: GraphChange::Removed,
            }],
            root: root.clone(),
            links: vec![],
        }
    );
    assert!(class_graph::graph(&new, &new, &root).is_none());
}
