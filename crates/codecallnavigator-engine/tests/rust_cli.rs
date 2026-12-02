//! A real Cargo build supplies semantic facts and verified variants through the public CLI.
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

#[test]
fn cargo_analysis_publishes_queryable_views_and_verified_feature_variants() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().canonicalize().unwrap().join("app");
    create_project(&root);
    let cli = TestCli {
        root: &root,
        library: &root.with_file_name("graphs"),
    };
    checked(cli.command().args(["analyze", "--project"]).arg(&root));

    let snapshot = cli.query(None, json!({"kind":"snapshot"}));
    let generation = snapshot["generation"].as_str().unwrap();
    let nodes = snapshot["result"]["nodes"].as_array().unwrap();
    let main_index = nodes
        .iter()
        .position(|node| node["label"] == "main" && node["language"] == "rust")
        .unwrap();
    let main = nodes[main_index]["id"].as_str().unwrap();
    assert_default_graph_call(&snapshot["result"], nodes, main_index);
    assert_default_views(&cli, generation, main);

    let default_variant = cli.snapshots()["snapshots"][0]["id"]
        .as_str()
        .expect("Clean working analysis retained a verified Rust snapshot")
        .to_owned();
    let alternate = parse(checked(
        cli.command()
            .args(["prepare-snapshot", "--project"])
            .arg(&root)
            .args(["--revision", "HEAD", "--cargo-feature", "alternate"]),
    ));
    let alternate_variant = alternate["id"].as_str().unwrap();
    assert_ne!(default_variant, alternate_variant);
    assert_eq!(cli.snapshots()["snapshots"].as_array().unwrap().len(), 2);
    assert_conversion_flows(&cli, nodes, &default_variant, alternate_variant);

    let comparison = cli.query(
        None,
        json!({
            "kind":"flow_comparison","base":"HEAD","head":"HEAD",
            "base_snapshot":default_variant,"head_snapshot":alternate_variant,
            "selection":{"kind":"detail","symbol":main}
        }),
    );
    let details = &comparison["result"];
    assert_eq!(details["correspondence"]["kind"], "exact");
    assert_eq!(details["before"]["status"], "ready", "{comparison}");
    assert_eq!(details["after"]["status"], "ready", "{comparison}");
    assert_call_target(&details["before"]["chart"], "default_call");
    assert_call_target(&details["after"]["chart"], "alternate_call");

    let failed = cli
        .command()
        .args(["analyze", "--project"])
        .arg(&root)
        .args(["--cargo-feature", "absent_feature"])
        .output()
        .unwrap();
    assert!(
        !failed.status.success(),
        "An unknown Cargo feature must fail analysis"
    );
    assert_eq!(
        cli.query(Some(generation), json!({"kind":"status"}))["generation"],
        generation
    );
}

