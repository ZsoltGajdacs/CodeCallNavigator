//! Compiler-bound Java HTTP routes and saved entry-point queries.
#[path = "support/java.rs"]
mod support;
use codecallnavigator::{
    model::GraphData,
    query::{
        self, EntryPointCatalog, EntryPointFocusResult, EntryPointKind, EntryPointSearch,
        EntryPointSelection,
    },
};
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

#[test]
#[ignore = "requires pinned Java analyzer, Maven, JDK25 and cached Spring Web6.2.5"]
fn spring_http_routes_keep_compiler_qualified_handlers_and_constraint_blockers() {
    let directory = support::fixture("spring-events");
    if let Some(command) = std::env::var_os("CODECALLNAVIGATOR_TEST_MAVEN") {
        support::install_wrapper(directory.path(), &std::path::PathBuf::from(command));
    }
    let graph = support::run(vec![support::target(directory.path(), "maven")]).unwrap();
    let facts = graph
        .boundaries
        .as_ref()
        .expect("Spring HTTP inventory is required");
    assert_eq!(facts.routes.len(), 8);
    let supported = facts
        .routes
        .iter()
        .filter(|route| route.restrictions.is_empty())
        .map(|route| (route.path.as_deref().unwrap(), route.methods.join(",")))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        supported,
        BTreeSet::from([
            ("/api/items", "GET,HEAD".into()),
            ("/api/items/{id}", "GET,HEAD".into()),
            ("/api/items", "POST".into()),
            ("/api/health", "GET,HEAD".into()),
            ("/api/constrained", "GET,HEAD".into())
        ])
    );
    let blockers = facts
        .routes
        .iter()
        .filter(|route| !route.restrictions.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(blockers.len(), 3);
    assert_eq!(
        blockers
            .iter()
            .filter(|route| route.path.as_deref() == Some("/api/ambiguous"))
            .count(),
        2
    );
    assert_eq!(
        blockers
            .iter()
            .filter(|route| route.path.as_deref() == Some("/api/constrained"))
            .count(),
        1
    );
    for route in &facts.routes {
        assert_eq!(route.framework, "spring");
        assert_eq!(route.application, "codecallnavigator.fixture:spring-events");
        let symbol = route.symbol.as_ref().unwrap();
        assert!(graph.nodes.iter().any(|node| &node.id == symbol));
        assert!(
            graph
                .entry_points
                .as_ref()
                .unwrap()
                .framework_entries
                .contains(symbol)
        );
        assert!(route.site.span.is_some());
        assert!(!symbol.contains(":pretend("));
    }
    graph.validate().unwrap();
}

#[test]
#[ignore = "requires pinned Java analyzer, Maven, JDK25 and cached Spring Web6.2.5"]
fn spring_http_unknown_composed_inherited_and_pattern_routes_remain_blockers() {
    let directory = support::fixture("spring-events");
    if let Some(command) = std::env::var_os("CODECALLNAVIGATOR_TEST_MAVEN") {
        support::install_wrapper(directory.path(), &std::path::PathBuf::from(command));
    }
    std::fs::write(
        directory
            .path()
            .join("src/main/java/fixture/spring/http/UnsupportedRoutes.java"),
        r#"package fixture.spring.http;
import java.lang.annotation.*;
import org.springframework.web.bind.annotation.*;
class Parent { @GetMapping("/inherited") public void inherited() {} }
@RestController class Child extends Parent {}
@Target(ElementType.METHOD) @Retention(RetentionPolicy.RUNTIME)
@RequestMapping(path="/composed", method=RequestMethod.GET) @interface CustomRoute {}
@RestController class Other {
    @CustomRoute public void composed() {}
    @GetMapping("/wild/**") public void wildcard() {}
    @GetMapping("${api.route}") public void property() {}
}
@RestController @RequestMapping(path="/class", headers="X-Mode=special")
class ClassConstraint { @GetMapping("/endpoint") public void endpoint() {} }
"#,
    )
    .unwrap();
    let graph = support::run(vec![support::target(directory.path(), "maven")]).unwrap();
    let routes = &graph.boundaries.as_ref().unwrap().routes;
    assert_eq!(
        routes.len(),
        13,
        "Every unsupported attributed route remains represented"
    );
    let reasons = routes
        .iter()
        .flat_map(|route| route.restrictions.iter())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    for reason in [
        "spring.inherited_method_mapping",
        "spring.composed_mapping",
        "spring.path_pattern",
        "spring.unresolved_path",
        "spring.headers:X-Mode=special",
    ] {
        assert!(reasons.contains(reason), "Missing {reason}");
    }
    assert_eq!(
        routes.iter().filter(|route| route.path.is_none()).count(),
        3
    );
    assert!(
        routes.iter().any(
            |route| route.path.as_deref() == Some("/wild/**") && !route.restrictions.is_empty()
        )
    );
}

