---
id: TASK-184
title: Build the generation-bound desktop CLI client
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:01Z'
updated_date: '2026-12-29T21:29:05Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-213
references:
  - src/engine_client
  - src/graph_queries
  - docs/cli-queries.md
ordinal: 204000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the experiment's per-operation rehydration with the reference persistent query-session and separate analysis and observation lifetimes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Negotiate capabilities, versioned framing, digest checks and immutable project, root and generation context. Exercise every typed operation, full render_selection and inspect with real Blood and Rust executables.
- [x] #2 Serialize session requests, recover from process failure, bound buffers, cancel blocked work and reject stale responses. No direct source, canonical file or graph SQLite queries in production.
- [x] #3 Measure first graph, repeated search and refocus, idle release and child peak RSS against one-shot operation. Keep CLI compatibility as the only engine integration.
- [x] #4 Keep session handles and CLI wire types private to desktop. Convert results into generation-bound application data and publish typed failures without exposing a process API to ui.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Keep the CLI contract private inside desktop. Use the existing process primitives to own serialized query sessions with bounded I/O, cancellation and reset. Negotiate versioned operations, bind roots and generation and decode all 27 query results into application data. Exercise real Rust and Blood CLIs, oversized render and inspect, fault probes, idle release and timed persistent versus one-shot query measurements through the selector. Stage the probe separately and retain the presentation-only UI boundary.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented a private, serialized desktop CLI session and typed responses, checked all operations against both executables and measured idle release and query cost. The UI has no access to the process or wire format.
<!-- SECTION:FINAL_SUMMARY:END -->
