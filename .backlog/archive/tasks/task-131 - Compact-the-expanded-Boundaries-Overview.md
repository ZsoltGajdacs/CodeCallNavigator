---
id: TASK-131
title: Compact the expanded Boundaries Overview
status: Done
assignee:
  - '@codex'
created_date: '2026-11-27T18:28:45Z'
updated_date: '2026-11-27T20:59:28Z'
labels: []
dependencies:
  - TASK-121
type: enhancement
ordinal: 153000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The CodeGraph Rust graph exposes long routes, excessive boundary clearance, narrow card stacks and Graphviz timeouts. Implement the selected compact expanded canvas.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 All visible cards are packed into stable multi-column boundaries without Graphviz, with directed placement and bounded clearance.
- [x] #2 Fit shows module names, card shapes and bundles. Detail zoom and bundle expansion preserve sources, classifications, navigation and positions.
- [x] #3 Unit and headless checks cover placement, routing and canvas interactions, including the real CodeGraph graph.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Separate topology, placement and shared-lane routing and cut over the desktop Overview job.
2. Reframe Fit and camera restoration, with zoom-aware labels and route cache.
3. Run deterministic verification, Code Health and headless CodeGraph scale evidence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Separated desktop topology, card and area placement, routing, and lazy screen geometry. The first real CodeGraph headless render retained four modules, 1,856 cards and 9,126 links with Graphviz unavailable. Visual review led to bounded footprint-based clearance for larger canvases and source-side bundle labels. Native window checks are subject to desktop availability as discussed with the user.

Final headless capture target/verification/boundaries-codegraph/fit-final.png shows all four labels and 1,856 cards at 10.7% zoom with 9,126 relationships. Desktop unit and integration, packaged engine, and native C# passed. CodeScene MCP reviewed all 20 changed Rust source files at 10.0 with no findings. The selector recorded 49 passed, one failed, and seven not-run stages in target/verification/boundaries-overview-final/summary.json. The native Flow Comparison gate again reported Git gate proof changed. Native flow expansion, performance, and the selector CodeScene stage did not run. Scope acceptance is checked, and the task remains In Progress for the incomplete verification gate.

Follow-up usability refinement from the user: trace one class in place to show its incoming and outgoing links inside the boundary. Keep gateway drill-down and add a separate keyboard-accessible Trace action. Selected routes use local card gutters, and clearing the trace leaves camera and layout in place.

Class tracing refinement verified with unit tests and the real CLI-backed headless gateway journey. Offscreen evidence target/verification/boundary-trace-final.png shows the selected gateway and its two internal outgoing links. CodeScene review of changed refinement files passed. The selected run recorded 54 passed, one failed, and seven not-run stages in target/verification/boundary-trace-contrast/summary.json. Native C# passed, while native Flow Comparison stopped because its owned window did not enter the requested AeroSpace state. Later performance and flow-expansion checks did not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Compacted the Boundaries Overview canvas with deterministic multi-column placement and shared crossing routes, independent of Graphviz. Class tracing shows the selected card’s incoming and outgoing links within its boundary and preserves the camera when cleared.

Unit, headless desktop, packaged engine, native C#, and pre-commit Code Health checks passed. Full verification stopped at native Flow Comparison because its window did not enter the requested AeroSpace state. Seven later stages, including performance and flow expansion, did not run. The user requested closing the task with that verification gap recorded.
<!-- SECTION:FINAL_SUMMARY:END -->
