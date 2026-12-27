---
id: TASK-201
title: Restore Project grouping, focus and graph history
status: To Do
assignee: []
created_date: '2026-12-27T19:06:20Z'
updated_date: '2026-12-27T19:22:49Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-200
references:
  - src/projection
  - src/view/within_class.rs
  - src/ui_tests/traversal
  - src/view/workspace_navigation.rs
ordinal: 221000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Match exploration paths across the entire graph, rather than a bounded flat diagram.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reproduce overview, hierarchy drill-down, independent class-list scrolling, within-class methods with external context, layer selection and every grouping and direction. Compare paging at display limits.
- [ ] #2 Check callers above, callees below, hierarchy depth, expansion preservation, focus centering, cycles, cross-links, path order, hidden counts, Back, Forward and Overview with identical reference clicks.
- [ ] #3 Verify filtered and empty graphs, refresh reconciliation and camera restoration across real analyzer fixtures and copied sessions.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
