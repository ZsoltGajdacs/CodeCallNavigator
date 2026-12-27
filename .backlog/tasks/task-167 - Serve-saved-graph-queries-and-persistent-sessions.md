---
id: TASK-167
title: Serve saved graph queries and persistent sessions
status: To Do
assignee: []
created_date: '2026-12-27T19:04:31Z'
updated_date: '2026-12-27T19:22:44Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-166
references:
  - crates/codecallnavigator-engine/src/entrypoints/query_executor.rs
  - crates/codecallnavigator-engine/src/entrypoints/query_session.rs
  - docs/cli-queries.md
ordinal: 187000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Avoid the prototype's repeated CLI graph hydration. Give each session one immutable generation context.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare status, snapshot, search, symbol, source, live preview, explorer, architecture, entry points, invocation and architecture boundaries, selection, render_selection, neighbors and inspect results with Rust.
- [ ] #2 Verify exact generation and snapshot offsets, complete render and inspect variants, distinctions between bounded and full queries, root containment, missing source and retry behavior.
- [ ] #3 Run repeated queries with cold, warm and replaced artifacts. Verify framing, byte budgets, stale requests, one-shot equivalence and session teardown.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
