---
id: TASK-214
title: Reuse prepared desktop views and invalidate only affected data
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:22:54Z'
updated_date: '2026-12-30T12:39:32Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-186
  - TASK-187
  - TASK-190
  - TASK-191
  - TASK-193
references:
  - src/presentation_cache.rs
  - src/graph_layout.rs
  - src/camera.rs
  - src/graph_motion.rs
  - src/pan_profile.rs
ordinal: 234000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Track generation, layout, geometry, appearance, selection and camera changes independently. Publish consistent revisions across panes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare incremental output and hit targets with a clean preparation after pan, zoom, hover, selection, theme, metrics, resize, filtering, expansion and generation swaps.
- [x] #2 Instrument 300 cards and 6000 edges and a saved graph. Ordinary pans update camera and visible ranges without full graph traversal, layout, route rebuild or full snapshot copies.
- [x] #3 Verify stale jobs cannot publish mixed revisions. Measure retained bytes after repeated switches and release of the final view reader, including flow and comparison panes.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Split per-frame camera and visibility from immutable graph, geometry and pane sections. Track changes to scene, labels, selection, theme and content independently, reusing readers until the last release. Exercise clean versus incremental views and hit tests, measure 300/6000 and saved panning, stale work and retained payload through flow, comparison and project switches.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Box.into_inner now supports linear payloads. Evaluate only where one owner transfers a value. Retain Shared sections until final-reader counts, stale-publication checks, translated paint and dense allocation measurements remain equivalent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Split prepared graph, geometry, paint and pane readers. Reuse unchanged sections and translate unclipped paint. Added dense and saved graph measurements plus last-reader and stale-publication coverage.
<!-- SECTION:FINAL_SUMMARY:END -->
