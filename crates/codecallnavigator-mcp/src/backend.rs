use crate::{
    arguments::{self, BuildIdentity, CargoArgs, PrepareSnapshotArgs, RefreshArgs, scope::Scope},
    process, wire,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

const QUERY_DEADLINE: Duration = Duration::from_secs(120);
const REFRESH_DEADLINE: Duration = Duration::from_secs(1800);
#[derive(Clone)]
pub struct Backend {
    engine: PathBuf,
    processes: process::Processes,
    capabilities: wire::Capabilities,
}
pub struct Reply {
    pub value: Value,
    pub is_error: bool,
}

pub struct AnalysisControl<'a> {
    pub cancellation: &'a CancellationToken,
    pub progress: Option<mpsc::Sender<String>>,
}

impl Backend {
    pub async fn connect(engine: PathBuf) -> Result<Self> {
        let processes = process::Processes::default();
        let output = processes
            .run(
                &engine,
                process::Invocation {
                    arguments: vec!["capabilities".into()],
                    input: None,
                    mode: process::StdinMode::Close,
                    deadline: Duration::from_secs(15),
                    progress: None,
                },
                &CancellationToken::new(),
            )
            .await?;
        process::require_success(&output)?;
        let capabilities = wire::capabilities(
            &serde_json::from_slice(&output.stdout).context("Invalid CLI capabilities JSON")?,
        )?;
        Ok(Self {
            engine,
            processes,
            capabilities,
        })
    }
    pub async fn shutdown(&self) {
        self.processes.shutdown().await;
    }
    pub fn supports_comparison_changes(&self) -> bool {
        self.capabilities.comparison_changes
    }
    pub fn supports_git_comparison_changes(&self) -> bool {
        self.capabilities.git_comparison_changes
    }
    pub fn supports_class_flow_comparison(&self) -> bool {
        self.capabilities.class_flow_maximum_depth.is_some()
    }
    pub fn supports_view(&self, operation: &str) -> bool {
        self.capabilities.views.contains(&operation)
    }
    pub async fn query(
        &self,
        scope: &Scope,
        query: arguments::Query,
        cancel: &CancellationToken,
    ) -> Result<Reply> {
        let operation = query.query["kind"]
            .as_str()
            .context("Missing query kind")?
            .to_owned();
        if let Some(reply) = self.unsupported_query(&operation, &query.query) {
            return Ok(reply);
        }
        let request = json!({"version":2,"project":scope.project,"roots":scope.roots,"expected_generation":query.generation,"query":query.query});
        let output = self
            .processes
            .run(
                &self.engine,
                process::Invocation {
                    arguments: vec!["query".into()],
                    input: Some(serde_json::to_vec(&request)?),
                    mode: process::StdinMode::Close,
                    deadline: QUERY_DEADLINE,
                    progress: None,
                },
                cancel,
            )
            .await?;
        let value: Value = serde_json::from_slice(&output.stdout).with_context(|| {
            format!(
                "Invalid CLI query JSON (successful exit: {}): {}",
                output.success,
                output.stderr.trim()
            )
        })?;
        let is_error = wire::response(&value, query.generation.as_deref())?;
        if !is_error {
            process::require_success(&output)?;
            wire::metadata::validate(&value, &operation, query.generation.is_some())?;
            wire::results::validate(&operation, &value["result"])?;
            wire::results::binding(&query.query, &value["result"])?;
        }
        Ok(Reply { value, is_error })
    }
    fn unsupported_query(&self, operation: &str, query: &Value) -> Option<Reply> {
        let caps = &self.capabilities;
        let message = match (operation, caps) {
            (
                "freshness",
                wire::Capabilities {
                    freshness: wire::FreshnessSupport::Unsupported(message),
                    ..
                },
            ) => Some(*message),
            (
                "flow_comparison",
                wire::Capabilities {
                    flow_comparison: false,
                    ..
                },
            ) => Some("Upgrade the configured CLI to compare function flows"),
            ("class_flow_comparison", _)
                if caps.class_flow_maximum_depth.is_none_or(|maximum| {
                    query["depth"].as_u64().unwrap_or(1) > u64::from(maximum)
                }) =>
            {
                Some("Upgrade the configured CLI to compare class flows at this depth")
            }
            (
                "impact_preview",
                wire::Capabilities {
                    impact_preview: false,
                    ..
                },
            ) => Some("Upgrade the configured CLI to preview graph impact"),
            _ => None,
        };
        message
            .or_else(|| {
                (!caps.local_snapshots && uses_local_snapshots(operation, query))
                    .then_some("Upgrade the configured CLI to use local graph snapshots")
            })
            .map(unsupported)
    }
    pub async fn discovery(&self, project: &str, cancel: &CancellationToken) -> Result<Value> {
        let output = self
            .processes
            .run(
                &self.engine,
                process::Invocation {
                    arguments: vec!["discover".into(), project.to_owned()],
                    input: None,
                    mode: process::StdinMode::Close,
                    deadline: QUERY_DEADLINE,
                    progress: None,
                },
                cancel,
            )
            .await?;
        process::require_success(&output)?;
        let value: Value =
            serde_json::from_slice(&output.stdout).context("Invalid CLI discovery JSON")?;
        serde_json::from_value::<wire::Discovery>(value.clone())
            .context("Malformed CLI discovery response")?;
        Ok(value)
    }
    pub async fn refresh(
        &self,
        scope: &Scope,
        args: RefreshArgs,
        control: AnalysisControl<'_>,
    ) -> Result<Reply> {
        if self.capabilities.analysis_session == wire::AnalysisSessionSupport::Unsupported {
            return Ok(Reply {
                value: json!({"version":2,"generation":null,"freshness":null,"result":null,"error":{"code":"unsupported_capability","message":"Explicit refresh requires CLI analysis_session v1; upgrade the configured CLI and restart the MCP server"}}),
                is_error: true,
            });
        }
        if let Some(reply) = self.unsupported_cargo(args.cargo.as_ref()) {
            return Ok(reply);
        }
        let discovered: wire::Discovery =
            serde_json::from_value(self.discovery(&scope.project, control.cancellation).await?)?;
        let targets = choose_targets(&discovered, args.targets)?;
        let request = json!({"command":"analyze","version":2,"project":scope.project,"roots":scope.roots,"targets":targets,"infer_linked_roots":false,"failure_version":1});
        let invocation = analysis_invocation(
            request,
            args.cargo,
            process::StdinMode::Analysis,
            control.progress,
        )?;
        let output = self
            .processes
            .run(&self.engine, invocation, control.cancellation)
            .await?;
        analysis_reply(output)
    }

