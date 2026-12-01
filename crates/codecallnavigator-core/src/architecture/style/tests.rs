mod build_modules;

use super::*;
use crate::{
    architecture::{
        ArchitectureFacts, FACTS_VERSION, FileFacts, MethodDeclaration, TypeDeclaration,
    },
    model::{Edge, GraphData, Node},
};
use std::sync::Arc;

pub(super) fn graph(names: &[&str], edges: &[(u32, u32, &str)]) -> GraphIndex {
    let nodes = names
        .iter()
        .map(|name| {
            let namespace = name.rsplit_once('.').map_or("", |(namespace, _)| namespace);
            Node {
                id: name.to_string(),
                label: name.to_string(),
                file: format!("{name}.java"),
                language: "java".into(),
                build: "shop".into(),
                project: "orders".into(),
                namespace: namespace.into(),
                container: name.to_string(),
                visibility: Some(crate::model::Visibility::Public),
                container_visibility: Some(crate::model::Visibility::Public),
                ..Node::default()
            }
        })
        .collect();
    let edges = edges
        .iter()
        .map(|&(from, to, kind)| Edge {
            from,
            to,
            kind: kind.into(),
            certainty: "direct".into(),
            count: 1,
            provenance: "compiler".into(),
            evidence: Vec::new(),
        })
        .collect();
    GraphIndex::new(Arc::new(GraphData {
        nodes,
        edges,
        ..GraphData::default()
    }))
    .unwrap()
}

fn auto_assessment(report: &Report, style: Style) -> &AutoAssessment {
    report
        .candidates
        .iter()
        .find(|candidate| candidate.style == style)
        .unwrap()
        .auto_assessment
        .as_ref()
        .unwrap()
}

fn explicit(graph: &GraphIndex, style: Style) -> Report {
    evaluate(graph, Mode::Explicit { style }, None)
}

fn expect_style(graph: &GraphIndex, style: Style) -> Report {
    let report = explicit(graph, style);
    let candidate = &report.candidates[0];
    assert_eq!(report.selected, Some(style));
    assert!(candidate.distinguishing_evidence, "{style:?}: {report:#?}");
    assert!(candidate.supporting >= 3);
    report
}

fn expect_partial_and_unresolved(graph: &GraphIndex, style: Style, decisive: (u32, u32)) {
    let mut partial = (*graph.data).clone();
    partial
        .edges
        .retain(|edge| (edge.from, edge.to) != decisive);
    let partial = GraphIndex::new(Arc::new(partial)).unwrap();
    let report = explicit(&partial, style);
    assert!(!report.candidates[0].distinguishing_evidence);
    assert!(report.candidates[0].supporting > 0);

    let empty = GraphIndex::new(Arc::new(GraphData::default())).unwrap();
    let report = explicit(&empty, style);
    assert!(!report.candidates[0].distinguishing_evidence);
    assert!(report.groups.is_empty());
    assert!(report.evidence.is_empty());
}

fn package(namespace: &str, annotation: &str) -> FileFacts {
    FileFacts {
        build: "shop".into(),
        project: "orders".into(),
        language: "java".into(),
        file: format!("{namespace}/package-info.java"),
        namespaces: vec![namespace.into()],
        package_annotations: vec![annotation.into()],
        ..FileFacts::default()
    }
}

fn declare_graph(data: &mut GraphData) -> Vec<FileFacts> {
    data.nodes
        .iter()
        .map(|node| FileFacts {
            build: node.build.clone(),
            project: node.project.clone(),
            file: node.file.clone(),
            language: node.language.clone(),
            namespaces: vec![node.namespace.clone()],
            type_declarations: vec![TypeDeclaration {
                name: node.container.clone(),
                visibility: node.container_visibility,
                ..TypeDeclaration::default()
            }],
            ..FileFacts::default()
        })
        .collect()
}

fn assert_auto_outcome(graph: &GraphIndex, style: Style, selection: Option<Style>) {
    let report = evaluate(graph, Mode::Auto, Some(1));
    assert_eq!(report.selected, selection, "{style:?}: {report:#?}");
}

