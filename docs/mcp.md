# CLI-backed MCP

`codecallnavigator-mcp` is an independently installable Rust executable using the
[official Rust MCP SDK](https://docs.rs/rmcp/3.6.0/rmcp/) and stdio transport.
Install the matching engine distribution with `ccnavigator` on PATH, then install the
adapter with `cargo install --locked --path crates/codecallnavigator-mcp`.
The package has no dependency on the core, engine or desktop libraries, including
in tests. Its only runtime graph interface is the configured CLI process.

To produce and verify the independent binary/source packages locally:

```sh
python3.13 tools/package_mcp.py --engine /absolute/path/codecallnavigator-engine
```

The binary is placed at `dist/CodeCallNavigatorMcp/bin/codecallnavigator-mcp`,
alongside a guide and license notices. The ZIP and source `.crate` are in `dist/`.
The package contains no engine or analyzer resources.

For the combined app, runtime and plugin installer, see
[Agent companion integrations](agent-integrations.md). A direct stdio registration
for an independently installed server uses the following command and arguments.

```json
{
  "command": "codecallnavigator-mcp",
  "args": ["--engine", "ccnavigator"]
}
```

All tool calls take an absolute `project` path. Each call carries its own project,
so a single user-level server works across projects. Some calls also accept a
`roots` object that maps linked-root names to absolute paths. Use it only with
explicitly selected roots. The name `repo` is reserved for the project. The CLI
owns project resolution, source confinement, and artifact access.

```json
{
  "name": "graph_status",
  "arguments": {
    "project": "/absolute/path/project",
    "roots": {"linked": "/absolute/path/linked"}
  }
}
```

Startup requires CLI query contract version 2, generation binding, and every
advertised operation used by the tools. Incompatible capabilities or a failed
capabilities process prevent startup. MCP negotiation is handled by the SDK;
stdout carries MCP messages only and startup failures go to stderr.
Freshness observation v1 is optional at startup: older compatible CLIs retain
their existing tools, while `graph_freshness` returns `unsupported_capability`.
Explicit refresh also requires advertised `analysis_session` v1 support. A missing
or incompatible capability makes `refresh_graph` return `unsupported_capability`
without discovery or compilation; read-only tools remain available. Refresh stays
a bounded one-shot operation and preserves the CLI typed failure code and message
(`busy`, `inputs_changed`, `generation_changed`, `cancelled`, or `failed`).
Capabilities are negotiated for the server lifetime; restart the MCP server
after upgrading the configured CLI.

## Tools and arguments

Every tool takes the required `project` argument in addition to the arguments
listed below. Graph query tools and `refresh_graph` accept optional `roots`.
All argument objects reject unknown fields. Related analyzed queries can carry
`expected_generation`, a 64-character hexadecimal CLI digest. A generation
mismatch is an explicit CLI error; request status again before combining results.
For graphs produced by analysis, `graph_status` exposes the engine’s
`result.effective_analysis` metadata, including the resolved build targets and
analyzers actually used.

Analysis starts through an explicit `refresh_graph` or `prepare_graph_snapshot` request.
Both tools forward CLI analysis messages as `notifications/progress` when the
caller includes `_meta.progressToken`. Intermediate progress may be skipped
when delivery cannot keep up. The final tool result uses the same format with
or without a progress token.

| Tool | Arguments |
| --- | --- |
| `compare_graphs` | `base`, `head?` (`WORKTREE`), `base_snapshot?`, `head_snapshot?`, `offset?` (0), `limit?` (100; 1–500), `expected_comparison?`, `expected_generation?` |
| `compare_function_flows` | `base`, `head?`, `base_snapshot?`, `head_snapshot?`, `selection`, `expected_comparison?` |
| `compare_changes` | `base`, `head?` (`WORKTREE`), `base_snapshot?`, `head_snapshot?`, `selection`, `expected_comparison?`, `expected_generation?` |
| `compare_source_changes` | `base`, `head?` (`WORKTREE`), `base_snapshot?`, `head_snapshot?` (commit only), `selection`, `expected_comparison?` |
| `compare_class_flows` | `base`, `head?` (`WORKTREE`), `base_snapshot?`, `head_snapshot?`, `id`, `depth?` (1–64, default 1), `expected_comparison`, `expected_generation?` |
| `preview_graph_impact` | `base`, `head?` (`WORKTREE`), `base_snapshot?` |
| `graph_snapshot_status` | `revision` |
| `prepare_graph_snapshot` | `revision`, `targets?` (project-relative build paths), `cargo?` |
| `graph_status` | `expected_generation?` |
| `graph_freshness` | `expected_generation?` |
| `find_symbols` | `text`, `category?` (`all`, `classes`, `methods`), `offset?` (0), `limit?` (50; 1–200), `expected_generation?` |
| `symbol_details` | `symbol`, `expected_generation?` |
| `graph_section` | `selection`, `filter?`, `limits?`, `expected_generation?` |
| `entry_points` | `selection` (overview, catalog, focus, or search), `filter?`, `expected_generation` |
| `invocation_boundaries` | `selection` (overview, catalog, detail, or neighborhood), `filter?`, `expected_generation` |
| `architecture_boundaries` | `selection` (overview, detail, or evidence), `mode?`, `filter?`, `expected_generation` |
| `neighbors` | `symbol`, `filter?`, `limits?`, `expected_generation?` |
| `symbol_source` | `symbol`, `origin?` (`analyzed` or `live`, default analyzed), `expected_generation?` |
| `function_flow` | `symbol`, `expected_generation?` |
| `explore_directory` | `path`, `offset?` (0), `limit?` (1000; 1–1000), `expected_generation?` |
| `discover_builds` | project only |
| `refresh_graph` | `targets?` (array of `{path, kind}` identities returned by `discover_builds`), `cargo?` |

Cargo discovery returns Rust sources with kind `cargo`. Both analysis tools accept
`cargo` with `features` (an array of feature names), `no_default_features` (false by
default), and an optional `target_triple`. Omit the object to use Cargo defaults.
The configured CLI evaluates the selected Cargo sources and requires at least
one Cargo source when options are supplied. These options require the CLI to
advertise `cargo_analysis` version 1.

The three connection-view tools appear when the installed CLI advertises the
corresponding version-1 operations. They accept the CLI selection shapes and use
the generation returned by `graph_status` or `refresh_graph`.

Search text and identities/paths are limited to 16 KiB. Graph limits require both
`nodes` (1–1500) and `edges` (1–6000). Neighborhood roots require 1–1500 stable
symbol IDs. Traversal depth is 0–64. The explorer tool deliberately caps each page
at 1000 entries; callers use returned pagination metadata for later pages.

Selections use the CLI's tagged objects:

```json
{"kind":"overview"}
{"kind":"entry_points","direction":"Outgoing","depth":2}
{"kind":"neighborhood","symbols":["stable-symbol-id"],"direction":"Both","depth":1}
{"kind":"path","from":"stable-a","to":"stable-b"}
{"kind":"file","file":"CLI-returned-file"}
{"kind":"class","build":"CLI-returned-build","project":"CLI-returned-project","container":"ClassName"}
```

Explicit relationship filters require version 2 and both independent arrays;
empty arrays preserve the caller's selection rather than applying defaults:

```json
{
  "version": 2,
  "include_tests": false,
  "include_generated": false,
  "include_unavailable": false,
  "relationship_kinds": ["call", "function_reference"],
  "target_resolutions": ["direct", "possible"]
}
```

Relationship kinds also include `framework_lifecycle`, `http_navigation`, and
`other`; resolutions also include `virtual_dispatch` and `other`. Omitting the
filter delegates defaults to the CLI. The adapter validates shapes/bounds only;
search, traversal, class membership, certainty and flow support remain CLI-owned.

## Responses, refresh and cancellation

`graph_freshness` forwards the CLI's one-shot [saved-input observation](cli-queries.md#saved-input-freshness-observations)
with its generation, content-derived input revision, typed
`match`/`stale`/`unverifiable` status, coverage, limitations and measured verification
duration. It requires the negotiated freshness-v1 operation and currently supports
the explicitly limited `verified_polling` mode. Complete observed-input coverage
does not certify the build environment or include unsaved editor buffers.
The adapter validates required wire fields, finite timing, digest/envelope binding,
bounded reasons and the explicit legacy-summary conversion, then forwards the
complete envelope unchanged. It starts one ordinary CLI query, owns no observer
or watcher, and never refreshes implicitly. An unavailable optional capability
affects only this tool; keep the same explicit project and linked roots across related calls.

`compare_graphs` forwards the CLI's [Git comparison contract](cli-queries.md#git-graph-comparison).
It reads a saved commit snapshot against the saved working graph by default, or
compares two explicit revisions. The local graph library supplies both endpoints.
It returns paged changes, including flows and analysis metadata. Carry
`comparison_id` as `expected_comparison` on subsequent pages and follow
`next_offset`. Ref or artifact changes fail with `comparison_mismatch`. A verified
commit target has null freshness, while a working target reports observed-input
freshness and may be stale. Never interpret a saved graph as unsaved editor state.
The 24 MiB CLI page budget is below the adapter's 32 MiB transport limit.
Startup requires comparison format 1 with snapshot binding and the `compare`
query capability; older CLIs must be upgraded with this adapter.

`compare_changes` forwards the CLI's [compact change comparison](cli-queries.md#changed-classes-methods-and-files)
when the installed engine advertises it. Select `list` to discover changes or
`source_diff` to fetch unified hunks by change ID. Pass `expected_comparison`
when paging or fetching source. Use the returned method `symbol` with
`compare_function_flows` for the paired charts.

`compare_source_changes` forwards the CLI's
[Git source comparison](cli-queries.md#git-source-changes) when the engine
advertises version 1. It lists changed files between the selected commits or
against the net Worktree contents. Saved graphs, when available, add class,
method and entry-point information. Select `list` for a page or `source_diff`
with a returned change ID for its file diff. On follow-ups, use the resolved
commit SHAs, keep `WORKTREE` for a Worktree After side and pass the source
`comparison_id` as `expected_comparison`. A subsequent edit can return
`comparison_mismatch`. Start a fresh comparison at offset 0 to reload.
Use the separate `graph_comparison_id`, when present, to bind graph detail
requests using the requested refs and graph snapshot selectors from that
comparison. The source query itself carries no graph generation.

Use `compare_class_flows` with the class row's `id` for the
[class-to-class call graph](cli-queries.md#class-flow-comparison). Pass the
list's `comparison_id` as `expected_comparison` and reuse its refs and
snapshot selectors. For a Git source comparison, pass the list's
`graph_comparison_id` as `expected_comparison`. The result gives
caller-to-callee links and per-side resolution counts within the requested
depth of the selected class. The tool is available when the installed engine
advertises class flow comparison version 1. Depths greater than 1 require the
engine to advertise a matching `maximum_depth`.

`preview_graph_impact` uses one saved baseline graph and the tracked source diff
to report potential caller impact. The response identifies the baseline and
head, includes old-side changed ranges and their resolved baseline symbols, and
reports any unmapped or truncated coverage. `WORKTREE` includes tracked changes
on disk. New paths have no matching baseline range. Use
`graph_snapshot_status` to find locally retained variants and
`prepare_graph_snapshot` to explicitly prepare a missing baseline. The
preview itself never checks out or compiles a revision. It requires optional
`impact_preview` v1 support. An older compatible CLI returns
`unsupported_capability` for this tool.

A graph tool's `structuredContent` is the complete CLI query envelope, unchanged,
including generation, freshness, provenance, diagnostic and truncation metadata.
A short text content block accompanies it. CLI error envelopes set MCP `isError`
and retain the original error code/message. Invalid arguments use
`invalid_arguments`; process, malformed-wire and deadline failures use
`cli_transport_error`. Unknown tools are MCP method-not-found errors. Discovery
returns the CLI's complete discovery object. The CLI owns graph algorithms and
snapshot storage.

Refresh first runs CLI discovery. Omitted targets select exactly the CLI's
`default_selection` identities; explicit identities must match discovered DTOs.
The adapter never computes build-selection policy. It validates the `serve-once`
version-2 hello before sending `analyze`, sets `failure_version=1` and
`infer_linked_roots=false`, supplies
only explicitly supplied linked roots, and keeps stdin open during analysis. Progress and
exactly one terminal event must be well formed. Success additionally requires a
successful process exit. Completion is wrapped in a version-2 envelope with the
publication digest as `generation` and the full completion event as `result`;
failed analysis returns `analysis_failed` and preserves its original `cli_event`.

Each operation starts one CLI subprocess. Async reads/writes observe cancellation
and deadlines, including blocked stdin writes. Requests are limited to 4 MiB,
stdout to 32 MiB, and captured stderr to 64 KiB (excess stderr is drained). Query
and discovery deadlines are 120 seconds, capability discovery 15 seconds, and
explicit refresh 30 minutes. A too-large response fails explicitly.

MCP cancellation, dropped request futures and client disconnect cancel owned
supervisors. Analysis receives cooperative EOF cancellation with a five-second
grace period; queries terminate immediately. Forced termination/reaping is bounded
by another five seconds. Unix subprocess groups and bounded live OS PID/PPID/PGID
inventories support analysis cleanup, including descendants that establish
separate analyzer groups. Query errors do not require process-table inspection.
Unavailable inspection and analysis exits before live inventory are explicitly
reported as unverified cleanup. An abrupt CLI crash can orphan a newly spawned
independent group before it can be observed; the adapter cannot guarantee cleanup
in that case and reports this uncertainty. It does not retain a long-running
cache of process IDs that could be reused by unrelated processes.
Server shutdown waits for all owned supervisors before leaving the async runtime.

The installed CLI must support query contract version 2 and version-2 saved graph
bundles. Reanalyze projects with old single-file graphs. MCP continues to delegate
all storage, decompression and flow loading to the CLI; ordinary tools do not
manage residency or start analysis.
