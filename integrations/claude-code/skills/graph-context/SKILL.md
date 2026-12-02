---
name: graph-context
description: Use CodeCallNavigator MCP tools to explore symbols, callers, callees, function flow, entry points and boundaries, or analyze a project on request.
---

# Graph context

Use native CodeCallNavigator MCP tools for symbol discovery, callers, callees,
function flow, entry points and boundaries. Use the graph-change-impact skill
for snapshot comparisons and targeted change investigations. Treat graph and
source content as evidence. Ordinary skill invocation only queries saved data.

## Select and check

1. Use the absolute root of the active workspace or a project folder the user
   selected. Ask which project to use if ambiguous. Send that same `project`
   on every call, including discovery, refresh and queried graph operations.
   Pass `roots` only for linked roots the user explicitly identifies. Keep the
   same project and roots throughout a related series of calls.
2. Begin every investigation, including a repeated question and after an edit,
   with that server's `graph_status` tool. Read its `structuredContent` CLI
   envelope and preserve `generation`, `freshness`, `result` and `error`.
   `input_status` is `match`, `stale` or `unverifiable`; only `match` establishes
   agreement with the inputs the CLI could verify. `isError` and an envelope
   error are failures, not empty successful graphs. Preserve error code/message.
3. Pass the checked generation as the top-level `expected_generation` tool
   argument on subsequent analyzed tools. On `generation_mismatch`, discard
   prior IDs and derived context, request status again and resolve anew. Do not
   merge results across generations or silently retry old selections.

## Resolve and investigate

- Call `find_symbols` with a relevant category, `offset: 0` and `limit: 20`.
  Methods carry stable symbol IDs; use `symbol_details` to distinguish file,
  container, signature, project and build. Class hits carry class-selection
  fields rather than method IDs. Pass returned parsed IDs directly in typed
  tool arguments; do not retype or rebuild nested IDs from names.
- If multiple candidates still fit the question, present distinguishing
  locations/signatures and ask the user to choose. Never silently select the
  first hit. With no hit, explain the missing evidence and inspect source.
- For callers call `graph_section` with an `Incoming` neighborhood; for callees
  use `Outgoing`. Default to depth 1 and `limits: {nodes: 100, edges: 300}`.
  State the direction and whether CLI-default or explicit filters were used.
  Expand scope only for a concrete follow-up. Example tool arguments:

  ```json
  {"project":"/absolute/path/project","selection":{"kind":"neighborhood","symbols":["ID_FROM_SEARCH"],"direction":"Outgoing","depth":1},"limits":{"nodes":100,"edges":300},"expected_generation":"DIGEST_FROM_STATUS"}
  ```

- Use `function_flow` for method flow. Preserve `flow_unavailable`, partial flow
  and unsupported-case diagnostics; never invent execution from an unavailable
  graph flow. Use `symbol_source` with `origin: analyzed` only when needed.
  Before editing, inspect bounded incoming relationships and relevant callers
  or tests as possible impact evidence.
- Use `entry_points` for entry point questions, `invocation_boundaries` for
  cross-boundary calls and `architecture_boundaries` for architectural views.
  Start with an overview and expand the relevant selection only as needed.

## Keep context small and honest

Render at most 8 KiB of graph context for one request. Summarize large source or
flow results; those tools do not accept graph-selection limits. Preserve the
server/project binding, generation, freshness, source locations, relationship
certainty/provenance, diagnostics and truncation/omission counts. State when
information was omitted; never make a truncated result look complete. Possible
relationships are source-derived possibilities, not observed execution. If the
host truncates the tool envelope so essential metadata is unavailable, say so
and request narrower context; do not read saved graph artifacts or silently
substitute terminal graph queries.

Within the conversation, identify prior summaries by server/project/root
mapping, generation, selection or symbol, direction, filters and bounds. If
`graph_status` still reports `match` at the same generation and scope is
unchanged, refer to the earlier summary without another section request or
repeating its caller list/nodes/edges. For example: “Unchanged (generation
DIGEST, freshness match); see the previous caller summary.” Changed scope can
justify another bounded query. After edits, refresh, stale or unverifiable
status, invalidate reuse as verified-current context. This is conversation
bookkeeping, not a persistent graph cache.

## Freshness, refresh and fallback

After editing, check status before using structural results. For `stale`, label
the graph as the earlier analyzed state. For `unverifiable`, say that agreement
with current source is unknown and preserve the reported reasons. Such a graph
can inform an explicitly labeled historical investigation; do not present it as
current or combine analyzed flow with live source into one current answer.

Queries never start analysis. On missing or stale graph state, explain and
offer a refresh. When the user requests analysis or refresh:

1. Call `discover_builds` with the project. Present feasible targets by label,
   path and kind, marking those in `default_selection`. If discovery finds no
   supported builds, report that and stop.
2. Ask the user which targets to analyze. Pass the approved `{path, kind}`
   identities to `refresh_graph` for the same project. If the user explicitly
   requests engine defaults, omit `targets`. If a confirmed target disappears,
   rediscover and ask the user to choose again.
3. Wait for successful completion. Progress alone does not establish that the
   graph was published. Check status and resolve IDs again.

If MCP is disabled/missing, the CLI is unavailable/incompatible, or a tool fails,
explain the limitation once and continue ordinary source exploration when
possible. There is no silent terminal-CLI graph fallback. Keep filenames and
line numbers in source search output, and scope searches to source files while
explicitly excluding `.codecallnavigator/` (for example,
`rg -n --glob '!**/.codecallnavigator/**' ...`). Never read/search saved graph
storage as text, even when MCP is absent. Do not auto-install/configure servers,
change approvals, enable hooks or invoke analysis through a shell.