#[test]
fn modular_monolith_exposes_multiple_entries_and_internal_bypass() {
    let graph = graph(
        &[
            "checkout.application.CheckoutService",
            "inventory.api.StockApi",
            "inventory.internal.ReservationService",
            "inventory.internal.StockRepository",
            "inventory.api.CatalogApi",
            "billing.application.BillingService",
        ],
        &[
            (0, 1, "call"),
            (1, 2, "call"),
            (2, 3, "call"),
            (5, 4, "call"),
            (5, 3, "call"),
        ],
    );
    let report = expect_style(&graph, Style::ModularMonolith);
    expect_partial_and_unresolved(&graph, Style::ModularMonolith, (1, 2));
    let inventory = report
        .groups
        .iter()
        .find(|group| group.label == "inventory")
        .unwrap();
    assert_eq!(inventory.members.len(), 4);
    assert_eq!(inventory.entries.len(), 3);
    assert_eq!(report.candidates[0].conflicting, 1);
    assert!(report.evidence.iter().any(|link| {
        link.to.container.ends_with("StockRepository") && link.assessment == Assessment::Conflicting
    }));
    let mut data = (*graph.data).clone();
    data.nodes[1].namespace = "inventory.external.publiccontracts".into();
    data.nodes[1].container = "inventory.external.publiccontracts.StockAccess".into();
    data.nodes[2].namespace = "inventory.work.internal".into();
    data.nodes[2].container = "inventory.work.internal.ReservationService".into();
    data.architecture = Some(ArchitectureFacts {
        version: FACTS_VERSION,
        files: vec![
            package(
                "inventory",
                "org.springframework.modulith.ApplicationModule",
            ),
            package(
                "inventory.external.publiccontracts",
                "org.springframework.modulith.NamedInterface",
            ),
        ],
    });
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let report = expect_style(&graph, Style::ModularMonolith);
    let inventory = report
        .groups
        .iter()
        .find(|group| group.label == "inventory")
        .unwrap();
    assert_eq!(inventory.members.len(), 4);

    assert_declared_modules_auto(graph);
}

fn assert_declared_modules_auto(graph: GraphIndex) {
    let closed = with_graph_data(graph, |data| {
        let mut files = declare_graph(data);
        let spring_module = "org.springframework.modulith.ApplicationModule";
        for name in ["checkout", "inventory", "billing"] {
            files.push(FileFacts {
                application_module_open: Some(false),
                ..package(name, spring_module)
            });
        }
        files.push(package(
            "inventory.external.publiccontracts",
            "org.springframework.modulith.NamedInterface",
        ));
        files.push(package(
            "inventory.api",
            "org.springframework.modulith.NamedInterface",
        ));
        data.architecture = Some(ArchitectureFacts {
            version: FACTS_VERSION,
            files,
        });
    });
    let report = evaluate(&closed, Mode::Auto, Some(1));
    let assessment = auto_assessment(&report, Style::ModularMonolith);
    assert!(assessment.signature_complete);
    assert_eq!(assessment.violations.len(), 1);
    assert_eq!(report.selected, None);

    let open = with_graph_data_ref(&closed, |data| {
        let file = data
            .architecture
            .as_mut()
            .unwrap()
            .files
            .iter_mut()
            .find(|file| file.file == "inventory/package-info.java")
            .unwrap();
        file.application_module_open = Some(true);
    });
    assert_auto_outcome(&open, Style::ModularMonolith, Some(Style::ModularMonolith));

    let isolated = with_graph_data_ref(&closed, |data| {
        data.edges.retain(|edge| (edge.from, edge.to) != (5, 3));
    });
    assert_auto_outcome(
        &isolated,
        Style::ModularMonolith,
        Some(Style::ModularMonolith),
    );
    let disconnected = with_graph_data(isolated, |data| {
        data.edges
            .iter_mut()
            .find(|edge| (edge.from, edge.to) == (1, 2))
            .unwrap()
            .from = 4;
        data.edges.retain(|edge| (edge.from, edge.to) != (5, 4));
    });
    assert!(
        !auto_assessment(
            &evaluate(&disconnected, Mode::Auto, Some(1)),
            Style::ModularMonolith
        )
        .signature_complete
    );
}