    pub async fn prepare_snapshot(
        &self,
        project: &str,
        args: PrepareSnapshotArgs,
        control: AnalysisControl<'_>,
    ) -> Result<Reply> {
        if !self.capabilities.local_snapshots {
            return Ok(unsupported(
                "Upgrade the configured CLI to prepare local graph snapshots",
            ));
        }
        if let Some(reply) = self.unsupported_cargo(args.cargo.as_ref()) {
            return Ok(reply);
        }
        let request = json!({"command":"prepare_snapshot","version":2,"project":project,"revision":args.revision,"targets":args.targets});
        let invocation = analysis_invocation(
            request,
            args.cargo,
            process::StdinMode::SnapshotPreparation,
            control.progress,
        )?;
        let output = self
            .processes
            .run(&self.engine, invocation, control.cancellation)
            .await?;
        let terminal = analysis_terminal(&output, "snapshot_prepared")?;
        if terminal["event"] == "failed" {
            return failed_analysis(terminal, output.cleanup_diagnostic);
        }
        let snapshot = &terminal["snapshot"];
        wire::snapshots::record(snapshot)?;
        process::require_success(&output)?;
        Ok(Reply {
            value: json!({"version":2,"generation":null,"freshness":null,"result":terminal,"error":null}),
            is_error: false,
        })
    }

    fn unsupported_cargo(&self, cargo: Option<&CargoArgs>) -> Option<Reply> {
        (cargo.is_some() && !self.capabilities.cargo_analysis)
            .then(|| unsupported("Upgrade the configured CLI to select Cargo analysis settings"))
    }
}

