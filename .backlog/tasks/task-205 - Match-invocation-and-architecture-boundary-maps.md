---
id: TASK-205
title: Match invocation and architecture boundary maps
status: To Do
assignee: []
created_date: '2026-12-27T19:06:27Z'
updated_date: '2027-01-02T06:31:19Z'
labels:
  - blood
  - 05-ui
milestone: m-2
dependencies:
  - TASK-204
  - TASK-224
references:
  - src/view/graph_canvas/call_map.rs
  - src/view/graph_canvas/call_map_inspector.rs
  - src/view/architecture_status.rs
  - src/connection_overview_tests.rs
ordinal: 225000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the design and interaction of every boundary template while tracking the in-progress Call map separately.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Exercise every architectural style, Auto, evidence, violations, ambiguity and fallback. Compare committed and opt-in TASK-146 scenes, including isolated classes and no-region graphs. Record the approved behavior before sign-off.
- [ ] #2 Compare Fit and detail captures, crossings, label overlap, perimeter detours, selection emphasis, drag initiation and hit tests. Keep unresolved reference design decisions visible.
- [ ] #3 Compare overview and listing, regions, standalone cards, directed bundles, gateway drill-down, member pages, crossing counts, graph inspector actions and independent camera state. Preserve source locations for later navigation in TASK-203.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Compare Mermaid subgraph directions only as an experiment. Require dense contact clearance, stable class anchors, bundle expansion, Escape restoration and TASK-146 design approval before changing the map planner.

Blood 0.0.30 first-party migration (TASK-224)

Reuse the public pointer capture and cursor decisions from TASK-226 where applicable. Keep desktop geometry and Graphviz until a first-party replacement proves identical anchors, routing and hit targets.
<!-- SECTION:NOTES:END -->
