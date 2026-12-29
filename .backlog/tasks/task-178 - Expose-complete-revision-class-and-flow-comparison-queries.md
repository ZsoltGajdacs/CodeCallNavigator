---
id: TASK-178
title: Expose complete revision, class and flow comparison queries
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:50Z'
updated_date: '2026-12-29T17:38:43Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-177
  - TASK-168
references:
  - crates/codecallnavigator-engine/src/entrypoints/comparison
  - crates/codecallnavigator-engine/src/entrypoints/class_flow_comparison.rs
  - crates/codecallnavigator-engine/src/entrypoints/flow_comparison.rs
  - docs/cli-queries.md
ordinal: 198000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use core comparisons across the terminal, desktop and MCP consumers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare Git source changes including staged, unstaged and untracked files, changed classes and methods, source pairs, flow catalog and detail, class flows and impact preview.
- [x] #2 Verify local comparison with missing snapshots, manual counterparts, exact endpoint digests, snapshot variants, pagination, stale comparison tokens and exit codes for equality, differences and failures.
- [x] #3 Read-only operations never fetch, prepare, check out or silently replace a snapshot. Preserve partial availability and per-side diagnostics.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build strict and partial revision readers over verified immutable captures. Bind graph and Git comparisons to exact endpoints, page by wire size, reuse core diff and flow policies and add class graph navigation. Capture local edits and impact without modifying the checkout. Compare Rust and Blood CLI and query results for variants, unavailable evidence, manual counterparts, stale tokens, staged and unstaged changes, untracked files and line endings. Commit after TASK-177.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare pkg/diff and pkg/git against Rust for staged, unstaged, untracked, renamed and missing files, CRLF, missing final newlines and ambiguous hunks. Check source spans, deterministic order and read-only behavior. Keep class and flow matching in core.

Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on 6417413 passed Mac development. Linux verification from d46288e included preceding changes. Setup 11.171 s, compilation 157.818 s, execution 641.003 s, cleanup 1.034 s. Linux ARM64 passed 14/14 stages including 136 integrations. Native verification remains open for the cumulative macOS selector from 643232f. Mac development setup 3.903 s, compilation 100.948 s, execution 37.803 s and cleanup 2.063 s.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added revision, class and flow comparison queries. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
