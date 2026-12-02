//! Real build-tool coverage for duplicate definitions and caller compile contexts.
#[path = "support/reactive_maven.rs"]
mod reactive_maven;
#[path = "support/java.rs"]
mod support;
use codecallnavigator::{
    fingerprint,
    flow::{self, ExecutionTiming, FlowChart, InvocationDispatch, SourceSpan},
    model::{GraphData, Node, RelationshipKind, TargetResolution},
    store::SqliteStore,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
};
use support::{fixture, install_wrapper, run, target};

fn symbol<'a>(graph: &'a GraphData, owner: (&str, &str), method: &str) -> &'a Node {
    let signature = format!("duplicate.{method}()");
    graph
        .nodes
        .iter()
        .find(|node| {
            node.project.ends_with(owner.0)
                && node.signature.starts_with(&signature)
                && node.id.contains(&format!("\"{}\"]|", owner.1))
        })
        .unwrap_or_else(|| panic!("Missing {owner:?}/{method}"))
}

fn assert_call(graph: &GraphData, caller: &Node, target: &Node) {
    let from = graph
        .nodes
        .iter()
        .position(|node| node.id == caller.id)
        .unwrap() as u32;
    let to = graph
        .nodes
        .iter()
        .position(|node| node.id == target.id)
        .unwrap() as u32;
    assert!(
        graph
            .edges
            .iter()
            .any(|edge| edge.from == from && edge.to == to),
        "Missing {} -> {}",
        caller.id,
        target.id
    );
    let count = graph
        .edges
        .iter()
        .filter(|edge| {
            edge.from == from && graph.nodes[edge.to as usize].container == target.container
        })
        .count();
    assert_eq!(count, 1, "Duplicate or incorrectly resolved call");
}

fn assert_module_calls(graph: &GraphData, reversed: bool) {
    let left = symbol(graph, ("left", "main"), "Choice:pick");
    let right = symbol(graph, ("right", "main"), "Choice:pick");
    assert_ne!(left.id, right.id);
    assert_ne!(left.file, right.file);
    assert_call(
        graph,
        symbol(graph, ("left", "main"), "LeftCaller:run"),
        left,
    );
    assert_call(
        graph,
        symbol(graph, ("right", "main"), "RightCaller:run"),
        right,
    );
    assert_call(
        graph,
        left,
        symbol(graph, ("left", "main"), "LeftLeaf:leaf"),
    );
    assert_call(
        graph,
        right,
        symbol(graph, ("right", "main"), "RightLeaf:leaf"),
    );
    let selected = if reversed { right } else { left };
    assert_call(
        graph,
        symbol(graph, ("consumer", "main"), "Consumer:run"),
        selected,
    );
}

fn assert_source_set(graph: &GraphData, source_set: &str, caller: &str, leaf: &str) {
    let owner = ("consumer", source_set);
    let choice = symbol(graph, owner, "Choice:pick");
    assert!(choice.is_test);
    assert_call(graph, symbol(graph, owner, caller), choice);
    assert_call(graph, choice, symbol(graph, owner, leaf));
}

fn assert_copies_and_diagnostics(graph: &GraphData) {
    let copies = graph
        .nodes
        .iter()
        .filter(|node| node.signature.starts_with("duplicate.Common:shared()"))
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 2);
    assert_ne!(copies[0].id, copies[1].id);
    for expected in [
        "identical bytes",
        "differing bytes",
        "incompatible consumer contexts",
    ] {
        assert!(
            graph.diagnostics.iter().any(|line| line.contains(expected)),
            "Missing {expected} diagnostic"
        );
    }
}

fn assert_duplicates(graph: &GraphData, gradle: bool, reversed: bool) {
    graph.validate().unwrap();
    assert_module_calls(graph, reversed);
    assert_source_set(graph, "test", "TestCaller:run", "TestLeaf:leaf");
    assert_copies_and_diagnostics(graph);
    if gradle {
        assert_source_set(
            graph,
            "integrationTest",
            "IntegrationCaller:run",
            "IntegrationLeaf:leaf",
        );
    }
}

