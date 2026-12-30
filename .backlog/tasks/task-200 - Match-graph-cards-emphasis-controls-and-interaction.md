---
id: TASK-200
title: Match graph cards, emphasis, controls and interaction
status: To Do
assignee: []
created_date: '2026-12-27T19:06:18Z'
updated_date: '2026-12-30T12:39:31Z'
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
- [ ] #1 Compare method, group, class and file labels, long names, scrollable method rows, badges, cycles, direct solid lines, purple references, amber uncertainty, hover, selection and contextual dimming.
- [ ] #2 Exercise floating controls, independent filters and reset, paging, Fit, drag, precision trackpad, pinch, wheel routing, click versus double-click delay, anchor stability and interrupted follow.
- [ ] #3 Capture live panning and transitions with all details retained. Verify reduced motion, gesture cancellation, reliable hit targets and selected connectors against the shared geometry.
- [ ] #4 Route gestures through desktop actions and consume returned camera, hit and emphasis state. Verify identical targets after renderer substitution.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Try View.on_right_click, View.on_input_masked and InputMask for canvas input. Verify overlapping controls, secondary clicks, trackpad zoom, wheel routing, pointer capture and cancelled drags without duplicating desktop hit-test decisions.

Blood 0.0.28 substitution review (TASK-223)

Map Wheel.notch and Wheel.page explicitly. Test precise trackpad deltas, momentum and discrete wheels separately. Keep camera zoom under the pointer and avoid applying scroll easing twice. Include reduced motion, interrupted zoom and partially clipped paint.
<!-- SECTION:NOTES:END -->
