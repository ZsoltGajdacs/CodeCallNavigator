---
id: TASK-196
title: Build the native workspace shell and resizable panes
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:12Z'
updated_date: '2026-12-30T18:40:33Z'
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
- [x] #1 Match rail, toolbar, left Files, right Inspector, floating controls and activity placement in empty, narrow, standard, wide and restored windows. Verify native menus, resize, full screen and focus order.
- [x] #2 Compare independent pane toggles, synchronized header buttons, drag dividers, double-click reset, minimum widths and persistence independent of navigation history.
- [x] #3 Verify appearance changes, popover anchoring, clipping, focus restoration and reduced motion on an actual Mac alongside paired headless bounds checks.
- [x] #4 Translate keyboard, pointer, window and accessibility events into desktop actions. Keep native focus and clipboard effects in ui. Verify pane restoration and command availability come from desktop.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Match the actual Rune shell in src/view.rs and src/main.rs. Use the 48 pt rail only for the pane budget. Add typed Shell actions and saved presentation to desktop, independent of history. Guard asynchronous restoration.
2. Mount ccn_ui with a real Window, Inter fonts, system appearance, worker pump and prepared desktop views. Implement window identity, action band, pane headers, dividers, empty state and anchored surfaces. Keep OS effects in ui.
3. Exercise keyboard, pointer, accessibility, reduced motion, menus, focus return, resizing, fullscreen and persistence with headless tests and native comparison. Record adapter replacement conditions and paired geometry in doc-37.
4. Verify from 268d5a6 on macOS and Linux and commit separately.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Prefer ui.app and ui.desktop for native windows, menus and platform handoff. Verify window placement, resize, focus and keyboard routing on the target host before retaining custom bridges.

Blood 0.0.28 substitution review (TASK-223)

Test precise trackpad momentum and discrete wheel easing at both scales on scroll panes. Check List and Scroll border insets. Window.show_alert delivers raw EV_ALERT outside ui.app.Runner. Verify host delivery, cancel and window closure before using native sheets.

The native shell uses the Blood SDK standard window, built-in menus and clipboard routing, Inter faces, prepared desktop settings and typed pane actions. The 48-point rail in the width budget is not separately drawn in the current Rust view. The approved visual tolerances from TASK-195 apply to ink only. Mac focused changes-6l84wo8j passed all 16 stages after correcting the narrow breadcrumb, toolbar height, muted help text, missing Analysis details and button colors. AppKit completed native resize, full screen and return. The probe posts Tab, Enter and Escape to its own window, checks placement and focus, and exercises the reduced motion setting without changing user preferences. See doc-38 for the titlebar, appearance and motion adapter and @inline removal checks. Project picker, filters, search and activity content are deferred to their feature tasks. Full selector and paired session restart pending.

The first full run passed Mac integration, including the SQLite restart and both CLI paths. When the Mac locked during acceptance, the Blood shell timed out entering fullscreen. The gate now checks the same console status as the Rust gate before each native probe. Locked or unknown desktops leave the check explicitly outstanding. After moving a nested test checkout out of the parent cleanup scan, reran from 268d5a6. Linux arm64 snapshot a434b2ee (matching executable tree) passed cloud-unit 4/4 (ogs1gv_g, 3.58 s setup, 28.80 s tests, 0.07 s cleanup) and cloud 16/16 (wr_0kd1s, 21.19 s setup, 326.53 s compilation, 851.47 s tests, 1.50 s cleanup). The latter ran 18 unit and 185 integration cases including restart, hidden width preservation and independent Rust workspace protection.

Full macOS selection from 268d5a6 (changes-2c0qd8bt, code snapshot 11f6c605) passed 69 stages, with 4 native checks deferred on lock. Setup 22.02 s, compilation 901.06 s, tests 2172.08 s, other checks 222.98 s and cleanup 52.16 s. All 467 Python integration cases passed, also the paired shell comparison, packaging and performance. C# desktop, Blood controls, flow comparison and flow expansion need a desktop-only retry against the unchanged app.

The unchanged binaries passed desktop-only from 268d5a6 after unlock, changes-uhu_246w 7/7. Setup 4.57 s, tests 203.91 s and cleanup 1.38 s, no compilation. All four deferred checks passed. See doc-37 shell, panes and cached and doc-38 for adapter retirement.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Mounted the native Blood workspace with keyboard and pointer controls, responsive panes and independent SQLite restoration. Paired bounds and native checks passed, including all four deferred desktop checks on the unchanged build. See doc-37 and doc-38 for the reference cases, visual differences, and adapter retirement checks.
<!-- SECTION:FINAL_SUMMARY:END -->