fn duplicate_fixture(gradle: bool) -> tempfile::TempDir {
    let fixture = fixture("java-duplicates");
    if gradle {
        install_wrapper(
            fixture.path(),
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gradle/gradlew"),
        );
    } else if let Some(command) = std::env::var_os("CODECALLNAVIGATOR_TEST_MAVEN") {
        install_wrapper(fixture.path(), &PathBuf::from(command));
    }
    fixture
}

fn reverse_dependencies(root: &Path, gradle: bool) {
    let config = root.join(if gradle {
        "build.gradle"
    } else {
        "consumer/pom.xml"
    });
    let text = fs::read_to_string(&config).unwrap();
    let reversed = if gradle {
        text.replace(
            "implementation project(':left'); implementation project(':right')",
            "implementation project(':right'); implementation project(':left')",
        )
    } else {
        text.replace(
            "<artifactId>left</artifactId>",
            "<artifactId>swap</artifactId>",
        )
        .replace(
            "<artifactId>right</artifactId>",
            "<artifactId>left</artifactId>",
        )
        .replace(
            "<artifactId>swap</artifactId>",
            "<artifactId>right</artifactId>",
        )
    };
    fs::write(config, reversed).unwrap();
}

fn duplicates_acceptance(gradle: bool) {
    let fixture = duplicate_fixture(gradle);
    let build = target(fixture.path(), if gradle { "gradle" } else { "maven" });
    let first = run(vec![build.clone()]).unwrap();
    assert_duplicates(&first, gradle, false);
    assert!(!fingerprint::is_stale(&first.fingerprints).unwrap());
    let cache = tempfile::tempdir().unwrap();
    let store = SqliteStore::open(cache.path()).unwrap();
    store.publish(&first, &AtomicBool::new(false)).unwrap();
    assert_duplicates(&store.load_active().unwrap().unwrap(), gradle, false);
    let second = run(vec![build.clone()]).unwrap();
    assert_eq!(
        first.nodes.iter().map(|node| &node.id).collect::<Vec<_>>(),
        second.nodes.iter().map(|node| &node.id).collect::<Vec<_>>()
    );
    reverse_dependencies(fixture.path(), gradle);
    assert!(fingerprint::is_stale(&first.fingerprints).unwrap());
    let third = run(vec![build]).unwrap();
    assert_duplicates(&third, gradle, true);
    assert_ne!(first.engine_versions, third.engine_versions);
    assert_external_shadowing(fixture.path(), gradle);
}

fn external_archive(root: &Path) -> PathBuf {
    let java = codecallnavigator_engine::analyzers::AnalyzerRuntime::discover()
        .unwrap()
        .java_home
        .unwrap();
    let source = root.join("external-source/duplicate/Choice.java");
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, "package duplicate; public class Choice { public static void pick() { ExternalLeaf.leaf(); } } class ExternalLeaf { static void leaf() {} }").unwrap();
    let classes = root.join("external-classes");
    for (tool, arguments) in [
        (
            "javac",
            vec![
                "-g".into(),
                "-d".into(),
                classes.clone().into_os_string(),
                source.into_os_string(),
            ],
        ),
        (
            "jar",
            vec![
                "cf".into(),
                root.join("external.jar").into_os_string(),
                "-C".into(),
                classes.into_os_string(),
                ".".into(),
            ],
        ),
    ] {
        let output = std::process::Command::new(java.join("bin").join(tool))
            .args(arguments)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    root.join("external.jar")
}

