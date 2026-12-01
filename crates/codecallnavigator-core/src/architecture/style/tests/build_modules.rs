use super::{graph, with_graph_data};
use crate::architecture::style::*;

#[test]
fn build_modules_is_a_serializable_style() {
    assert!(
        Style::ALL
            .into_iter()
            .any(|style| { serde_json::to_value(style).unwrap() == "build_modules" })
    );
}

#[test]
fn build_modules_groups_visible_classes_and_keeps_recorded_connections() {
    let graph = modules_with_relationships();
    let mode = Mode::Explicit {
        style: Style::BuildModules,
    };
    let report = evaluate(&graph, mode, Some(2));
    let groups = &report.groups;
    assert_eq!(groups.len(), 2);
    assert_ne!(groups[0].id, groups[1].id);
    assert_ne!(groups[0].label, groups[1].label);
    assert!(groups.iter().all(|group| group.roles.is_empty()));
    assert!(
        groups
            .iter()
            .flat_map(|group| &group.members)
            .any(|class| class.container == "Isolated")
    );
    assert_eq!(
        groups
            .iter()
            .map(|group| group.members.len())
            .sum::<usize>(),
        4
    );
    assert_eq!(report.evidence.len(), 2);
    let crossing = report
        .evidence
        .iter()
        .find(|edge| edge.to.container == "C")
        .unwrap();
    assert_eq!(crossing.from.container, "B");
    assert_ne!(crossing.from.build, crossing.to.build);
    assert_eq!(crossing.assessment, Assessment::Unclassified);
    assert_eq!(crossing.provenance, BTreeSet::from(["compiler".to_owned()]));
    assert!(!crossing.resolutions.contains(&TargetResolution::Direct));

    let filter = Filter {
        include_tests: true,
        include_generated: true,
        include_unavailable: true,
        ..Filter::default()
    };
    let expanded = evaluate_filtered(&graph, mode, Some(2), &filter);
    assert!(
        groups
            .iter()
            .zip(&expanded.groups)
            .all(|(original, expanded)| original.id == expanded.id)
    );
    assert_eq!(
        expanded
            .groups
            .iter()
            .map(|group| group.members.len())
            .sum::<usize>(),
        7
    );
    assert!(
        expanded
            .evidence
            .iter()
            .any(|edge| edge.to.container == "Test")
    );
}

#[test]
fn build_modules_auto_fallback_uses_unfiltered_production_ownership() {
    let graph = graph(&["A", "B", "Test"], &[]);
    let single_module = with_graph_data(graph, |data| {
        data.nodes[2].project = "tests".into();
        data.nodes[2].is_test = true;
    });
    let report = evaluate(&single_module, Mode::Auto, Some(1));
    assert_eq!(report.candidates.len(), 7);
    let ownership = report
        .candidates
        .iter()
        .find(|candidate| candidate.style == Style::BuildModules)
        .unwrap();
    assert!(!ownership.distinguishing_evidence);
    assert_eq!(report.selected, None);
    let two_modules = with_graph_data(single_module, |data| {
        data.nodes[1].project = "shipping".into();
        data.nodes[1].body_unavailable = true;
    });
    let hidden = evaluate(&two_modules, Mode::Auto, Some(1));
    assert_eq!(hidden.selected, Some(Style::BuildModules));
    assert_eq!(hidden.groups.len(), 1);
    let visible = evaluate_filtered(
        &two_modules,
        Mode::Auto,
        Some(1),
        &Filter {
            include_tests: true,
            include_unavailable: true,
            ..Filter::default()
        },
    );
    assert_eq!(visible.selected, hidden.selected);
    assert_eq!(visible.candidates, hidden.candidates);
    assert_eq!(visible.groups.len(), 3);
    let unavailable = evaluate(&two_modules, Mode::Auto, Some(2));
    assert_eq!(unavailable.selected, None);
    assert!(unavailable.candidates.is_empty());
}

fn modules_with_relationships() -> GraphIndex {
    with_graph_data(
        graph(
            &[
                "A",
                "B",
                "C",
                "Isolated",
                "Test",
                "Generated",
                "Unavailable",
            ],
            &[(0, 1, "call"), (1, 2, "call"), (2, 4, "call")],
        ),
        |data| {
            data.nodes[2].build = "another-build".into();
            data.nodes[4].build = "another-build".into();
            data.nodes[4].is_test = true;
            data.nodes[5].is_generated = true;
            data.nodes[6].body_unavailable = true;
            data.edges[1].certainty = "possible".into();
        },
    )
}
