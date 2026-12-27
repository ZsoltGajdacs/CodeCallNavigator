---
id: TASK-178
title: Expose complete revision, class and flow comparison queries
status: To Do
assignee: []
created_date: '2026-12-27T19:04:50Z'
updated_date: '2026-12-27T19:22:46Z'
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
- [ ] #1 Compare Git source changes including staged, unstaged and untracked files, changed classes and methods, source pairs, flow catalog and detail, class flows and impact preview.
- [ ] #2 Verify local comparison with missing snapshots, manual counterparts, exact endpoint digests, snapshot variants, pagination, stale comparison tokens and exit codes for equality, differences and failures.
- [ ] #3 Read-only operations never fetch, prepare, check out or silently replace a snapshot. Preserve partial availability and per-side diagnostics.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