fn assert_external_shadowing(root: &Path, gradle: bool) {
    let artifact = external_archive(root);
    let config = root.join(if gradle {
        "build.gradle"
    } else {
        "consumer/pom.xml"
    });
    let contents = fs::read_to_string(&config).unwrap();
    let contents = if gradle {
        contents.replace(
            "dependencies { implementation",
            "dependencies { implementation files(rootProject.file('external.jar')); implementation",
        )
    } else {
        contents.replace("<dependencies>", &format!("<dependencies><dependency><groupId>external</groupId><artifactId>shadow</artifactId><version>1</version><scope>system</scope><systemPath>{}</systemPath></dependency>", artifact.display()))
    };
    fs::write(config, contents).unwrap();
    let graph = run(vec![target(root, if gradle { "gradle" } else { "maven" })]).unwrap();
    let caller = symbol(&graph, ("consumer", "main"), "Consumer:run");
    let index = graph
        .nodes
        .iter()
        .position(|node| node.id == caller.id)
        .unwrap() as u32;
    assert!(
        !graph.edges.iter().any(|edge| edge.from == index
            && graph.nodes[edge.to as usize].container == "duplicate.Choice")
    );
    assert!(
        !graph
            .nodes
            .iter()
            .any(|node| node.container == "duplicate.ExternalLeaf")
    );
    assert!(
        graph
            .diagnostics
            .iter()
            .any(|line| line.contains("duplicate.Choice selects") && line.contains("external.jar"))
    );
}

#[test]
#[ignore = "requires pinned analyzer, Maven and JDK 25"]
fn maven_duplicate_classes_preserve_compile_contexts_and_classpath_precedence() {
    duplicates_acceptance(false);
}

#[test]
#[ignore = "requires pinned analyzer, Gradle and JDK 25"]
fn gradle_duplicate_classes_preserve_compile_contexts_and_classpath_precedence() {
    duplicates_acceptance(true);
}

#[test]
#[ignore = "requires the Java analyzer, Maven dependencies and JDK 25"]
fn public_reactive_maven_preserves_generated_declarations_and_behavior() {
    let checkout = fixture("reactive-inventory");
    let root = checkout.path().canonicalize().unwrap();
    if let Some(command) = std::env::var_os("CODECALLNAVIGATOR_TEST_MAVEN") {
        install_wrapper(&root, &PathBuf::from(command));
    }
    let graph = run(vec![target(&root, "maven")]).unwrap();
    graph.validate().unwrap();
    reactive_maven::assert_generated_declarations(&graph, &root);
    assert_authored_stock_builder(&graph);
    assert_stock_schema_calls(&graph);
    assert_stock_resource(&graph);
    assert_stock_flows(&graph);
    run_stock_workflow_smoke(&root);
}

fn inventory_method<'a>(graph: &'a GraphData, method: &str) -> &'a Node {
    graph
        .nodes
        .iter()
        .find(|node| {
            node.signature.starts_with("fixture.inventory.")
                && node.signature.contains(method)
                && !node.is_test
        })
        .unwrap_or_else(|| panic!("Missing inventory method {method}"))
}

fn assert_authored_stock_builder(graph: &GraphData) {
    let signature = "fixture.inventory.service.PrepareStockFlow:builderFor(java.lang.String,int)";
    let declarations = graph
        .nodes
        .iter()
        .filter(|node| node.signature.starts_with(signature) && !node.is_test)
        .collect::<Vec<_>>();
    let [builder] = declarations.as_slice() else {
        panic!("Expected exactly one authored builder declaration: {declarations:?}");
    };
    assert!(!builder.is_generated && builder.project.ends_with(":stock-service"));
    assert_eq!(
        builder.signature,
        format!("{signature} -> fixture.inventory.contract.StockItem$StockItemBuilder")
    );
}

