//! Exercise only the installed executable boundary; no application library imports.
mod support;
use serde_json::{Value, json};
use std::{fs, path::Path};
use support::{Client, cli_query, command, engine, typescript};

fn tools(client: &mut Client) {
    let response = client.request("tools/list", json!({}));
    let listed = response["result"]["tools"].as_array().unwrap();
    let names = listed
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    for expected in [
        "graph_status",
        "find_symbols",
        "symbol_details",
        "graph_section",
        "neighbors",
        "symbol_source",
        "function_flow",
        "explore_directory",
        "discover_builds",
        "refresh_graph",
        "architecture_boundaries",
    ] {
        assert!(names.contains(&expected), "Missing {expected}: {names:?}");
    }
    assert!(!names.contains(&"render_selection"));
    for tool in listed {
        let schema = &tool["inputSchema"];
        assert!(
            schema["required"]
                .as_array()
                .unwrap()
                .contains(&json!("project")),
            "{} must require project",
            tool["name"]
        );
        assert_eq!(
            schema["properties"].get("roots").is_some(),
            !matches!(
                tool["name"].as_str(),
                Some("discover_builds" | "prepare_graph_snapshot")
            ),
            "{} exposes the wrong linked-root contract",
            tool["name"]
        );
    }
}

fn project_scoping(client: &mut Client, first: &Path) {
    let another = tempfile::tempdir().unwrap();
    let second = another.path().canonicalize().unwrap();
    fs::write(second.join("second.txt"), "second project").unwrap();

    for arguments in [
        json!({"path":"."}),
        json!({"project":"relative","path":"."}),
        json!({"project":first,"path":".","roots":{"repo":second}}),
        json!({"project":first,"path":".","roots":{"linked":"relative"}}),
    ] {
        let reply = client.request(
            "tools/call",
            json!({
                "name":"explore_directory", "arguments":arguments,
            }),
        );
        assert_eq!(
            reply["result"]["structuredContent"]["error"]["code"],
            "invalid_arguments"
        );
    }

    let requests = [first, second.as_path()].map(|project| {
        client.start(
            "tools/call",
            json!({
                "name":"explore_directory", "arguments":{"project":project,"path":project},
            }),
        )
    });
    for (request, visible, unrelated) in [
        (requests[1], "second.txt", "entry.ts"),
        (requests[0], "entry.ts", "second.txt"),
    ] {
        let reply = client.wait(request);
        assert_ne!(reply["result"]["isError"], true, "{reply}");
        let result = &reply["result"]["structuredContent"]["result"];
        let entries = result["entries"].as_array().unwrap();
        assert!(
            entries.iter().any(|entry| entry["label"] == visible),
            "{reply}"
        );
        assert!(
            entries.iter().all(|entry| entry["label"] != unrelated),
            "{reply}"
        );
    }
}

fn selected_start(client: &mut Client) -> (String, Value) {
    let search = client.graph("find_symbols", json!({"text":"start","category":"methods"}));
    let hits = search["result"]["hits"].as_array().unwrap();
    assert_eq!(
        hits.len(),
        2,
        "Same-named exports must remain ambiguous: {search}"
    );
    for hit in hits {
        let symbol = hit["target"]["symbol"].as_str().unwrap();
        let details = client.graph("symbol_details", json!({"symbol":symbol}));
        if details["result"]["file"]
            .as_str()
            .unwrap()
            .ends_with("entry.ts")
        {
            return (symbol.into(), search);
        }
    }
    panic!("entry.ts start was not returned");
}

