---
id: TASK-215
title: Verify renderer substitution against shared desktop geometry
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:22:55Z'
updated_date: '2026-12-31T07:26:25Z'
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
- [x] #1 Switch consumers without changing desktop code, recomputing layout or altering navigation. Compare ordered primitives, text bounds, clipping, anchors and hit targets for dense, saved and boundary scenes at 1x and 2x.
- [x] #2 Demonstrate detection of omitted links, shifted labels and stale geometry. Verify teardown releases old resources and retains selection, camera and focus.
- [x] #3 Record which native paths actually ran. Require matched native visual, latency and memory evidence before replacing custom Metal. A recorder proves contract coverage only.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Freeze one desktop view at each scale. Replay Standard, Mesh, Metal and Standard again on the same host without recomputing layout, navigation or hit testing in UI. Include a realistic boundary scene alongside dense and copied saved inputs.
2. Compare emitted ordered primitives against desktop geometry. Compare actual SDK card, label and clip declarations, desktop anchors and hits. Prove missing links, label displacement and stale input fail the check. Verify teardown and navigation continuity.
3. Run each backend in an isolated process for comparable peak memory and native completion data. Verify captures and trace counts. Keep Metal unless equivalent standard drawing passes the stated gates. Record evidence and limitations in docs 37 and 38.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare ui, gpu and the Metal bridge with shared geometry, identical 300-card and 6000-edge input, paired captures, frame-time distributions, memory and real projects. Retain Metal until the candidate meets visual, input and performance requirements.

Blood 0.0.28 substitution review (TASK-223)

Use the same prepared strokes, text and camera offset in both renderers. Exercise Metal glyph overflow and the new point-size and overlay fields. Require equivalent clipping, hit targets, latency and resource release before retiring the custom pass.

Started after TASK-199 passed native qualification. Use isolated revision 112bea1 while the independent TASK-197 full plan runs.

First native replay d1qofy9r passed three scenes at two scales on all three drawing paths. Review found aggregate trace counts could hide missing swap frames, labels could move vertically without detection and a reset handle did not prove release. Added independent per-window trace counts, Y and size checks, resolved clip bounds against card geometry, a vertical displacement negative case and weak-reference teardown verification. Scoped graph probe edits now select desktop and UI correctness as well as native performance. Development 2rnknrum passed 176 desktop and 30 UI cases. Repeating native replay before final verification.

Corrected an ownership error exposed by the native compile in changes-6qbkphzj. Share resolved records by slice instead of moving a frame buffer. Development vozov9w8 and focused Mac xoxff7gy passed (22 stages), including both negative displacement axes and verified native release. Combined with TASK-197 in snapshot da589302 against 4327af15. Linux arm64 cloud-unit v7n5pesl passed 4/4 (setup 3.15 s, test 18.89 s, cleanup 0.07 s). Cloud v9xattcf passed 16/16 (setup 19.49 s, compilation 293.27 s, tests 766.72 s, cleanup 1.29 s), including 189 desktop and 37 UI cases and 185 integration tests. Final macOS selector pending.

Mac arm64 integrated da589302 from 4327af15 matched the unstaged picker and renderer combination. Changes-ezbzjmur passed 68 stages (setup 14.96 s, compilation 999.90 s, tests 2530.88 s, cleanup 129.50 s, other 359.11 s) with four desktop checks deferred on lock. See docs 37 and 38 for native timing, RSS and replacement gates. Full measurements under concurrent verification load were slower across Rune and all Blood paths. Retain the custom Metal pass and repeat the comparison on an idle host during TASK-209.

Desktop-only changes-saukb10b passed all seven stages on the unchanged Mac build with the original 4327af15 base, including all four deferred native journeys. Setup 3.13 s, no rebuild, tests 204.43 s and cleanup 1.36 s.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Switched native renderers on a frozen desktop scene across dense, saved and grouped boundary cases at both scales. Verified geometry, anchors, clipping, navigation, release and dropped-frame diagnostics. Keep Metal for dense scenes. The standard alternatives exceeded the frame budget. See docs 37 and 38 for measurement scope and replacement criteria. All selected Mac and Linux checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
