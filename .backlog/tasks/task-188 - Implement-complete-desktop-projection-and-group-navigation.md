---
id: TASK-188
title: Implement complete desktop projection and group navigation
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:08Z'
updated_date: '2026-12-30T08:06:07Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-185
references:
  - src/projection.rs
  - src/projection/groups.rs
  - src/projection/focus.rs
  - src/projection/aggregation.rs
  - src/navigation.rs
ordinal: 208000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace prototype limits and ad hoc direction merging with complete CLI membership followed by presentation-only grouping.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare project, namespace or package, folder, layer, class, file, within-class and method views. Match expansion, class rows, visibility, aggregate counts and pagination at 1500 nodes and 6000 edges.
- [x] #2 Match two directed focus traversals, nearer-side ties, shared nodes, cycles, overview direction, paths and complete cross-links. Verify group depth differs from method depth where required.
- [x] #3 Restore Back and Forward, camera, selected method, filters, path endpoints and overview expansion after drill-down, paging and generation adoption.
- [x] #4 Expose prepared rows, badges, emphasis roles, paging actions and navigation state. Verify membership and history without native controls.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Obtain complete generation-pinned CLI membership and classification before grouping. Port Rust grouping, two directed focus walks, ranks, parent ordering, aggregation, within-class navigation and paging. Add explicit namespace, folder and layer partitions where Rust has no matching default mode. Restore complete navigation and camera history, publish typed rows and apply limits after grouping. Verify with synthetic cases, real CLI queries and reference projection outputs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented worker-backed project projections, grouping, directed navigation and history reconciliation. Compared both CLI paths against the Rust desktop projector and exercised selection changes on the real worker.
<!-- SECTION:FINAL_SUMMARY:END -->
