---
id: TASK-188
title: Implement complete desktop projection and group navigation
status: To Do
assignee: []
created_date: '2026-12-27T19:05:08Z'
updated_date: '2026-12-27T19:23:27Z'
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
- [ ] #1 Compare project, namespace or package, folder, layer, class, file, within-class and method views. Match expansion, class rows, visibility, aggregate counts and pagination at 1500 nodes and 6000 edges.
- [ ] #2 Match two directed focus traversals, nearer-side ties, shared nodes, cycles, overview direction, paths and complete cross-links. Verify group depth differs from method depth where required.
- [ ] #3 Restore Back and Forward, camera, selected method, filters, path endpoints and overview expansion after drill-down, paging and generation adoption.
- [ ] #4 Expose prepared rows, badges, emphasis roles, paging actions and navigation state. Verify membership and history without native controls.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
