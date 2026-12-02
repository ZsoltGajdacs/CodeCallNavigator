use crate::{
    arguments::*,
    backend::{AnalysisControl, Backend, Reply},
};
use rmcp::{ErrorData, RoleServer, ServerHandler, model::*, service::RequestContext};
use schemars::{JsonSchema, schema_for};
use serde_json::{Value, json};
use std::future::Future;
use tokio::sync::mpsc;

pub struct Server {
    pub backend: Backend,
}
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::from_build_env())
            .with_instructions("Each tool call requires the absolute project path. Graph queries are read-only. Use discover_builds and explicit refresh_graph to analyze the working tree. Use graph_snapshot_status to look up retained revisions and prepare_graph_snapshot to explicitly build a missing snapshot. Preserve expected_generation or expected_comparison across related queries. Static relationships express certainty/provenance, not proof of runtime execution.")
    }
    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: definitions(&self.backend),
            ..Default::default()
        })
    }
    fn get_tool(&self, name: &str) -> Option<Tool> {
        definitions(&self.backend)
            .into_iter()
            .find(|tool| tool.name == name)
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        if self.get_tool(request.name.as_ref()).is_none() {
            return Err(ErrorData::method_not_found::<CallToolRequestMethod>());
        }
        let mut arguments = request.arguments.unwrap_or_default();
        let scope = match scope::Scope::take(request.name.as_ref(), &mut arguments) {
            Ok(scope) => scope,
            Err(error) => return Ok(failure("invalid_arguments", format!("{error:#}")).into()),
        };
        let operation = match operation(request.name.as_ref(), Value::Object(arguments)) {
            Ok(operation) => operation,
            Err(error) => return Ok(failure("invalid_arguments", error).into()),
        };
        let reply = match operation {
            Operation::Discover => self
                .backend
                .discovery(&scope.project, &context.ct)
                .await
                .map(|value| Reply {
                    value,
                    is_error: false,
                }),
            Operation::Refresh(args) => {
                with_progress(&context, |control| {
                    self.backend.refresh(&scope, args, control)
                })
                .await
            }
            Operation::PrepareSnapshot(args) => {
                with_progress(&context, |control| {
                    self.backend.prepare_snapshot(&scope.project, args, control)
                })
                .await
            }
            Operation::Query(query) => self.backend.query(&scope, query, &context.ct).await,
        };
        Ok(match reply {
            Ok(reply) => result(reply),
            Err(error) => failure("cli_transport_error", format!("{error:#}")),
        }
        .into())
    }
}

enum Operation {
    Discover,
    Refresh(RefreshArgs),
    PrepareSnapshot(PrepareSnapshotArgs),
    Query(Query),
}

fn operation(name: &str, arguments: Value) -> anyhow::Result<Operation> {
    Ok(match name {
        "discover_builds" => {
            serde_json::from_value::<Empty>(arguments)?;
            Operation::Discover
        }
        "refresh_graph" => {
            let args = serde_json::from_value::<RefreshArgs>(arguments)?;
            args.validate()?;
            Operation::Refresh(args)
        }
        "prepare_graph_snapshot" => {
            let args = serde_json::from_value::<PrepareSnapshotArgs>(arguments)?;
            args.validate()?;
            Operation::PrepareSnapshot(args)
        }
        name => Operation::Query(crate::arguments::parse(name, arguments)?),
    })
}

