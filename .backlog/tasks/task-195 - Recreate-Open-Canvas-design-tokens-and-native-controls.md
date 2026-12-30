---
id: TASK-195
title: Recreate Open Canvas design tokens and native controls
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:10Z'
updated_date: '2026-12-30T15:42:35Z'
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
- [x] #1 Match system light and dark palettes, raised surfaces, semantic strokes, typography, monospaced text, spacing, radii, icons, alignment and contrast. Compare actual glyph metrics at 1x and 2x.
- [x] #2 Exercise resting, hover, pressed, selected, focused, disabled and error states for every shared control. Verify keyboard focus, native accessibility names and system appearance changes.
- [x] #3 Evaluate pinned Blood controls, text shaping and accessibility before adding wrappers. Compare paired crops and record approved tolerances for raster variation separately from layout and behavior.
- [x] #4 Use desktop as the only product import. Map semantic roles to native styling and return measured text values without passing native types into desktop.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Freeze production Rune color roles, typography, geometry and icon paths and compare against Blood. Record reference crops and metrics at both scales.
2. Allow only the pinned ui dependency and narrow macOS appearance operations in presentation. Preserve the headless desktop and independent consumer probe. Provide native measured values to desktop.
3. Build shared button, icon, input, checkbox, select and segmented controls using retained SDK input, semantics and field editing. Exercise all applicable states and keyboard paths.
4. Compare both themes with Rune using the native renderer and accessibility tree. Record tolerance evidence and replacement conditions in doc-37 and the task. Verify via selectors from 28fdbea.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate standard UI fields, selection, describe_label, focus and secondary actions against the Rust controls in both themes. Check keyboard navigation, accessibility and IME behavior before adding platform glue.

Blood 0.0.28 substitution review (TASK-223)

Evaluate ui.kit before writing controls. Check ui.doc.LengthLimit grapheme and UTF-16 limits, native caret alignment, undo selection, IME, accessibility and field focus in both themes. Use public text and icon point sizes. text.font lacks shaping and rasterization, so compare metrics against the platform renderer.

SDK 0.0.28 evaluation before implementation. ui.kit.button fixes 11.5/13 pt sizes and a two-choice token theme. The reference uses 14 pt at 400 and 550, custom raised fills and SVG paths. Prefer styled View operations with built-in semantics and FieldSpec editing. Use Window.measure_text and font_metrics. The macOS host explicitly sets window appearance and exposes no change observer. Limit any appearance bridge to application appearance and remove when SDK follows the system. Keep platform handles out of desktop.

The controls now use the SDK text field, MenuState, keyboard routing, scroll host, public font sizes and SVG rasterization. LengthLimit supports graphemes and UTF-16 but the shared Rune field has no such limit. Preserve all path input. Recheck custom select placement and select_reveal when the SDK can keep the highlighted row visible in a trigger-anchored scroll panel. Keep focus_segment until native segmented controls retain focus through Right then Space. The separate test-only AppKit probe sets this process's appearance and reads platform accessibility names. Remove the production effectiveAppearance reader once the SDK follows system changes. Never grant the toolkit to headless consumers.

Focused Mac selector changes-b24k57sl passed 17/17 including dark and light Metal sheets at both scales and all nine native names. The checkbox label was high after the first pad adjustment. Restored its 24-point line box while retaining the optical inset. Development changes-yjsa86hn then passed all 14 controls cases, including 64 choices with keyboard and precise wheel, repeated arrows followed by Space, and UTF-8 input through the real editor wrapper. Full verification from 28fdbea pending.

User approved raster variation up to 1 pt vertically for control labels and 2 pt for standalone text, with a second review in TASK-208. Recorded in doc-37 and TASK-208. The final Metal sheets passed all geometry and font checks and all eight paired text crops were within these limits at both scales in both themes. The largest control difference was under 0.94 pt and the largest standalone difference was under 1.70 pt.

Linux arm64 offline snapshot f867d749a45fbd570a7d55886c7a4acfe2557553670f2f14b0aa7d91e33d0c71 from 28fdbea, same executable inputs as Mac. Cloud-unit changes-t2lbr7bo passed 4/4 (3.20 s setup, 19.86 s execution including Blood unit compilation, 0.06 s cleanup). Cloud changes-zsq2s6mk passed 16/16 (20.56 s setup, 268.23 s compilation, 648.84 s execution, 1.19 s cleanup), 18 unit and 185 integration tests including the independent consumer. Linux provides no native acceptance. For desktop-only retries pass the original base to include the Blood check when the original plan built the probe.

Mac arm64 final selector from 28fdbea, changes-xymco44h, passed 80/80 stages including four desktop gates, performance and cleanup. Setup 18.41 s, compile 736.47 s, execution 2191.77 s, cleanup 54.42 s, other checks 195.70 s. Backlog docs 37–39 cover the paired reference, adapters and Linux handoff. No pending checks for these shared controls.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built Open Canvas controls with native text editing, SVG icons, Inter typography, measured desktop metrics, focus routing and light and dark styling. All four paired Metal sheets met layout and approved raster tolerances. Native AppKit names and appearance changes passed. TASK-208 will revisit visual differences in context. TASK-196 will mount the controls in the production window.
<!-- SECTION:FINAL_SUMMARY:END -->