fn assert_stock_schema_calls(graph: &GraphData) {
    let signature = "fixture.inventory.generated.StockKey:sku(java.lang.String) -> fixture.inventory.generated.StockKey";
    for (module, caller) in [
        (":stock-service", "StockResource:get("),
        (":stock-report", "StockReport:summarize("),
    ] {
        let caller = inventory_method(graph, caller);
        let targets = graph
            .edges
            .iter()
            .filter_map(|edge| {
                let target = &graph.nodes[edge.to as usize];
                (graph.nodes[edge.from as usize].id == caller.id && target.signature == signature)
                    .then_some(target)
            })
            .collect::<Vec<_>>();
        let [target] = targets.as_slice() else {
            panic!(
                "Expected one generated stock key setter for {}",
                caller.signature
            );
        };
        assert!(
            target.project.ends_with(module) && target.is_generated,
            "Incorrect schema owner for {}: {target:?}",
            caller.signature
        );
    }
}

fn assert_stock_resource(graph: &GraphData) {
    let routes = &graph.boundaries.as_ref().unwrap().routes;
    for (method, handler) in [("PUT", "StockResource:put("), ("GET", "StockResource:get(")] {
        let declaration = inventory_method(graph, handler);
        let route = routes
            .iter()
            .find(|route| {
                route.framework == "jax_rs"
                    && route.path.as_deref() == Some("/stock/{sku}")
                    && route.methods == [method]
            })
            .unwrap_or_else(|| panic!("Missing {method} /stock/{{sku}}"));
        assert_eq!(route.symbol.as_deref(), Some(declaration.id.as_str()));
        assert!(route.application.ends_with(":stock-service"));
        assert!(route.site.span.is_some());
    }
    assert_stock_put_call(graph);
}

fn assert_stock_put_call(graph: &GraphData) {
    let resource = inventory_method(graph, "StockResource:put(");
    let write = inventory_method(graph, "StockWriteFlow:run(java.lang.String,int)");
    assert!(
        graph.edges.iter().any(|edge| {
            graph.nodes[edge.from as usize].id == resource.id
                && graph.nodes[edge.to as usize].id == write.id
                && edge.classification().kind == RelationshipKind::Call
        }),
        "Expected stock PUT to call the stock write flow"
    );
    let chart = inventory_chart(graph, resource);
    let site = chart
        .steps
        .iter()
        .flat_map(|step| &step.calls)
        .find(|site| site.label == "writeFlow.run(sku, request.quantity())")
        .expect("Missing authored stock write flow call");
    assert_eq!(site.invocation.dispatch, InvocationDispatch::Direct);
    let [target] = site.targets.as_slice() else {
        panic!("Expected one stock write binding: {site:?}");
    };
    assert_eq!(target.symbol, write.id);
    assert_eq!(target.certainty, "direct");
}

fn inventory_chart(graph: &GraphData, node: &Node) -> FlowChart {
    let function = graph
        .flow_inventory
        .as_ref()
        .unwrap()
        .functions
        .iter()
        .find(|function| function.symbol == node.id)
        .unwrap_or_else(|| panic!("Missing inventory flow {}", node.signature));
    flow::build(function).unwrap()
}

fn assert_stock_flows(graph: &GraphData) {
    let prepare = inventory_method(graph, "PrepareStockFlow:run(java.lang.String,int)");
    let write = inventory_method(graph, "StockWriteFlow:run(java.lang.String,int)");
    let normalize = inventory_method(graph, "NormalizeStockStep:execute(");
    let contract = inventory_method(graph, ".StockStep:execute(");
    let preparation = inventory_chart(graph, prepare);
    let persistence = inventory_chart(graph, write);
    for (caller, chart, label, callee, dispatch, resolution) in [
        (
            prepare,
            &preparation,
            "normalizeStep::execute",
            normalize,
            InvocationDispatch::Direct,
            TargetResolution::Direct,
        ),
        (
            prepare,
            &preparation,
            "mapStep::execute",
            contract,
            InvocationDispatch::Virtual,
            TargetResolution::VirtualDispatch,
        ),
        (
            write,
            &persistence,
            "persistStep::execute",
            contract,
            InvocationDispatch::Virtual,
            TargetResolution::VirtualDispatch,
        ),
    ] {
        let span = assert_reactor_reference(chart, label, callee, dispatch);
        assert_graph_reactor_reference(graph, (caller, callee), span, resolution);
    }
}