async fn with_progress<'a, F: Future<Output = anyhow::Result<Reply>>>(
    context: &'a RequestContext<RoleServer>,
    operation: impl FnOnce(AnalysisControl<'a>) -> F,
) -> anyhow::Result<Reply> {
    let control = |progress| AnalysisControl {
        cancellation: &context.ct,
        progress,
    };
    let Some(token) = context.meta.get_progress_token() else {
        return operation(control(None)).await;
    };
    let (sender, mut progress) = mpsc::channel(32);
    let analysis = operation(control(Some(sender)));
    tokio::pin!(analysis);
    let mut count = 0.0;
    loop {
        let message = tokio::select! {
            result = &mut analysis => return result,
            message = progress.recv() => message,
        };
        let Some(message) = message else {
            return analysis.await;
        };
        count += 1.0;
        let notify = context.peer.notify_progress(
            ProgressNotificationParam::new(token.clone(), count).with_message(message),
        );
        tokio::select! {
            result = &mut analysis => return result,
            sent = notify => {
                if sent.is_err() {
                    return analysis.await;
                }
            }
        }
    }
}
fn result(reply: Reply) -> CallToolResult {
    let summary = if reply.is_error {
        format!(
            "CLI error {}: {}",
            reply.value["error"]["code"].as_str().unwrap_or("unknown"),
            reply.value["error"]["message"]
                .as_str()
                .unwrap_or("CLI operation failed")
        )
    } else {
        "CLI operation completed; structuredContent contains the full response and metadata.".into()
    };
    let mut result = CallToolResult::structured(reply.value);
    result.content = vec![ContentBlock::text(summary)];
    result.is_error = Some(reply.is_error);
    result
}
fn failure(code: &str, message: impl std::fmt::Display) -> CallToolResult {
    result(Reply {
        value: json!({"version":2,"generation":null,"freshness":null,"result":null,"error":{"code":code,"message":message.to_string()}}),
        is_error: true,
    })
}
fn tool<T: JsonSchema>(name: &'static str, description: &'static str, read_only: bool) -> Tool {
    let mut schema = schema_for!(T).to_value();
    scope::add_to_schema(name, &mut schema);
    let mut tool = Tool::new(
        name,
        description,
        schema.as_object().expect("object schema").clone(),
    );
    tool.annotations = Some(
        ToolAnnotations::new()
            .read_only(read_only)
            .destructive(false)
            .idempotent(read_only)
            .open_world(false),
    );
    tool
}
fn snapshot_tools(backend: &Backend) -> Vec<Tool> {
    let mut tools = vec![
        tool::<CompareArgs>(
            "compare_graphs",
            "Compare saved graphs from committed or local snapshots, or use saved WORKTREE as head. Returns paged differences; carry expected_comparison and snapshot IDs across pages. Never builds a graph.",
            true,
        ),
        tool::<FlowComparisonArgs>(
            "compare_function_flows",
            "List comparable functions or inspect before/after flows using saved graph endpoints. Carry expected_comparison and snapshot IDs into subsequent requests.",
            true,
        ),
        tool::<ImpactPreviewArgs>(
            "preview_graph_impact",
            "Preview potential impact from one saved baseline graph and a tracked source diff. Shows changed ranges, baseline symbols and caller paths, and unresolved coverage. Never checks out or compiles a revision.",
            true,
        ),
        tool::<SnapshotStatusArgs>(
            "graph_snapshot_status",
            "Resolve a revision and list its retained local graph snapshot variants and cache location. Never builds a graph.",
            true,
        ),
        tool::<PrepareSnapshotArgs>(
            "prepare_graph_snapshot",
            "Explicitly analyze an exact revision in a temporary worktree and retain the local snapshot. Uses the revision's default builds if targets are omitted. Accepts Cargo variant settings, cancellation, and progress notifications.",
            false,
        ),
    ];
    if backend.supports_comparison_changes() {
        tools.push(tool::<CompareChangesArgs>(
            "compare_changes",
            "List changed classes, methods and files with affected entry points, or fetch a unified source diff by change ID. Carry expected_comparison and snapshot IDs across pages and detail requests. Use compare_function_flows with a method symbol for its paired charts.",
            true,
        ));
    }
    if backend.supports_git_comparison_changes() {
        tools.push(tool::<CompareSourceChangesArgs>(
            "compare_source_changes",
            "List actual Git source changes or fetch a unified diff by change ID. Graphs add class, method and entry-point information when available. Carry the source comparison ID across pages and previews. Reload the list if a Worktree edit changes the binding.",
            true,
        ));
    }
    if backend.supports_class_flow_comparison() {
        tools.push(tool::<ClassFlowComparisonArgs>(
            "compare_class_flows",
            "Get directed Before and After calls within the requested caller and callee depth of a class. Depth defaults to 1. Larger depths require support from the configured CLI. Pass a class ID from compare_changes with the same revisions, snapshot IDs and expected_comparison.",
            true,
        ));
    }
    tools
}

fn add_view_tools(backend: &Backend, tools: &mut Vec<Tool>) {
    if backend.supports_view("entry_points") {
        tools.push(tool::<views::ViewArgs<views::EntrySelection>>(
            "entry_points",
            "Inspect recognized application starts and framework handlers by overview, catalog, search, or focus. Requires the saved graph generation.",
            true,
        ));
    }
    if backend.supports_view("invocation_boundaries") {
        tools.push(tool::<views::ViewArgs<views::InvocationSelection>>(
            "invocation_boundaries",
            "Inspect call boundaries by overview, catalog, gateway detail, or bounded neighborhood. Requires the saved graph generation.",
            true,
        ));
    }
    if backend.supports_view("architecture_boundaries") {
        tools.push(tool::<views::ArchitectureArgs>(
            "architecture_boundaries",
            "Inspect architecture styles, build modules, and supporting evidence. Requires the saved graph generation.",
            true,
        ));
    }
}

fn definitions(backend: &Backend) -> Vec<Tool> {
    let mut tools = snapshot_tools(backend);
    add_view_tools(backend, &mut tools);
    tools.extend([
        tool::<GraphArgs>(
            "graph_status",
            "Saved graph generation, freshness, counts and diagnostics; never analyzes.",
            true,
        ),
        tool::<GraphArgs>(
            "graph_freshness",
            "Generation-bound saved-input observation with match/stale/unverifiable status, live input revision and limitations. Requires CLI freshness v1; never watches or analyzes.",
            true,
        ),
        tool::<SearchArgs>(
            "find_symbols",
            "Bounded stable symbol/class search (limit1..200); query version1.",
            true,
        ),
        tool::<SymbolArgs>(
            "symbol_details",
            "Stable symbol details, locations, certainty/provenance and diagnostics.",
            true,
        ),
        tool::<SectionArgs>(
            "graph_section",
            "Bounded overview, entry-point, neighborhood, path, file or class selection. Explicit filters require version2; limits at most1500nodes/6000edges; depth<=64.",
            true,
        ),
        tool::<NeighborArgs>(
            "neighbors",
            "Bounded incident/adjacent graph results with independent relationship filters.",
            true,
        ),
        tool::<SourceArgs>(
            "symbol_source",
            "CLI-owned analyzed or live source for a stable symbol identity.",
            true,
        ),
        tool::<SymbolArgs>(
            "function_flow",
            "CLI-owned immutable function flow, with unsupported-capability diagnostics.",
            true,
        ),
        tool::<DirectoryArgs>(
            "explore_directory",
            "Paged live explorer through CLI, restricted to request roots (limit1..1000).",
            true,
        ),
        tool::<Empty>(
            "discover_builds",
            "CLI build discovery including its default_selection identities.",
            true,
        ),
        tool::<RefreshArgs>(
            "refresh_graph",
            "Explicitly analyze discovered build identities and atomically refresh graph. Omit targets to use CLI defaults. Uses the requested project and linked roots. Accepts Cargo variant settings, cancellation, and progress notifications.",
            false,
        ),
    ]);
    tools
}