fn analysis_invocation(
    mut request: Value,
    cargo: Option<CargoArgs>,
    mode: process::StdinMode,
    progress: Option<mpsc::Sender<String>>,
) -> Result<process::Invocation> {
    if let Some(cargo) = cargo {
        request["cargo"] = serde_json::to_value(cargo)?;
    }
    let mut input = serde_json::to_vec(&request)?;
    input.push(b'\n');
    Ok(process::Invocation {
        arguments: vec!["serve-once".into()],
        input: Some(input),
        mode,
        deadline: REFRESH_DEADLINE,
        progress,
    })
}

fn uses_local_snapshots(operation: &str, query: &Value) -> bool {
    operation == "snapshot_status"
        || ["base_snapshot", "head_snapshot"]
            .iter()
            .any(|field| query[*field].is_string())
}

fn unsupported(message: &str) -> Reply {
    Reply {
        value: json!({"version":2,"generation":null,"freshness":null,"result":null,"error":{"code":"unsupported_capability","message":message}}),
        is_error: true,
    }
}

fn choose_targets(
    discovered: &wire::Discovery,
    identities: Option<Vec<BuildIdentity>>,
) -> Result<Vec<wire::Target>> {
    let Some(identities) = identities else {
        return discovered.selected();
    };
    ensure!(
        !identities.is_empty() && identities.len() <= 1000,
        "Refresh requires 1..1000 build identities"
    );
    let mut targets: Vec<wire::Target> = Vec::new();
    for identity in identities {
        let matches: Vec<_> = discovered
            .targets
            .iter()
            .filter(|t| t.path == identity.path && t.kind == identity.kind)
            .collect();
        ensure!(
            matches.len() == 1,
            "Refresh target identity was not uniquely returned by CLI discovery"
        );
        ensure!(
            !targets
                .iter()
                .any(|t| t.path == identity.path && t.kind == identity.kind),
            "Duplicate refresh target"
        );
        targets.push(matches[0].clone());
    }
    Ok(targets)
}

// Independent CLI wire contract; MCP deliberately imports no engine/core types.
#[derive(Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum AnalysisFailureCode {
    Busy,
    InputsChanged,
    GenerationChanged,
    Cancelled,
    Failed,
}

#[derive(Deserialize)]
struct AnalysisFailure {
    code: AnalysisFailureCode,
    message: String,
}

fn failed_analysis(terminal: Value, cleanup_diagnostic: Option<String>) -> Result<Reply> {
    let failure: AnalysisFailure =
        serde_json::from_value(terminal.clone()).context("Malformed typed CLI failure event")?;
    ensure!(
        !failure.message.is_empty(),
        "CLI failure omitted its message"
    );
    Ok(Reply {
        value: json!({"version":2,"generation":null,"freshness":null,"result":null,"error":{"code":failure.code,"message":failure.message},"cli_event":terminal,"cleanup_diagnostic":cleanup_diagnostic}),
        is_error: true,
    })
}

fn analysis_reply(output: process::Output) -> Result<Reply> {
    let terminal = analysis_terminal(&output, "complete")?;
    if terminal["event"] == "failed" {
        return failed_analysis(terminal, output.cleanup_diagnostic);
    }
    validate_complete(&terminal)?;
    process::require_success(&output)?;
    Ok(Reply {
        value: json!({"version":2,"generation":terminal["digest"],"freshness":null,"result":terminal,"error":null}),
        is_error: false,
    })
}

fn analysis_terminal(output: &process::Output, expected: &str) -> Result<Value> {
    parse_analysis_terminal(output, expected).map_err(|error| match &output.cleanup_diagnostic {
        Some(diagnostic) => error.context(diagnostic.clone()),
        None => error,
    })
}

