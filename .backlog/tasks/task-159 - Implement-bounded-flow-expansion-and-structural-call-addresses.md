---
id: TASK-159
title: Implement bounded flow expansion and structural call addresses
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:26Z'
updated_date: '2026-12-28T11:47:08Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-158
  - TASK-156
references:
  - crates/codecallnavigator-core/src/flow/expanded
  - crates/codecallnavigator-core/src/query/expansion.rs
  - docs/cli-queries.md
documentation:
  - doc-37
ordinal: 179000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Repeated invocations and recursion must be addressable without conflating identical methods.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare structural occurrence IDs, explicit dispatch choices, entry, return, throw and cleanup edges, recursive stops, sibling expansions and exact owned source binding.
- [x] #2 Exercise each documented depth, count, byte and source budget at and beyond its limit. Preserve caller paths and explain unsupported synchronous, async and deferred boundaries.
- [x] #3 Demonstrate independent collapse and deterministic replay without changing the saved graph.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
TASK-156 is complete. TASK-158 passed isolated Linux parity, including the 104-function corpus. Stage expansion only on that isolated implementation until TASK-158 has been committed and pushed. Give calls structural IR paths before assembly. Distinguish repeated cleanup routes, caller paths and full dispatch choices. Record origins and source ownership on the shared builder, run bounded assembly with stopped-child retry and pruning remap, and compare actual expanded output with Rust including malformed requests and budget edges. Verify and deliver separately after TASK-158.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 32b6f93, development and final passed. Mac setup 6.7s, compilation 25s, tests 56.1s, cleanup 1.6s. Offline Linux setup 6s, compilation 27.6s, tests 51.2s, cleanup 0.3s. No windows selected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented structural call paths and bounded deterministic expansion on selected flow copies, including typed stop reasons and exact source ownership.
<!-- SECTION:FINAL_SUMMARY:END -->