fn compare_queries(client: &mut Client, engine: &Path, root: &Path, symbol: &str) {
    let generation = client.graph("graph_status", json!({}))["generation"].clone();
    for (name, arguments, operation) in [
        ("graph_status", json!({}), json!({"kind":"status"})),
        (
            "symbol_details",
            json!({"symbol":symbol}),
            json!({"kind":"symbol","symbol":symbol}),
        ),
        (
            "symbol_source",
            json!({"symbol":symbol}),
            json!({"kind":"source","symbol":symbol}),
        ),
        (
            "function_flow",
            json!({"symbol":symbol}),
            json!({"kind":"flow","symbol":symbol}),
        ),
        (
            "neighbors",
            json!({"symbol":symbol}),
            json!({"kind":"neighbors","symbol":symbol}),
        ),
    ] {
        let mut bound = arguments;
        bound["expected_generation"] = generation.clone();
        assert_eq!(
            client.graph(name, bound),
            cli_query(engine, root, operation),
            "{name} changed CLI semantics"
        );
    }
    let section = client.graph("graph_section",json!({"selection":{"kind":"neighborhood","symbols":[symbol],"direction":"Outgoing","depth":2},"limits":{"nodes":1,"edges":1},"expected_generation":generation}));
    assert_eq!(section["result"]["truncated"], true);
    assert_eq!(section["result"]["nodes"].as_array().unwrap().len(), 1);
}