fn parse_analysis_terminal(output: &process::Output, expected: &str) -> Result<Value> {
    let text = std::str::from_utf8(&output.stdout).context("CLI analysis output is not UTF-8")?;
    let mut events = text.lines();
    let hello: Value = serde_json::from_str(events.next().context("CLI omitted protocol hello")?)?;
    ensure!(
        hello == json!({"event":"hello","version":2}),
        "Incompatible CLI analysis protocol hello"
    );
    let mut terminal = None;
    for line in events {
        ensure!(
            terminal.is_none(),
            "CLI emitted data after its terminal event"
        );
        let event: Value = serde_json::from_str(line).context("Invalid CLI analysis event JSON")?;
        match event["event"].as_str() {
            Some("progress") => {
                ensure!(event["message"].is_string(), "Malformed CLI progress event");
            }
            Some(variant) if variant == expected || variant == "failed" => terminal = Some(event),
            _ => anyhow::bail!("Unexpected CLI analysis event"),
        }
    }
    terminal.context("CLI omitted terminal analysis event")
}
fn validate_complete(event: &Value) -> Result<()> {
    let digest = event["digest"]
        .as_str()
        .context("CLI completion omitted digest")?;
    ensure!(
        wire::generation(digest),
        "CLI completion returned an invalid digest"
    );
    ensure!(
        event["roots"].is_array()
            && event["fingerprints"].is_array()
            && event["metrics"].is_object()
            && event["engine_versions"].is_string(),
        "Malformed CLI completion metadata"
    );
    wire::snapshots::retention(&event["retention"])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn output(text: &str) -> process::Output {
        process::Output {
            stdout: text.as_bytes().to_vec(),
            stderr: String::new(),
            success: true,
            cleanup_diagnostic: None,
        }
    }
    #[test]
    fn analysis_requires_compatible_hello_terminal_and_successful_exit() {
        for text in [
            "",
            "{\"event\":\"hello\",\"version\":2}\n",
            "{\"event\":\"hello\",\"version\":1}\n",
            "{\"event\":\"hello\",\"version\":1}\n{\"event\":\"complete\",\"digest\":\"bad\"}\n",
        ] {
            assert!(analysis_reply(output(text)).is_err());
        }
        for code in [
            "busy",
            "inputs_changed",
            "generation_changed",
            "cancelled",
            "failed",
        ] {
            let text = format!(
                "{}\n{}\n",
                json!({"event":"hello","version":2}),
                json!({"event":"failed","code":code,"message":"native diagnostic"})
            );
            let mut captured = output(&text);
            captured.success = false;
            captured.cleanup_diagnostic = Some("owned cleanup diagnostic".into());
            let reply = analysis_reply(captured).unwrap();
            assert!(reply.is_error);
            assert_eq!(reply.value["error"]["code"], code);
            assert_eq!(reply.value["error"]["message"], "native diagnostic");
            assert_eq!(reply.value["cli_event"]["code"], code);
            assert_eq!(
                reply.value["cleanup_diagnostic"],
                "owned cleanup diagnostic"
            );
        }
        for terminal in [
            json!({"event":"failed","message":"missing code"}),
            json!({"event":"failed","code":"unknown","message":"unknown code"}),
            json!({"event":"failed","code":null,"message":"null code"}),
            json!({"event":"failed","code":"failed","message":""}),
            json!({"event":"failed","code":"failed"}),
        ] {
            let text = format!("{}\n{terminal}\n", json!({"event":"hello","version":2}));
            assert!(analysis_reply(output(&text)).is_err());
        }
    }
    #[test]
    fn unknown_refresh_identity_is_not_invented_by_adapter() {
        let discovered: wire::Discovery =
            serde_json::from_value(json!({"targets":[],"default_selection":[]})).unwrap();
        let targets = serde_json::from_value(json!([{"path":"arbitrary","kind":"maven"}])).unwrap();
        assert!(choose_targets(&discovered, targets).is_err());
    }

    #[test]
    fn cargo_settings_are_forwarded_only_when_supplied() {
        for (command, mode) in [
            ("analyze", process::StdinMode::Analysis),
            ("prepare_snapshot", process::StdinMode::SnapshotPreparation),
        ] {
            let frame = json!({"version":2,"command":command});
            let options = json!({
                "features":["backend/cache"],"no_default_features":true,
                "target_triple":"aarch64-apple-darwin"
            });
            let cargo = serde_json::from_value(options.clone()).unwrap();
            let invocation = analysis_invocation(frame.clone(), Some(cargo), mode, None).unwrap();
            let request: Value = serde_json::from_slice(&invocation.input.unwrap()).unwrap();
            assert_eq!(request["cargo"], options);
        }
        let frame = json!({"version":2,"command":"analyze"});
        let invocation =
            analysis_invocation(frame.clone(), None, process::StdinMode::Analysis, None).unwrap();
        let request: Value = serde_json::from_slice(&invocation.input.unwrap()).unwrap();
        assert_eq!(request, frame);
    }
}
