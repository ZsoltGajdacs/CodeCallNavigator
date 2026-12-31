---
id: TASK-200
title: Match graph cards, emphasis, controls and interaction
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:18Z'
updated_date: '2026-12-31T11:48:33Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-215
  - TASK-196
references:
  - src/view/graph_canvas/cards.rs
  - src/view/graph_controls.rs
  - src/view/graph_filters.rs
  - src/graph_emphasis.rs
  - src/graph_interaction.rs
ordinal: 220000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The graph must look and respond like Rune at Fit, reading zoom and during movement.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare method, group, class and file labels, long names, scrollable method rows, badges, cycles, direct solid lines, purple references, amber uncertainty, hover, selection and contextual dimming.
- [x] #2 Exercise floating controls, independent filters and reset, paging, Fit, drag, precision trackpad, pinch, wheel routing, click versus double-click delay, anchor stability and interrupted follow.
- [x] #3 Capture live panning and transitions with all details retained. Verify reduced motion, gesture cancellation, reliable hit targets and selected connectors against the shared geometry.
- [x] #4 Route gestures through desktop actions and consume returned camera, hit and emphasis state. Verify identical targets after renderer substitution.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Prepare graph presentation and interaction in desktop. Match Rune emphasis, label semantics, stable hit identities and delayed activation. Preserve the desktop camera and immutable published sections.
2. Mount the active graph in the workspace. Drive viewport, animation, Metal upload and standard fallback with a window-scoped renderer. Draw clipped card headers, scrolling members, edges, hover, selection and motion.
3. Route native drag, wheel, pinch, cancellation and keyboard input to desktop. Complete filters, paging and floating controls. Verify gestures over overlays and method lists.
4. Exercise actual graph views, gestures, movement, renderer substitution, light and dark captures, reduced motion and failure recovery. Record comparative evidence and limitations in docs 37 and 38 and run the selectors on macOS and Linux.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Try View.on_right_click, View.on_input_masked and InputMask for canvas input. Verify overlapping controls, secondary clicks, trackpad zoom, wheel routing, pointer capture and cancelled drags without duplicating desktop hit-test decisions.

Blood 0.0.28 substitution review (TASK-223)

Map Wheel.notch and Wheel.page explicitly. Test precise trackpad deltas, momentum and discrete wheels separately. Keep camera zoom under the pointer and avoid applying scroll easing twice. Include reduced motion, interrupted zoom and partially clipped paint.

Starting on develop at 11aed0f after the TASK-215 and TASK-198 native retries passed. Compare production graph views against the current Rune workspace.

Implementation and initial review complete on develop from 11aed0f. Verification snapshot 22810617. See docs 37 and 38 for reference cases, renderer substitution, remaining visual review and AppKit removal conditions. Rechecked held second presses, resize and graph adoption, safe Fit framing, class badges, trace clearing, tiny loop arrows and animation clock initialization. Light and dark native offscreen captures show readable labels, independent method rows and three link styles after fixing transparent side panes and button fills. Physical trackpad input has not been exercised manually.

Linux cloud-unit changes-lbjhlos0 and cloud changes-ml7djcb5 passed including 185 integration tests (setup 25.27s, compile 341.71s, test 801.03s, cleanup 1.54s for cloud). Mac changes-fiscandz passed 66 of 70 stages (setup 21.40s, compile 896.24s, test 2277.42s, other 197.09s, cleanup 54.91s). Desktop locked for C#, Blood controls, flow comparison and flow expansion. Retry ./verify-changes.sh --desktop-only --base 11aed0f --run on the unchanged snapshot with the retained app and Blood controls before closure. No push until the UI phase is complete.

Windowed checks deferred by user request. Keep this task open for the four remaining checks. The verified headless implementation is available as the base for TASK-201. The next revision must rerun the selector from 11aed0f before using its own matching app and controls for a combined native retry.

Desktop retry on develop ca5ceaf against 11aed0f, changes-dv5dvuhm, passed 7/7. The retained Rust app inputs match snapshot 22810617. Blood controls passed the current source fingerprint check and match 903b26d8. Together with changes-fiscandz this covers all selected stages. Setup 4.38 s, compilation skipped, tests 211.85 s, cleanup 1.54 s. Docs 37 and 38 link rendering and interaction evidence. Precision wheel, pinch and interruption were exercised with input tests and offscreen captures. Reserve physical trackpad and live side-by-side review for TASK-208.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Connected the interactive graph, filters, camera and hit testing to the desktop owner. Verified the selected macOS and Linux checks including native C#, Blood controls, comparison and expansion after unlock. Renderer substitution and offscreen captures cover geometry and motion. Physical trackpad fidelity remains part of TASK-208.
<!-- SECTION:FINAL_SUMMARY:END -->
