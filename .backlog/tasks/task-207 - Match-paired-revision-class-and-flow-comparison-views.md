---
id: TASK-207
title: Match paired revision, class and flow comparison views
status: To Do
assignee: []
created_date: '2026-12-27T19:06:31Z'
updated_date: '2027-01-01T09:59:37Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-206
references:
  - src/flow_comparison_view
  - src/ui_tests/flow_comparison_panes.rs
  - src/ui_tests/flow_comparison_editor.rs
  - docs/function-flowcharts.md
ordinal: 227000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the existing review workflow across Git and available or missing saved graphs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare Before and After revision controls, Worktree, snapshot discovery and preparation, Changes tree, file selection, source diffs, absent sides, manual pairing and recovery.
- [ ] #2 Exercise class diagrams with linked depth, independent cameras, method diagrams, source tabs, call details, follow and return, repeated selection and closing back to the unchanged graph.
- [ ] #3 Use the native doc-13 journeys to compare narrow and wide layouts, splitters, scroll, long diffs, keyboard interaction, selection, failure and cancellation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Check independent source scroll offsets and synchronized comparison cameras across precise and notched input. Verify CRLF annotations with the captured pair before adopting pkg/diff.

Blood 0.0.30 first-party migration (TASK-224)

Verify two independently owned source panes against the TASK-203 selection and scrolling cases. Preserve synchronized cameras, revision identity and exact annotations when evaluating Anomaly pkg/diff.
<!-- SECTION:NOTES:END -->