fn write_functional_core_roles(root: &Path) {
    for directory in ["core", "shell", ".codecallnavigator"] {
        fs::create_dir(root.join(directory)).unwrap();
    }
    fs::write(
        root.join(".codecallnavigator/functional-core.yml"),
        "version: 1\ncore: [core]\nshell: [shell]\n",
    )
    .unwrap();
    fs::write(
        root.join("core/decision.ts"),
        "export function decide(value: number): number { return value * 2; }",
    )
    .unwrap();
    fs::write(root.join("shell/run.ts"), "import {decide} from '../core/decision'; export function run(): number { return decide(1); }").unwrap();
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","types":[]},"include":["*.ts","shell/*.ts","core/*.ts"]}"#,
    ).unwrap();
}

fn verify_functional_core_roles(client: &mut Client) {
    let generation = client.graph("graph_status", json!({}))["generation"].clone();
    let mode = json!({"kind":"explicit","style":"functional_core_imperative_shell"});
    let overview = client.graph(
        "architecture_boundaries",
        json!({"expected_generation":generation,"mode":mode,"selection":{"kind":"overview"}}),
    );
    assert_eq!(
        overview["result"]["selected"], "functional_core_imperative_shell",
        "{overview}"
    );
    assert_eq!(overview["result"]["groups"].as_array().unwrap().len(), 2);
    let page = client.graph(
        "architecture_boundaries",
        json!({"expected_generation":generation,"mode":mode,"selection":{"kind":"evidence","offset":0,"limit":1}}),
    );
    assert_eq!(page["generation"], generation);
    assert_eq!(
        page["result"]["evidence"][0],
        overview["result"]["evidence"][0]
    );
    assert_eq!(
        page["result"]["evidence"][0]["assessment"], "supporting",
        "{page}"
    );
}

fn failed_refresh_preserves_graph(client: &mut Client, root: &Path) {
    let generation = client.graph("graph_status", json!({}))["generation"].clone();
    fs::write(root.join("entry.ts"), "const invalid: number = 'broken';\n").unwrap();
    let failure = client.call("refresh_graph", json!({}));
    assert_eq!(failure["isError"], true, "{failure}");
    let envelope = &failure["structuredContent"];
    assert_eq!(envelope["error"]["code"], "failed", "{failure}");
    assert_eq!(envelope["error"]["code"], envelope["cli_event"]["code"]);
    assert_eq!(envelope["cli_event"]["event"], "failed");
    assert_eq!(
        envelope["error"]["message"],
        envelope["cli_event"]["message"]
    );
    assert!(
        !envelope["cli_event"]["message"]
            .as_str()
            .unwrap()
            .is_empty()
    );
    let status = client.graph("graph_status", json!({"expected_generation":generation}));
    assert_eq!(status["generation"], generation);
    assert_eq!(status["freshness"]["input_status"], "stale");
}

fn refresh_reports_progress(client: &mut Client, project: &Path) {
    let refresh = client.request(
        "tools/call",
        json!({"name":"refresh_graph","arguments":{"project":project},"_meta":{"progressToken":"refresh"}}),
    );
    assert!(refresh.get("error").is_none(), "{refresh}");
    assert_ne!(refresh["result"]["isError"], true, "{refresh}");
    let mut previous_progress = 0.0;
    let mut reported_preparation = false;
    for notification in client.take_notifications("notifications/progress") {
        let params = &notification["params"];
        assert_eq!(params["progressToken"], "refresh");
        let progress = params["progress"].as_f64().unwrap();
        assert!(progress > previous_progress, "{notification}");
        previous_progress = progress;
        reported_preparation |= params["message"]
            .as_str()
            .unwrap()
            .starts_with("Preparing TypeScript project");
    }
    assert!(
        reported_preparation,
        "No real compiler preparation progress"
    );
}

#[test]
#[ignore = "requires built real CLI, Node24 and pinned TypeScript 5.9.x or 6.0.x modules"]
fn real_stdio_refresh_queries_and_errors_preserve_the_cli_contract() {
    let directory = tempfile::tempdir().unwrap();
    let root = support::project(&directory);
    let external = tempfile::tempdir().unwrap();
    fs::write(external.path().join("visible.txt"), "external root").unwrap();
    typescript(&root);
    let engine = engine();
    let mut client = Client::launch(command(&engine, &root), &root);
    tools(&mut client);
    project_scoping(&mut client, &root);
    let missing = client.call("graph_status", json!({}));
    assert_eq!(missing["isError"], true);
    assert_eq!(
        missing["structuredContent"]["error"]["code"],
        "graph_missing"
    );
    assert!(!root.join(".codecallnavigator").exists());
    let directory = client.graph(
        "explore_directory",
        json!({"path":external.path(),"roots":{"external":external.path()}}),
    );
    assert_eq!(directory["result"]["entries"][0]["label"], "visible.txt");
    let discovered = client.call("discover_builds", json!({}));
    assert_ne!(discovered["isError"], true, "{discovered}");
    write_functional_core_roles(&root);
    refresh_reports_progress(&mut client, &root);
    assert_eq!(
        fs::read_dir(root.join(".codecallnavigator"))
            .unwrap()
            .count(),
        1
    );
    let (symbol, _) = selected_start(&mut client);
    compare_queries(&mut client, &engine, &root, &symbol);
    verify_functional_core_roles(&mut client);
    let original = client.graph("symbol_source", json!({"symbol":symbol}));
    let previous = original["generation"].clone();
    fs::write(
        root.join("entry.ts"),
        "export function start(): number { return 3; }\n",
    )
    .unwrap();
    assert_eq!(
        client.graph("graph_status", json!({}))["freshness"]["input_status"],
        "stale"
    );
    let analyzed = client.graph("symbol_source", json!({"symbol":symbol}));
    let live = client.graph("symbol_source", json!({"symbol":symbol,"origin":"live"}));
    assert_eq!(analyzed["result"]["content"], original["result"]["content"]);
    assert_ne!(live["result"]["content"], analyzed["result"]["content"]);
    let unknown = client.call("symbol_details", json!({"symbol":"missing"}));
    assert_eq!(
        unknown["structuredContent"]["error"]["code"],
        "symbol_missing"
    );
    assert_ne!(client.call("refresh_graph", json!({}))["isError"], true);
    assert!(client.notification("notifications/progress").is_none());
    let stale_generation = client.call("graph_status", json!({"expected_generation":previous}));
    assert_eq!(
        stale_generation["structuredContent"]["error"]["code"],
        "generation_mismatch"
    );
    assert!(client.graph("graph_status", json!({}))["generation"].is_string());
    failed_refresh_preserves_graph(&mut client, &root);
}
