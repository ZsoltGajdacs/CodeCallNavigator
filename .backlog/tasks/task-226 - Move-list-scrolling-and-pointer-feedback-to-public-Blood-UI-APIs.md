---
id: TASK-226
title: Move list scrolling and pointer feedback to public Blood UI APIs
status: Done
assignee:
  - '@codex'
created_date: '2027-01-01T09:59:00Z'
updated_date: '2027-01-01T13:01:00Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-224
  - TASK-204
references:
  - blood/ui/entry_listing_state.blood
  - blood/ui/explorer.blood
  - blood/ui/search_state.blood
  - blood/ui/select.blood
  - blood/ui/graph_input.blood
ordinal: 245000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Files, Search, selection menus and Entry Points write internal scroll state. Evaluate public SDK operations without changing desktop navigation, virtualized row ownership or graph gesture semantics.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare Scene.set_host_scroll with existing reveal and restoration behavior on all four surfaces. Preserve wheel momentum, keyboard focus, clamping, independent offsets and variable-height rows.
- [x] #2 Use Scene.has_pointer_capture and View.cursor where they can replace local routing or feedback. Preserve pointer cancellation, off-canvas release, graph zoom and drag.
- [x] #3 Remove equivalent custom paths. For gaps record the exact failed case and removal condition in doc-38. Pass focused scene checks and the Project, lookup and Entry Points native journeys.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use 0692e8b as the base. Pin divider hover and drag cursor state in the scene tests, then use View.cursor and Scene.cursor for the custom loop. Check Scene.has_pointer_capture for drag continuity. Replace internal scroll writes with guarded settled offsets on four surfaces. Retain the displayed-offset read only where the SDK exposes just the target. Exercise Blood-only unit, native and layout acceptance as directed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TASK-226 from 0692e8b on macOS arm64. The Files cursor regression failed before migration. Blood treats a press without prior hover as touch, so the Inspector mouse test now moves onto the divider before pressing. An initial native run (changes-93bcvom9) timed out at the shell folder shortcut, exit 90. After adding Search wheel and keyboard coverage, development changes-m4wbm53x passed. Final changes-cujaxrrp passed all 12 Blood-only stages selected from the UI plan at user direction. The 14 unit harness cases included 74 Blood UI cases. Seven integration cases, eight headless header configurations and five live modes (access, shell including the folder dialog, Project, lookup and Entry Points) passed. Setup 8.29 s, compilation 46.81 s, tests 62.96 s, cleanup 2.60 s. Rust application verification excluded.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Use Scene.set_host_scroll on all four list surfaces and View.cursor on both dividers. Search and menus settle pending wheel motion on keyboard reveal. Tests cover pointer capture, release and cancellation. Doc-38 records why displayed positions and gesture origins remain necessary.
<!-- SECTION:FINAL_SUMMARY:END -->