fn assert_default_graph_call(graph: &Value, nodes: &[Value], main_index: usize) {
    let mut calls = graph["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|edge| edge["from"] == main_index && edge["kind"] == "call")
        .map(|edge| &nodes[edge["to"].as_u64().unwrap() as usize]["label"]);
    assert_eq!(calls.next(), Some(&json!("default_call")));
    assert_eq!(calls.next(), None);
}

fn assert_conversion_flows(cli: &TestCli<'_>, nodes: &[Value], base: &str, head: &str) {
    let conversions: Vec<_> = nodes
        .iter()
        .filter(|node| node["label"] == "from")
        .collect();
    assert_eq!(conversions.len(), 2);
    assert_ne!(conversions[0]["id"], conversions[1]["id"]);
    for (input, helper) in [("First", "convert_first"), ("Second", "convert_second")] {
        let method = conversions
            .iter()
            .find(|node| node["signature"].as_str().unwrap().contains(input))
            .unwrap_or_else(|| panic!("Missing From<{input}>"));
        let symbol = &method["id"];
        let comparison = cli.query(
            None,
            json!({
                "kind":"flow_comparison","base":"HEAD","head":"HEAD",
                "base_snapshot":base,"head_snapshot":head,
                "selection":{"kind":"detail","symbol":symbol}
            }),
        );
        let details = &comparison["result"];
        assert_eq!(details["correspondence"]["kind"], "exact", "{comparison}");
        for side in ["before", "after"] {
            assert_eq!(details[side]["status"], "ready", "{comparison}");
            let chart = &details[side]["chart"];
            assert_eq!(&chart["symbol"], symbol);
            assert_call_target(chart, helper);
        }
    }
}

fn assert_default_views(cli: &TestCli<'_>, generation: &str, main: &str) {
    let view = |operation| cli.query(Some(generation), operation)["result"].clone();
    let entries = view(json!({"kind":"entry_points","selection":{"kind":"overview"}}));
    assert!(
        entries["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| { entry["symbol"] == main && entry["kind"] == "application_start" }),
        "{entries}"
    );

    let flow = view(json!({"kind":"flow","symbol":main}));
    assert_eq!(flow["chart"]["symbol"], main);
    assert_call_target(&flow["chart"], "default_call");

    let source = view(json!({"kind":"source","symbol":main}));
    assert!(source["content"].as_str().unwrap().contains("fn main()"));

    let boundaries = view(json!({
        "kind":"architecture_boundaries",
        "mode":{"kind":"explicit","style":"build_modules"},
        "selection":{"kind":"overview"}
    }));
    assert_eq!(boundaries["selected"], "build_modules", "{boundaries}");
    assert!(!boundaries["groups"].as_array().unwrap().is_empty());
}

fn assert_call_target(chart: &Value, expected: &str) {
    let mut calls = chart["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|step| step["calls"].as_array().unwrap())
        .flat_map(|call| call["targets"].as_array().unwrap())
        .filter(|target| target["kind"].as_str().unwrap_or("call") == "call");
    let target = calls.next().expect("Expected a HIR-resolved call target");
    assert!(
        target["symbol"].as_str().unwrap().contains(expected),
        "{chart}"
    );
    assert!(calls.next().is_none(), "{chart}");
}

fn create_project(root: &Path) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"variant-app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\nalternate = []\n",
    )
    .unwrap();
    fs::write(root.join(".gitignore"), "/target/\n").unwrap();
    fs::write(
        root.join("src/main.rs"),
        r#"
fn main() {
    #[cfg(not(feature = "alternate"))]
    default_call();
    #[cfg(feature = "alternate")]
    alternate_call();
}
#[cfg(not(feature = "alternate"))]
fn default_call() {}
#[cfg(feature = "alternate")]
fn alternate_call() {}

struct First;
struct Second;
struct Converted;

impl From<First> for Converted {
    fn from(_: First) -> Self {
        convert_first()
    }
}

impl From<Second> for Converted {
    fn from(_: Second) -> Self {
        convert_second()
    }
}

fn convert_first() -> Converted { Converted }
fn convert_second() -> Converted { Converted }
"#,
    )
    .unwrap();
    checked(
        Command::new("cargo")
            .current_dir(root)
            .args(["generate-lockfile", "--offline"]),
    );
    for args in [
        &["init", "--quiet"][..],
        &["add", "."],
        &["commit", "--quiet", "-m", "base"],
    ] {
        checked(
            Command::new("git")
                .current_dir(root)
                .args([
                    "-c",
                    "user.email=rust-analysis@example.invalid",
                    "-c",
                    "user.name=Rust analysis verification",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args),
        );
    }
}

struct TestCli<'a> {
    root: &'a Path,
    library: &'a Path,
}

impl TestCli<'_> {
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccnavigator"));
        command
            .env("CODECALLNAVIGATOR_GRAPH_LIBRARY", self.library)
            .env(
                "CODECALLNAVIGATOR_RUST_WORKER",
                std::env::var_os("CODECALLNAVIGATOR_TEST_RUST_WORKER")
                    .expect("Verification must build the Rust analyzer worker"),
            )
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("CARGO_BUILD_BUILD_DIR");
        command
    }

    fn snapshots(&self) -> Value {
        parse(checked(
            self.command()
                .args(["snapshot-status", "--project"])
                .arg(self.root)
                .args(["--revision", "HEAD"]),
        ))
    }

    fn query(&self, generation: Option<&str>, operation: Value) -> Value {
        let mut child = self
            .command()
            .arg("query")
            .env(
                "CODECALLNAVIGATOR_RUST_WORKER",
                self.root.join("missing-worker"),
            )
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        write!(
            child.stdin.take().unwrap(),
            "{}",
            json!({"version":2,"project":self.root,"expected_generation":generation,"query":operation})
        )
        .unwrap();
        parse(child.wait_with_output().unwrap())
    }
}

fn checked(command: &mut Command) -> Output {
    let output = command.output().unwrap();
    assert_success(&output);
    output
}

fn parse(output: Output) -> Value {
    assert_success(&output);
    serde_json::from_slice(&output.stdout).unwrap()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