#[test]
fn bounded_context_requires_models_and_a_translated_contract() {
    let graph = graph(
        &[
            "sales.domain.SalesOrder",
            "sales.api.OrderSnapshotApi",
            "billing.domain.Invoice",
            "billing.application.InvoiceService",
            "billing.translation.SalesOrderTranslator",
            "billing.api.BillingApi",
        ],
        &[
            (1, 0, "call"),
            (3, 2, "call"),
            (3, 4, "call"),
            (4, 1, "call"),
            (5, 3, "call"),
            (3, 0, "call"),
        ],
    );
    let report = expect_style(&graph, Style::BoundedContext);
    expect_partial_and_unresolved(&graph, Style::BoundedContext, (4, 1));
    assert_eq!(report.groups.len(), 2);
    assert_eq!(report.candidates[0].conflicting, 1);
    let unrelated = explicit(&graph, Style::Hexagonal);
    assert!(!unrelated.candidates[0].distinguishing_evidence);

    let typed = with_graph_data_ref(&graph, |data| {
        let mut files = declare_graph(data);
        files[4].type_declarations[0]
            .methods
            .push(MethodDeclaration {
                name: data.nodes[4].label.clone(),
                parameter_types: vec![data.nodes[2].container.clone()],
                return_type: Some(data.nodes[1].container.clone()),
                ..MethodDeclaration::default()
            });
        data.architecture = Some(ArchitectureFacts {
            version: FACTS_VERSION,
            files,
        });
    });
    let report = evaluate(&typed, Mode::Auto, Some(1));
    let assessment = auto_assessment(&report, Style::BoundedContext);
    assert!(assessment.signature_complete);
    assert_eq!(assessment.violations.len(), 1);
    let clean = with_graph_data(typed, |data| {
        data.edges.retain(|edge| (edge.from, edge.to) != (3, 0));
    });
    assert_auto_outcome(&clean, Style::BoundedContext, Some(Style::BoundedContext));
    assert!(
        !auto_assessment(
            &evaluate(&graph, Mode::Auto, Some(1)),
            Style::BoundedContext
        )
        .signature_complete
    );
}

#[test]
fn vertical_slices_do_not_claim_shared_dependencies() {
    let graph = graph(
        &[
            "features.place.PlaceEndpoint",
            "features.place.PlaceHandler",
            "features.place.PlacePricing",
            "features.get.GetEndpoint",
            "features.get.GetHandler",
            "features.get.GetQuery",
            "shared.OrdersDb",
        ],
        &[
            (0, 1, "call"),
            (1, 2, "call"),
            (1, 6, "call"),
            (3, 4, "call"),
            (4, 5, "call"),
            (5, 6, "call"),
        ],
    );
    let report = expect_style(&graph, Style::VerticalSlice);
    expect_partial_and_unresolved(&graph, Style::VerticalSlice, (4, 5));
    assert_eq!(report.groups.len(), 2);
    assert!(report.groups.iter().all(|group| group.members.len() == 3));
    assert_eq!(report.candidates[0].unclassified, 2);

    let self_contained = with_graph_data_ref(&graph, |data| {
        data.edges
            .retain(|edge| matches!((edge.from, edge.to), (0, 1) | (3, 4)));
    });
    assert_auto_outcome(
        &self_contained,
        Style::VerticalSlice,
        Some(Style::VerticalSlice),
    );
    let incomplete = with_graph_data_ref(&self_contained, |data| {
        data.edges.pop();
    });
    assert_auto_outcome(&incomplete, Style::VerticalSlice, None);
    let crossing = with_graph_data(self_contained, |data| {
        let mut edge = data.edges[0].clone();
        edge.from = 1;
        edge.to = 4;
        data.edges.push(edge);
    });
    let report = evaluate(&crossing, Mode::Auto, Some(1));
    assert_eq!(report.selected, None);
    assert_eq!(
        auto_assessment(&report, Style::VerticalSlice)
            .violations
            .len(),
        1
    );
}

