---
id: TASK-184
title: Build the generation-bound desktop CLI client
status: To Do
assignee: []
created_date: '2026-12-27T19:05:01Z'
updated_date: '2026-12-27T19:23:26Z'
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
- [ ] #1 Negotiate capabilities, versioned framing, digest checks and immutable project, root and generation context. Exercise every typed operation, full render_selection and inspect with real Blood and Rust executables.
- [ ] #2 Serialize session requests, recover from process failure, bound buffers, cancel blocked work and reject stale responses. No direct source, canonical file or graph SQLite queries in production.
- [ ] #3 Measure first graph, repeated search and refocus, idle release and child peak RSS against one-shot operation. Keep CLI compatibility as the only engine integration.
- [ ] #4 Keep session handles and CLI wire types private to desktop. Convert results into generation-bound application data and publish typed failures without exposing a process API to ui.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
