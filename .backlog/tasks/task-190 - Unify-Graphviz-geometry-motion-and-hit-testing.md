---
id: TASK-190
title: Unify Graphviz geometry, motion and hit testing
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:12Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-189
references:
  - src/graph_layout.rs
  - src/projection/geometry_dot.rs
  - src/edges
  - src/graph_motion
  - src/camera.rs
ordinal: 210000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use a single coordinate model for drawing, hit testing, interpolation and clipping rather than independent layout copies.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Verify Graphviz units, scale, text metrics, cubic routes, arrows, self loops, dash continuity, viewport clipping and spatial selection at reference zoom extremes. Fault and timeout cases preserve the prior layout.
- [x] #2 Compare pan-independent caching, scrolling and camera fit, pointer-centered zoom, focus transitions, interrupted gestures and reduced motion. Assert no full reroute on ordinary pan.
- [x] #3 Exercise dense, overlapping and disconnected graphs, resized viewports and boundary maps with reproducible geometry and hit-test cases.
- [x] #4 Consume measured text as values. Use the same logical coordinates, transforms and interpolated bounds for drawing and hit testing. Verify metric changes invalidate layout without requiring native handles.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Prepare logical coordinates from projected cards and pinned Graphviz JSON on a worker. Share routes, transforms and interpolated bounds with hit testing. Evaluate the standard motion springs, keep pan independent of layout, handle gesture interruption and preserve the prior scene on failure. Compare actual Graphviz and Rust output and exercise clipping, large graphs, viewport changes and recovery. Supply the pinned Graphviz prerequisite to Linux.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate pkg/motion for interpolation over prepared layout geometry. Preserve deterministic endpoints, reduced motion, route anchors and hit testing during cancellation and zoom. Keep headless desktop free of UI dependencies.

See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Check SDK spring changes at small time steps, retargeting and interruption. Route precise and notched input separately, preserving pointer-anchored zoom, reduced motion and world-coordinate hit testing.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced size-only layout with projected Graphviz geometry, measured card sizing, SDK springs, camera actions, viewport clipping and spatial hit testing. Matched real Rust Graphviz output and verified timeout recovery and dense scenes.
<!-- SECTION:FINAL_SUMMARY:END -->