#[test]
#[ignore = "requires the Java analyzer, Maven, JDK 25 and the pinned JAX-RS API dependencies"]
fn jax_rs_routes_bind_across_maven_modules_and_round_trip_saved_generation() {
    let directory = support::fixture("jax-rs");
    let project = directory.path().canonicalize().unwrap();
    if let Some(command) = std::env::var_os("CODECALLNAVIGATOR_TEST_MAVEN") {
        support::install_wrapper(&project, &PathBuf::from(command));
    }
    let library = tempfile::tempdir().unwrap();
    let command = || engine_command(library.path());
    analyze_maven(command(), &project);

    let snapshot = query_cli(command(), &project, None, query::Query::Snapshot);
    let generation = snapshot.generation.unwrap();
    let graph: GraphData = serde_json::from_value(snapshot.result.unwrap()).unwrap();
    assert_saved_jax_rs_routes(&graph);
    assert_saved_java_method_dependency(&graph);
    assert_layered_architecture(command(), &project, &generation);

    let entry_query = |selection| {
        query_cli(
            command(),
            &project,
            Some(&generation),
            query::Query::EntryPoints {
                selection,
                filter: Default::default(),
            },
        )
        .result
        .unwrap()
    };
    let catalog: EntryPointCatalog =
        serde_json::from_value(entry_query(EntryPointSelection::Catalog {
            offset: 0,
            limit: 6,
        }))
        .unwrap();
    assert_jax_rs_catalog(&graph, &catalog);

    let search: EntryPointSearch =
        serde_json::from_value(entry_query(EntryPointSelection::Search {
            text: "M-SEARCH /modern/query/{term}".into(),
            offset: 0,
            limit: 6,
        }))
        .unwrap();
    assert_eq!(search.hits.len(), 1);
    let entry_symbol = |name| {
        &catalog
            .rows
            .iter()
            .find(|row| row.entry.name == name)
            .unwrap()
            .entry
            .symbol
    };
    assert_eq!(
        &search.hits[0].entry.symbol,
        entry_symbol("M-SEARCH /modern/query/{term}")
    );
    let root = entry_symbol("GET /legacy/{id}");
    let focused: EntryPointFocusResult =
        serde_json::from_value(entry_query(EntryPointSelection::Focus {
            symbol: root.clone(),
            depth: 1,
            witness: Vec::new(),
        }))
        .unwrap();
    assert_legacy_focus(&graph, focused, root);
}

fn assert_saved_java_method_dependency(graph: &GraphData) {
    let service = graph
        .architecture
        .as_ref()
        .unwrap()
        .files
        .iter()
        .flat_map(|file| &file.type_declarations)
        .find(|declaration| declaration.name == "fixture.jaxrs.server.services.LookupService")
        .unwrap();
    let read = service
        .methods
        .iter()
        .find(|method| method.name == "read")
        .unwrap();
    assert_eq!(
        read.called_types,
        ["fixture.jaxrs.server.persistence.LookupRepository"]
    );
}