#[test]
fn layered_shape_requires_repeated_flows() {
    let graph = graph(
        &[
            "web.OrderController",
            "services.OrderService",
            "persistence.OrderRepository",
            "web.CustomerController",
            "services.CustomerService",
            "persistence.CustomerRepository",
        ],
        &[
            (0, 1, "call"),
            (1, 2, "call"),
            (3, 4, "call"),
            (4, 5, "call"),
        ],
    );
    let report = expect_style(&graph, Style::Layered);
    expect_partial_and_unresolved(&graph, Style::Layered, (3, 4));
    assert_eq!(report.groups.len(), 3);
    assert_eq!(report.candidates[0].score, 10_000);
    let possible = with_graph_data_ref(&graph, |data| {
        for edge in &mut data.edges {
            edge.certainty = "possible".into();
        }
    });
    let automatic = evaluate(&possible, Mode::Auto, Some(1));
    assert_eq!(automatic.selected, None);
    assert!(!auto_assessment(&automatic, Style::Layered).signature_complete);

    let upward = with_graph_data_ref(&graph, |data| {
        let mut edge = data.edges[0].clone();
        edge.from = 2;
        edge.to = 1;
        data.edges.push(edge);
    });
    let automatic = evaluate(&upward, Mode::Auto, Some(1));
    assert_eq!(automatic.selected, None);
    assert_eq!(
        auto_assessment(&automatic, Style::Layered).violations.len(),
        1
    );

    let open_layer = with_graph_data_ref(&graph, |data| {
        let mut edge = data.edges[0].clone();
        edge.to = 2;
        data.edges.push(edge);
    });
    let automatic = evaluate(&open_layer, Mode::Auto, Some(1));
    assert_eq!(automatic.selected, Some(Style::Layered));
    assert!(automatic.evidence.iter().any(|connection| {
        connection.from.container == "web.OrderController"
            && connection.to.container == "persistence.OrderRepository"
            && connection.assessment == Assessment::Unclassified
    }));
    let multi_module = with_graph_data(graph, |data| {
        data.nodes[2].project = "persistence".into();
        data.nodes[5].project = "persistence".into();
    });
    let automatic = evaluate(&multi_module, Mode::Auto, Some(1));
    assert_eq!(automatic.selected, Some(Style::Layered));
    assert!(automatic.candidates.iter().any(|candidate| {
        candidate.style == Style::BuildModules && candidate.distinguishing_evidence
    }));
    assert!(!evaluate(&multi_module, Mode::Auto, None).auto_available);
    assert_eq!(evaluate(&multi_module, Mode::Auto, Some(2)).selected, None);
}

#[test]
fn clean_shape_requires_inward_contract_and_domain_use() {
    let graph = graph(
        &[
            "web.OrdersController",
            "application.PlaceOrder",
            "domain.Order",
            "application.PlaceOrderOutput",
            "adapters.JsonPresenter",
        ],
        &[
            (0, 1, "call"),
            (1, 2, "call"),
            (1, 3, "call"),
            (4, 3, "implements"),
        ],
    );
    let report = expect_style(&graph, Style::CleanOnion);
    expect_partial_and_unresolved(&graph, Style::CleanOnion, (4, 3));
    assert_eq!(report.groups.len(), 3);
    assert!(!explicit(&graph, Style::Hexagonal).candidates[0].distinguishing_evidence);

    let typed = with_graph_data_ref(&graph, |data| {
        let mut files = declare_graph(data);
        files[4].type_declarations[0]
            .implemented_types
            .push(data.nodes[3].container.clone());
        data.architecture = Some(ArchitectureFacts {
            version: FACTS_VERSION,
            files,
        });
    });
    assert_auto_outcome(&typed, Style::CleanOnion, Some(Style::CleanOnion));
    let disconnected = with_graph_data_ref(&typed, |data| {
        data.edges[2].from = 0;
    });
    assert_auto_outcome(&disconnected, Style::CleanOnion, None);
    let outward = with_graph_data(typed, |data| {
        let mut edge = data.edges[0].clone();
        edge.from = 1;
        edge.to = 4;
        data.edges.push(edge);
    });
    assert_eq!(
        auto_assessment(&evaluate(&outward, Mode::Auto, Some(1)), Style::CleanOnion)
            .violations
            .len(),
        1
    );
}

