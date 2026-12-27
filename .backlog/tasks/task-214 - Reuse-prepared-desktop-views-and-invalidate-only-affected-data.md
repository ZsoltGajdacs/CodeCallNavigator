---
id: TASK-214
title: Reuse prepared desktop views and invalidate only affected data
status: To Do
assignee: []
created_date: '2026-12-27T19:22:54Z'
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
- [ ] #1 Compare incremental output and hit targets with a clean preparation after pan, zoom, hover, selection, theme, metrics, resize, filtering, expansion and generation swaps.
- [ ] #2 Instrument 300 cards and 6000 edges and a saved graph. Ordinary pans update camera and visible ranges without full graph traversal, layout, route rebuild or full snapshot copies.
- [ ] #3 Verify stale jobs cannot publish mixed revisions. Measure retained bytes after repeated switches and release of the final view reader, including flow and comparison panes.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