fn assert_layered_architecture(command: Command, project: &Path, generation: &str) {
    use codecallnavigator::architecture::style::{Mode, Report, Style};
    let response = query_cli(
        command,
        project,
        Some(generation),
        query::Query::ArchitectureBoundaries {
            mode: Mode::Auto,
            selection: query::ArchitectureBoundarySelection::Overview,
            filter: None,
        },
    );
    let report: Report = serde_json::from_value(response.result.unwrap()).unwrap();
    assert_eq!(report.selected, Some(Style::Layered), "{report:?}");
    let layered = report
        .candidates
        .iter()
        .find(|candidate| candidate.style == Style::Layered)
        .unwrap();
    let assessment = layered.auto_assessment.as_ref().unwrap();
    assert!(assessment.signature_complete);
    assert_eq!(
        (assessment.covered_entries, assessment.total_entries),
        (2, 2)
    );
}

fn assert_legacy_focus(graph: &GraphData, result: EntryPointFocusResult, root: &str) {
    let focus = result.focus.unwrap();
    let format_id = graph
        .nodes
        .iter()
        .find(|node| node.label == "formatId")
        .unwrap();
    assert_eq!(focus.entry.symbol, root);
    assert!(
        focus
            .edges
            .iter()
            .any(|edge| edge.from == root && edge.to == format_id.id)
    );
}

fn assert_saved_jax_rs_routes(graph: &GraphData) {
    let routes = graph.boundaries.as_ref().unwrap().routes.as_slice();
    assert_eq!(routes.len(), 2);
    for route in routes {
        assert_eq!(route.framework, "jax_rs");
        assert!(route.application.ends_with(":jax-rs-server"));
        assert!(route.site.file.contains("/server/src/main/"));
        assert!(route.site.span.is_some());
    }
}

fn assert_jax_rs_catalog(graph: &GraphData, catalog: &EntryPointCatalog) {
    assert!(catalog.metadata_available);
    assert_eq!(catalog.total_rows, 2);
    let symbols = catalog
        .rows
        .iter()
        .map(|row| {
            assert_eq!(row.entry.kind, EntryPointKind::Http);
            let node = graph
                .nodes
                .iter()
                .find(|node| node.id == row.entry.symbol)
                .unwrap();
            assert!(!node.body_unavailable);
            (row.entry.name.as_str(), node.signature.as_str())
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        symbols,
        BTreeSet::from([
            (
                "GET /legacy/{id}",
                "fixture.jaxrs.server.LegacyHandler:lookup(java.lang.String) -> java.lang.String"
            ),
            (
                "M-SEARCH /modern/query/{term}",
                "fixture.jaxrs.server.ModernHandler:lookup(java.lang.String) -> java.lang.String"
            ),
        ]),
    );
}

fn engine_command(library: &Path) -> Command {
    let engine = std::env::var_os("CODECALLNAVIGATOR_TEST_ENGINE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_BIN_EXE_codecallnavigator"))
                .with_file_name("codecallnavigator-engine")
        });
    let mut command = Command::new(engine);
    command.env("CODECALLNAVIGATOR_GRAPH_LIBRARY", library);
    command
}

fn analyze_maven(mut command: Command, project: &Path) {
    successful_stdout(
        command
            .args(["analyze", "--project"])
            .arg(project)
            .arg("pom.xml")
            .output()
            .unwrap(),
    );
}

fn successful_stdout(output: Output) -> Vec<u8> {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    output.stdout
}

fn query_cli(
    mut command: Command,
    project: &Path,
    generation: Option<&str>,
    operation: query::Query,
) -> query::Response {
    let mut child = command
        .arg("query")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let request = query::Request {
        version: query::VERSION,
        project: project.into(),
        roots: Vec::new(),
        expected_generation: generation.map(str::to_owned),
        query: operation,
    };
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&request).unwrap())
        .unwrap();
    let reply: query::Response =
        serde_json::from_slice(&successful_stdout(child.wait_with_output().unwrap())).unwrap();
    assert!(reply.error.is_none(), "{reply:?}");
    if let Some(generation) = generation {
        assert_eq!(reply.generation.as_deref(), Some(generation));
    }
    reply
}
