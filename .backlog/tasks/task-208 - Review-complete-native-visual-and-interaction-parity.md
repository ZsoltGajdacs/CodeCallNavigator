---
id: TASK-208
title: Review complete native visual and interaction parity
status: To Do
assignee: []
created_date: '2026-12-27T19:06:33Z'
updated_date: '2027-01-01T09:59:37Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-198
  - TASK-205
  - TASK-207
  - TASK-225
  - TASK-226
references:
  - src/ui_tests/open_canvas_fidelity.rs
  - src/scenes.rs
  - src/ui_tests
  - docs/reference.md
ordinal: 228000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A working feature is incomplete if its layout, feedback, discoverability or motion differs materially from the Rust experience.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Capture matched reference and Blood scenes at identical logical size, 1x and 2x, light and dark, varied content, focus states, reduced motion and error conditions. Include side-by-side crops, bounds checks and repeatable image differences.
- [ ] #2 Review paired native journeys with keyboard, mouse, trackpad and accessibility checks. Verify text quality, spacing, icons, clipping, z-order, focus rings, interruption, timing and no missing actions. Record actual display limitations.
- [ ] #3 Every visual discrepancy is resolved or explicitly accepted with rationale. No reliance on screenshots alone or blanket tolerance increases. Review the current Blood UI and Metal replacement decisions.
- [ ] #4 Compare native inputs and resulting selections with the same headless action journeys. Verify all UI surfaces respect package boundaries, including error and recovery paths.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Include IME, Unicode punctuation, native sheet completion, scroll insets, discrete wheels, precision trackpads, accessibility, reduced motion and glyph overflow in paired captures.

Recheck the TASK-195 paired label crops and complete workspace in light and dark at 1× and 2×. The user accepted up to 1 pt of vertical raster displacement for control labels and 2 pt for standalone text, with another visual review here. See doc-37 for the measurement and layout limits. Compare lighter Blood strokes in dark mode, segmented labels, checkmark, depth chevron and field shadow. Do not apply raster allowances to control geometry, text advances, hit testing, focus or interaction.

Blood 0.0.30 first-party migration (TASK-224)

Include TASK-225 titlebar clearances and drag behavior, TASK-226 momentum and pointer capture and TASK-203 selection and copy in paired review. Check document and panel scaling separately at both display scales. Preserve the TASK-195 raster tolerances.
<!-- SECTION:NOTES:END -->
