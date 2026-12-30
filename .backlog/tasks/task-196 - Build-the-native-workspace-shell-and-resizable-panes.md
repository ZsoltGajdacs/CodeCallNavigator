---
id: TASK-196
title: Build the native workspace shell and resizable panes
status: To Do
assignee: []
created_date: '2026-12-27T19:06:12Z'
updated_date: '2026-12-30T12:39:31Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-195
references:
  - src/view.rs
  - src/view/workspace_toolbar.rs
  - src/view/pane_controls.rs
  - src/view/drawer.rs
ordinal: 216000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the reference workspace footprint and muscle memory before filling each pane.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match rail, toolbar, left Files, right Inspector, floating controls and activity placement in empty, narrow, standard, wide and restored windows. Verify native menus, resize, full screen and focus order.
- [ ] #2 Compare independent pane toggles, synchronized header buttons, drag dividers, double-click reset, minimum widths and persistence independent of navigation history.
- [ ] #3 Verify appearance changes, popover anchoring, clipping, focus restoration and reduced motion on an actual Mac alongside paired headless bounds checks.
- [ ] #4 Translate keyboard, pointer, window and accessibility events into desktop actions. Keep native focus and clipboard effects in ui. Verify pane restoration and command availability come from desktop.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Prefer ui.app and ui.desktop for native windows, menus and platform handoff. Verify window placement, resize, focus and keyboard routing on the target host before retaining custom bridges.

Blood 0.0.28 substitution review (TASK-223)

Test precise trackpad momentum and discrete wheel easing at both scales on scroll panes. Check List and Scroll border insets. Window.show_alert delivers raw EV_ALERT outside ui.app.Runner. Verify host delivery, cancel and window closure before using native sheets.
<!-- SECTION:NOTES:END -->