fn assert_reactor_reference(
    chart: &FlowChart,
    label: &str,
    callee: &Node,
    dispatch: InvocationDispatch,
) -> SourceSpan {
    let step = chart
        .steps
        .iter()
        .find(|step| step.calls.iter().any(|call| call.label == label))
        .unwrap_or_else(|| panic!("Missing Reactive method reference {label}"));
    let site = step.calls.iter().find(|call| call.label == label).unwrap();
    assert!(
        chart.regions.iter().any(|region| {
            region.deferred
                && region.label.starts_with("Reactor ")
                && region.steps.contains(&step.id)
        }),
        "Expected deferred Reactor region for {label}"
    );
    assert_eq!(site.invocation.timing, ExecutionTiming::Deferred, "{label}");
    assert_eq!(site.invocation.dispatch, dispatch, "{label}");
    assert!(!site.invocation.isolated_ordered, "{label}");
    let [target] = site.targets.as_slice() else {
        panic!("Expected one compiler binding for {label}: {site:?}");
    };
    assert_eq!(target.symbol, callee.id, "{label}");
    assert_eq!(target.provenance, "java.javac.source-call", "{label}");
    assert_eq!(target.certainty, "reference", "{label}");
    site.span
}

fn assert_graph_reactor_reference(
    graph: &GraphData,
    (caller, callee): (&Node, &Node),
    span: SourceSpan,
    resolution: TargetResolution,
) {
    let mut references = graph.edges.iter().filter(|edge| {
        graph.nodes[edge.from as usize].id == caller.id
            && graph.nodes[edge.to as usize].id == callee.id
            && edge.provenance == "java.javac.reactor-method-reference"
    });
    let edge = references.next().unwrap_or_else(|| {
        panic!(
            "Missing graph reference {} -> {}",
            caller.signature, callee.signature
        )
    });
    assert!(
        references.next().is_none(),
        "Duplicate edges for a single method reference"
    );
    assert_eq!(
        edge.classification().kind,
        RelationshipKind::FunctionReference
    );
    assert_eq!(edge.classification().resolution, resolution);
    assert_eq!(edge.count, 1);
    assert_eq!(edge.provenance, "java.javac.reactor-method-reference");
    let [evidence] = edge.evidence.as_slice() else {
        panic!("Expected one deferred source site: {edge:?}");
    };
    assert_eq!(evidence.semantics, "deferred");
    assert_eq!(evidence.invocation.file, caller.file);
    assert_eq!(evidence.invocation.span, Some(span));
}

fn run_stock_workflow_smoke(root: &Path) {
    let runtime = codecallnavigator_engine::analyzers::AnalyzerRuntime::discover().unwrap();
    let wrapper = root.join("mvnw");
    let executable = if wrapper.is_file() {
        wrapper
    } else {
        PathBuf::from("mvn")
    };
    let output = Command::new(executable)
        .current_dir(root)
        .env("JAVA_HOME", runtime.java_home.expect("JDK 25 for Maven"))
        .args([
            "--batch-mode",
            "--no-transfer-progress",
            "-pl",
            "stock-service",
            "-am",
            "-DskipTests=false",
            "-Dmaven.test.skip=false",
            "-Dtest=PrepareStockFlowTest#emitsNormalizedStockRow",
            "-Dsurefire.failIfNoSpecifiedTests=false",
            "test",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Maven StepVerifier smoke failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let result = fs::read_to_string(root.join(
        "stock-service/target/surefire-reports/fixture.inventory.service.PrepareStockFlowTest.txt",
    ))
    .expect("Surefire must run the StepVerifier smoke test");
    assert!(
        result.contains("Tests run: 1, Failures: 0, Errors: 0, Skipped: 0"),
        "Unexpected StepVerifier smoke result: {result}"
    );
}
