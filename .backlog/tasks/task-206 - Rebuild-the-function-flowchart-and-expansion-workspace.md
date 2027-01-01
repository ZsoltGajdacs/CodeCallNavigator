---
id: TASK-206
title: Rebuild the function flowchart and expansion workspace
status: To Do
assignee: []
created_date: '2026-12-27T19:06:29Z'
updated_date: '2027-01-01T09:59:37Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-203
references:
  - src/flow_view
  - src/ui_tests/function_flows.rs
  - src/ui_tests/flow_expansion
  - docs/function-flowcharts.md
ordinal: 226000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Match the diagram, immutable source and details as one interactive workspace.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify chart symbols, branches, cleanup, exception paths, step selection, highlight, copy, source divider, zoom and pan. Follow explicit targets, explain unavailable actions and restore the previous function with Alt-Left.
- [ ] #2 Exercise expansion entry, repeated and nested occurrences, stops, exact collapse, cancel and retry, independent source scroll and full restoration through Escape. Compare missing metadata and unsupported flow states.
- [ ] #3 Verify visual and interaction fidelity on real supported C#, Java, TypeScript and Rust flows as applicable, preserving certainty and source attribution.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Use standard easing for source scrolling where it matches Rust. Keep flow canvas zoom independent. Check source position restoration and selected step centering after momentum, resize, collapse and Back.

Blood 0.0.30 first-party migration (TASK-224)

Reuse the TASK-203 read-only source component and the TASK-226 scrolling decision. Keep source selection, viewport and expansion history independent of canvas zoom.
<!-- SECTION:NOTES:END -->
