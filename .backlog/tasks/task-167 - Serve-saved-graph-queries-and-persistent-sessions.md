---
id: TASK-167
title: Serve saved graph queries and persistent sessions
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:31Z'
updated_date: '2026-12-29T17:38:42Z'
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
- [x] #1 Compare status, snapshot, search, symbol, source, live preview, explorer, architecture, entry points, invocation and architecture boundaries, selection, render_selection, neighbors and inspect results with Rust.
- [x] #2 Verify exact generation and snapshot offsets, complete render and inspect variants, distinctions between bounded and full queries, root containment, missing source and retry behavior.
- [x] #3 Run repeated queries with cold, warm and replaced artifacts. Verify framing, byte budgets, stale requests, one-shot equivalence and session teardown.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the tested TASK-166 CLI while its native desktop rerun remains pending. Exercise paired saved graphs and session mutation cases through both real engines. Load and validate a captured structure under catalog ownership, reuse only one generation and ordered root mapping, refresh metadata and freshness every request and avoid flow hydration. Delegate semantic projections to core. Enforce filesystem containment for live reads. Compare bounded and complete results and record parity in doc-37.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented the 15 structural query operations and generation-scoped reuse. See doc-37 for paired cases and wire replacement criteria. Two first-run fixture assumptions about canonical order and class grouping were corrected. The rerun passed 7/7 development stages from 36cf53b, and 70/73 final stages from 643232f, including all 16 new integration cases. Setup 14.4s, compilation 562.8s, tests and gates 1089.8s, cleanup 10.0s, other 227.9s. The Mac was locked for C# desktop, flow comparison and flow expansion acceptance. Keep open and rerun from 643232f.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added saved graph navigation and persistent queries. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
