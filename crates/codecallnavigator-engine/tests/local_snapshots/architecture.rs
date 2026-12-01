//! Round-trip compiler-owned architecture evidence through the retained-graph query.
use super::{Fixture, Path, Value, fs, json};

pub(super) fn write_layered_typescript_fixture(root: &Path) {
    fs::write(
        root.join("tsconfig.json"),
        r#"{"include":["main.ts","src/**/*.ts"]}"#,
    )
    .unwrap();
    for layer in ["web", "services", "persistence"] {
        fs::create_dir_all(root.join("src").join(layer)).unwrap();
    }
    for domain in ["Order", "Customer"] {
        for (layer, class, source) in [
            (
                "web",
                format!("{domain}Controller"),
                format!(
                    "import {{ {domain}Service }} from '../services/{domain}Service'; export class {domain}Controller {{ static handle() {{ return {domain}Service.load(); }} }}"
                ),
            ),
            (
                "services",
                format!("{domain}Service"),
                format!(
                    "import {{ {domain}Repository }} from '../persistence/{domain}Repository'; export class {domain}Service {{ static load() {{ return {domain}Repository.find(); }} }}"
                ),
            ),
            (
                "persistence",
                format!("{domain}Repository"),
                format!("export class {domain}Repository {{ static find() {{ return 1; }} }}"),
            ),
        ] {
            fs::write(
                root.join("src").join(layer).join(format!("{class}.ts")),
                source,
            )
            .unwrap();
        }
    }
}

pub(super) fn assert_architecture_query(fixture: &Fixture, project: &Path, status: &Value) {
    let request = json!({"kind":"architecture_boundaries","selection":{"kind":"overview"}});
    let generation = status["generation"].as_str().unwrap();
    let unbound = fixture.query_at(project, request.clone(), None);
    assert_eq!(unbound["error"]["code"], "invalid_request");
    let mismatched = fixture.query_at(project, request.clone(), Some(&"0".repeat(64)));
    assert_eq!(mismatched["error"]["code"], "generation_mismatch");
    let result = fixture.query_at(project, request, Some(generation));
    assert_eq!(
        (
            &result["generation"],
            &result["result"]["auto_available"],
            &result["result"]["selected"]
        ),
        (&json!(generation), &json!(true), &json!("layered")),
        "{result}"
    );
    let candidates = result["result"]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 7);
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate["style"] == "build_modules")
    );
    let layered = candidates
        .iter()
        .find(|candidate| candidate["style"] == "layered")
        .unwrap();
    let assessment = &layered["auto_assessment"];
    assert_eq!(assessment["signature_complete"], true, "{layered}");
    assert!(
        assessment["observations"]
            .as_array()
            .is_some_and(|observations| !observations.is_empty()),
        "{layered}"
    );
    assert_saved_typescript_method_dependency(fixture, project, generation);

    let mode = json!({"kind":"explicit","style":"build_modules"});
    let overview = fixture.query_at(
        project,
        json!({"kind":"architecture_boundaries","mode":mode,"selection":{"kind":"overview"}}),
        Some(generation),
    );
    assert_eq!(
        overview["result"]["selected"], "build_modules",
        "{overview}"
    );
    let group = overview["result"]["groups"][0]["id"].as_str().unwrap();
    let detail = fixture.query_at(
        project,
        json!({"kind":"architecture_boundaries","mode":mode,"selection":{"kind":"detail","group":group,"offset":0,"limit":5}}),
        Some(generation),
    );
    assert_eq!(detail["result"]["group"]["id"], group, "{detail}");
}

fn assert_saved_typescript_method_dependency(fixture: &Fixture, project: &Path, generation: &str) {
    use codecallnavigator_core::model::GraphData;
    let result = fixture.query_at(project, json!({"kind":"snapshot"}), Some(generation));
    let graph: GraphData = serde_json::from_value(result["result"].clone()).unwrap();
    let service = graph
        .architecture
        .unwrap()
        .files
        .into_iter()
        .find(|file| file.file.ends_with("/services/OrderService.ts"))
        .unwrap()
        .type_declarations
        .pop()
        .unwrap();
    let load = service
        .methods
        .iter()
        .find(|method| method.name == "load")
        .unwrap();
    assert!(
        load.called_types
            .iter()
            .any(|target| target.contains("OrderRepository"))
    );
    assert!(!load.called_symbols.is_empty());
}
