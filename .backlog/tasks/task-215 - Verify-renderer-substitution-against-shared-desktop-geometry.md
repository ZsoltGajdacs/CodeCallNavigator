---
id: TASK-215
title: Verify renderer substitution against shared desktop geometry
status: To Do
assignee: []
created_date: '2026-12-27T19:22:55Z'
updated_date: '2026-12-30T12:39:32Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-199
references:
  - src/edges.rs
  - src/graph_layout.rs
  - src/canvas_fixture.rs
  - src/pan_profile.rs
ordinal: 235000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Exercise the same prepared scene through the selected renderer and an independent drawing consumer. Prefer a standard Blood path. Keep a test-only primitive recorder if a second native path is unavailable.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Switch consumers without changing desktop code, recomputing layout or altering navigation. Compare ordered primitives, text bounds, clipping, anchors and hit targets for dense, saved and boundary scenes at 1x and 2x.
- [ ] #2 Demonstrate detection of omitted links, shifted labels and stale geometry. Verify teardown releases old resources and retains selection, camera and focus.
- [ ] #3 Record which native paths actually ran. Require matched native visual, latency and memory evidence before replacing custom Metal. A recorder proves contract coverage only.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare ui, gpu and the Metal bridge with shared geometry, identical 300-card and 6000-edge input, paired captures, frame-time distributions, memory and real projects. Retain Metal until the candidate meets visual, input and performance requirements.

Blood 0.0.28 substitution review (TASK-223)

Use the same prepared strokes, text and camera offset in both renderers. Exercise Metal glyph overflow and the new point-size and overlay fields. Require equivalent clipping, hit targets, latency and resource release before retiring the custom pass.
<!-- SECTION:NOTES:END -->