#[test]
fn hexagonal_shape_uses_compiler_implemented_types() {
    let graph = graph(
        &[
            "adapters.in.OrderController",
            "application.ports.in.PlaceOrder",
            "application.PlaceOrderService",
            "application.ports.out.OrderStore",
            "adapters.out.PostgresOrderStore",
        ],
        &[(0, 1, "call"), (2, 3, "call")],
    );
    let mut data = (*graph.data).clone();
    data.architecture = Some(ArchitectureFacts {
        version: FACTS_VERSION,
        files: data
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| FileFacts {
                build: node.build.clone(),
                project: node.project.clone(),
                file: node.file.clone(),
                language: node.language.clone(),
                names: vec![node.container.clone()],
                type_declarations: vec![TypeDeclaration {
                    name: node.container.clone(),
                    implemented_types: match index {
                        2 => vec![data.nodes[1].container.clone()],
                        4 => vec![data.nodes[3].container.clone()],
                        _ => Vec::new(),
                    },
                    ..TypeDeclaration::default()
                }],
                ..FileFacts::default()
            })
            .collect(),
    });
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let report = expect_style(&graph, Style::Hexagonal);
    expect_partial_and_unresolved(&graph, Style::Hexagonal, (0, 1));
    assert_eq!(report.groups.len(), 3);
    assert!(
        report
            .evidence
            .iter()
            .any(|link| link.kind == ConnectionKind::Implementation
                && link.to.container.ends_with("OrderStore")
                && link.assessment == Assessment::Supporting)
    );

    assert_declaration_only_port(&graph);
    assert_multi_type_ownership(&graph);
    assert_ambiguous_target_stays_unresolved(&graph);

    assert_connected_hexagonal_auto(graph);
}

fn assert_connected_hexagonal_auto(graph: GraphIndex) {
    let concrete_ingress = with_graph_data_ref(&graph, |data| {
        data.edges[0].to = 2;
    });
    assert_auto_outcome(&concrete_ingress, Style::Hexagonal, Some(Style::Hexagonal));
    assert_auto_outcome(&graph, Style::Hexagonal, None);
    let outward = with_graph_data(concrete_ingress, |data| {
        let mut edge = data.edges[0].clone();
        edge.from = 2;
        edge.to = 4;
        data.edges.push(edge);
    });
    let report = evaluate(&outward, Mode::Auto, Some(1));
    assert_eq!(report.selected, None);
    assert_eq!(
        auto_assessment(&report, Style::Hexagonal).violations.len(),
        1
    );
}

fn assert_declaration_only_port(graph: &GraphIndex) {
    let mut data = (*graph.data).clone();
    let port = data.nodes[3].container.clone();
    data.nodes[3].is_test = true;
    data.edges.retain(|edge| edge.to != 3);
    let declarations = &mut data.architecture.as_mut().unwrap().files[2].type_declarations;
    declarations[0].referenced_types.push(port.clone());
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let report = expect_style(&graph, Style::Hexagonal);
    assert!(
        report
            .groups
            .iter()
            .any(|group| group.members.iter().any(|member| member.container == port))
    );
    assert!(
        report
            .evidence
            .iter()
            .all(|link| { link.to.container != port || link.kind != ConnectionKind::Call })
    );
}

fn assert_multi_type_ownership(graph: &GraphIndex) {
    let mut data = (*graph.data).clone();
    let source = data
        .architecture
        .as_mut()
        .unwrap()
        .files
        .last_mut()
        .unwrap();
    source.type_declarations.push(TypeDeclaration {
        name: "adapters.out.UnrelatedAdapter".into(),
        ..TypeDeclaration::default()
    });
    let attributed_java = GraphIndex::new(Arc::new(data.clone())).unwrap();
    assert!(explicit(&attributed_java, Style::Hexagonal).candidates[0].distinguishing_evidence);
    let source = data
        .architecture
        .as_mut()
        .unwrap()
        .files
        .last_mut()
        .unwrap();
    source.language = "typescript".into();
    let ambiguous_ts = GraphIndex::new(Arc::new(data)).unwrap();
    assert!(!explicit(&ambiguous_ts, Style::Hexagonal).candidates[0].distinguishing_evidence);
}

