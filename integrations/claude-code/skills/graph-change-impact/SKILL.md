---
name: graph-change-impact
description: Use CodeCallNavigator MCP tools to compare graph snapshots and investigate the possible structural impact of source changes.
---

# Graph change impact

Use native CodeCallNavigator MCP tools to compare saved revisions or investigate
the possible structural impact of source changes. Use the absolute root of the
active workspace or a project folder the user selected. If ambiguous, ask which
folder to use. Send the same `project` on each call and preserve any explicitly
selected linked roots on supported graph queries.

- Begin with `graph_status` before using a saved working graph. Preserve the
  reported generation and freshness. A missing working graph may still leave
  retained revision graphs available. Use `graph_snapshot_status` for the
  requested revision and summarize any missing coverage.
- Use `preview_graph_impact` for a possible-impact assessment from an analyzed
  baseline and source changes. For changes between saved graphs use
  `compare_changes` with its list selection first, or `compare_graphs` for graph
  changes. Use the requested base and head. Keep `WORKTREE` explicit in
  follow-ups when comparing with the saved working graph.
- Request a small page and inspect only relevant changes. Use the returned
  comparison ID as `expected_comparison` when paging or drilling down, and pass
  the status generation as `expected_generation` on calls that accept it for a
  working graph. On `comparison_mismatch` or `generation_mismatch`, discard
  the affected results and start the investigation again. Use returned method
  or class identities for flow comparisons.
- Summarize changed locations, the analyzed revisions, freshness, likely
  affected callers or entry points and any omitted or unsupported evidence.
  A static call relationship establishes possible impact and its provenance.
  Use the graph-context skill for a bounded neighborhood around one symbol.

A query never builds or refreshes an artifact. Ask before calling
`prepare_graph_snapshot` for a missing revision or `refresh_graph` for the
working tree. Follow the graph-context skill's build-selection flow for a
working-tree refresh. After analysis completes, resolve the graph status,
generations and comparison IDs again.

If MCP or the required operation is unavailable, explain the limitation and
inspect ordinary source or source diffs where possible. Exclude
`.codecallnavigator/` from source searches. Use the native MCP interface for
all graph calls.
