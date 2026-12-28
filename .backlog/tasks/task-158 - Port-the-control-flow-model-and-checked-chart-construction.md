---
id: TASK-158
title: Port the control-flow model and checked chart construction
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:25Z'
updated_date: '2026-12-28T11:44:38Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
references:
  - crates/codecallnavigator-core/src/flow
  - crates/codecallnavigator-core/src/artifact/flow
  - docs/function-flowcharts.md
documentation:
  - doc-37
ordinal: 178000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep compiler-derived flow semantics separate from geometry and widget state.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match inventory, availability, ordered branches, loops, exceptions, cleanup, returns, source offsets, metadata and unsupported constructs. Preserve all supported language-specific paths.
- [x] #2 Verify checked construction, pruning and stable target lookup against frozen charts and malformed inventories. Shared symbol mapping resolves every owned reference.
- [x] #3 Report absent bodies, missing locations and ambiguous targets explicitly while retaining source and certainty.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
TASK-153 is complete. Prepare this independent port in an isolated copy while the preceding headless run uses the main checkout. Model typed statements, expressions, call metadata and source spans. Assemble charts with ordered completion paths for branches, loops, deferred regions and exception cleanup. Validate source ownership, byte limits, metadata, lookup and pruning. Compare actual compiled Rust and Blood charts from portable snapshots. Integrate and verify on develop after TASK-157, then commit separately.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Headless from e46fabe, development and final passed. Mac setup 5.4s, compilation 22.2s, tests 53.5s, cleanup 1.4s. Linux setup 6s, compilation 25s, tests 47.7s, cleanup 0.4s. No window checks selected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added typed flow inventory, symbol mapping and checked chart construction. Boundary queries now share the flow model. See doc-37 for paired coverage.
<!-- SECTION:FINAL_SUMMARY:END -->