fn assert_ambiguous_target_stays_unresolved(graph: &GraphIndex) {
    let mut data = (*graph.data).clone();
    let facts = data.architecture.as_mut().unwrap();
    let mut duplicate = facts.files[3].clone();
    duplicate.project = "another-module".into();
    duplicate.file = "duplicate/OrderStore.java".into();
    facts.files.push(duplicate);
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let report = explicit(&graph, Style::Hexagonal);
    assert!(!report.candidates[0].distinguishing_evidence);
    assert!(report.gaps.iter().any(|gap| gap.contains("ambiguous")));
    assert!(report.evidence.iter().all(|link| {
        !link.to.container.ends_with("OrderStore") || link.kind != ConnectionKind::Implementation
    }));
}

#[test]
fn reordered_edges_and_duplicate_call_sites_do_not_change_assessment() {
    let graph = graph(
        &[
            "web.FirstController",
            "web.SecondController",
            "services.Service",
            "persistence.Repository",
        ],
        &[(0, 2, "call"), (1, 2, "call"), (2, 3, "call")],
    );
    let before = evaluate(&graph, Mode::Auto, Some(1));
    let mut data = (*graph.data).clone();
    data.edges.push(data.edges[0].clone());
    data.edges.reverse();
    let reordered = GraphIndex::new(Arc::new(data)).unwrap();
    assert_eq!(before, evaluate(&reordered, Mode::Auto, Some(1)));
    assert_eq!(before.selected, Some(Style::Layered));

    let reordered_nodes = with_graph_data(reordered, |data| {
        data.nodes.reverse();
        let last_node = (data.nodes.len() - 1) as u32;
        for edge in &mut data.edges {
            edge.from = last_node - edge.from;
            edge.to = last_node - edge.to;
        }
    });
    assert_eq!(before, evaluate(&reordered_nodes, Mode::Auto, Some(1)));
}

#[test]
fn auto_abstains_when_two_eligible_candidates_are_too_close() {
    let candidate = |style, covered_entries| Candidate {
        style,
        score: 10_000,
        supporting: 1,
        conflicting: 0,
        unclassified: 0,
        distinguishing_evidence: true,
        auto_assessment: Some(AutoAssessment {
            signature_complete: true,
            covered_entries,
            total_entries: 3,
            ..AutoAssessment::default()
        }),
    };
    let layered = candidate(Style::Layered, 2);
    let slice = candidate(Style::VerticalSlice, 1);
    assert_eq!(
        select_winner(std::slice::from_ref(&layered)),
        Ok(Style::Layered)
    );
    assert!(
        select_winner(std::slice::from_ref(&slice))
            .unwrap_err()
            .contains("half")
    );
    assert!(
        select_winner(&[layered, slice])
            .unwrap_err()
            .contains("Multiple")
    );
}

pub(super) fn with_graph_data(graph: GraphIndex, edit: impl FnOnce(&mut GraphData)) -> GraphIndex {
    with_graph_data_ref(&graph, edit)
}

fn with_graph_data_ref(graph: &GraphIndex, edit: impl FnOnce(&mut GraphData)) -> GraphIndex {
    let mut data = (*graph.data).clone();
    edit(&mut data);
    GraphIndex::new(Arc::new(data)).unwrap()
}

