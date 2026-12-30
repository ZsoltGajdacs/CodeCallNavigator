---
id: TASK-195
title: Recreate Open Canvas design tokens and native controls
status: To Do
assignee: []
created_date: '2026-12-27T19:06:10Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-194
  - TASK-223
references:
  - src/theme.rs
  - src/icons.rs
  - src/ui_tests/open_canvas_fidelity.rs
ordinal: 215000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use the actual Rune views as the design target. The Blood experiments used simplified branding, colors and geometry.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match system light and dark palettes, raised surfaces, semantic strokes, typography, monospaced text, spacing, radii, icons, alignment and contrast. Compare actual glyph metrics at 1x and 2x.
- [ ] #2 Exercise resting, hover, pressed, selected, focused, disabled and error states for every shared control. Verify keyboard focus, native accessibility names and system appearance changes.
- [ ] #3 Evaluate pinned Blood controls, text shaping and accessibility before adding wrappers. Compare paired crops and record approved tolerances for raster variation separately from layout and behavior.
- [ ] #4 Use desktop as the only product import. Map semantic roles to native styling and return measured text values without passing native types into desktop.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate standard UI fields, selection, describe_label, focus and secondary actions against the Rust controls in both themes. Check keyboard navigation, accessibility and IME behavior before adding platform glue.

Blood 0.0.28 substitution review (TASK-223)

Evaluate ui.kit before writing controls. Check ui.doc.LengthLimit grapheme and UTF-16 limits, native caret alignment, undo selection, IME, accessibility and field focus in both themes. Use public text and icon point sizes. text.font lacks shaping and rasterization, so compare metrics against the platform renderer.
<!-- SECTION:NOTES:END -->