#[test]
fn declared_functional_core_preserves_confidence_and_reports_partial_roles() {
    let source = graph(
        &["Entry", "Decision", "PossibleEntry", "Mixed", "MixedPart"],
        &[(0, 1, "call"), (1, 0, "call"), (2, 1, "call")],
    );
    let mut data = (*source.data).clone();
    for (node, path) in data.nodes.iter_mut().zip([
        "/repo/shell/Entry.java",
        "/repo/core/Decision.java",
        "/repo/shell/PossibleEntry.java",
        "/repo/core/Mixed.java",
        "/repo/shell/Mixed.java",
    ]) {
        node.file = path.into();
    }
    data.nodes[4].container = "Mixed".into();
    data.edges[2].certainty = "possible".into();
    let graph = GraphIndex::new(Arc::new(data)).unwrap();
    let roles =
        RoleDeclaration::parse(b"version: 1\ncore: [core, unused]\nshell: [shell, core/overlap]");
    let report = evaluate_saved(
        &graph,
        Mode::Explicit {
            style: Style::FunctionalCoreImperativeShell,
        },
        &Filter::default(),
        SavedAnalysis {
            selected_sources: Some(1),
            functional_core: Some((&roles, std::path::Path::new("/repo"))),
        },
    );
    assert_eq!(report.selected, Some(Style::FunctionalCoreImperativeShell));
    assert_eq!(report.message, "Declared roles · purity unverified");
    assert_eq!(
        report
            .groups
            .iter()
            .map(|group| group.members.len())
            .sum::<usize>(),
        3
    );
    assert_eq!(
        report
            .evidence
            .iter()
            .map(|link| link.assessment)
            .collect::<Vec<_>>(),
        [
            Assessment::Conflicting,
            Assessment::Supporting,
            Assessment::Unclassified
        ],
    );
    for expected in ["unused", "overlaps", "Mixed"] {
        assert!(
            report.gaps.iter().any(|gap| gap.contains(expected)),
            "{report:#?}"
        );
    }
    assert!(matches!(
        RoleDeclaration::parse(b"version: 1\ncore: [../core]\nshell: [shell]"),
        RoleDeclaration::Invalid
    ));
}

#[test]
fn functional_core_auto_requires_a_bound_deterministic_result_and_entry_coverage() {
    use crate::architecture::EffectSite;

    let effect = EffectSite {
        reason: "Console output".into(),
        line: 2,
        column: 3,
    };
    let mut data = effect_fixture(effect.clone());
    let detect = |data: &GraphData| {
        evaluate(
            &GraphIndex::new(Arc::new(data.clone())).unwrap(),
            Mode::Auto,
            Some(1),
        )
    };
    let style = Style::FunctionalCoreImperativeShell;
    let matched = detect(&data);
    assert_eq!(matched.selected, Some(style), "{matched:#?}");
    assert_eq!(auto_assessment(&matched, style).covered_entries, 1);
    data.entry_points
        .as_mut()
        .unwrap()
        .application_starts
        .extend(["OtherEntry".into(), "MoreEntry".into()]);
    let sparse = detect(&data);
    assert_ne!(sparse.selected, Some(style));
    assert!(auto_assessment(&sparse, style).signature_complete);
    assert!(!auto_assessment(&sparse, style).covered());

    let leaf = data.architecture.as_mut().unwrap().files[2].type_declarations[0].methods[0]
        .effect
        .as_mut()
        .unwrap();
    leaf.unknowns.push(effect);
    let unknown = detect(&data);
    assert!(
        !auto_assessment(&unknown, style).signature_complete,
        "{unknown:#?}"
    );
}

fn effect_fixture(effect: crate::architecture::EffectSite) -> GraphData {
    use crate::{architecture::MethodEffect, model::EntryPoints};

    let source = graph(
        &[
            "Program",
            "Pricing",
            "Arithmetic",
            "OtherEntry",
            "MoreEntry",
        ],
        &[],
    );
    let mut data = (*source.data).clone();
    for node in &mut data.nodes {
        node.language = "csharp".into();
        node.signature = node.id.clone();
    }
    let mut files = declare_graph(&mut data);
    for (index, file) in files.iter_mut().enumerate() {
        let node = &data.nodes[index];
        file.type_declarations[0].methods.push(MethodDeclaration {
            name: node.label.clone(),
            symbol: Some(node.signature.clone()),
            effect: Some(match index {
                0 => MethodEffect {
                    known_effects: vec![effect.clone()],
                    project_symbols: vec!["Pricing".into()],
                    submitted_symbols: vec!["Pricing".into()],
                    ..Default::default()
                },
                1 => MethodEffect {
                    project_symbols: vec!["Arithmetic".into()],
                    ..Default::default()
                },
                _ => MethodEffect::default(),
            }),
            ..Default::default()
        });
    }
    data.architecture = Some(ArchitectureFacts {
        version: FACTS_VERSION,
        files,
    });
    data.entry_points = Some(EntryPoints {
        application_starts: vec!["Program".into()],
        ..Default::default()
    });
    data
}
