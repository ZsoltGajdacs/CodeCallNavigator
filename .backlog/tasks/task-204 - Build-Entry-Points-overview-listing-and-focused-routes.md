---
id: TASK-204
title: Build Entry Points overview, listing and focused routes
status: In Progress
assignee:
  - codex
created_date: '2026-12-27T19:06:26Z'
updated_date: '2026-12-31T11:48:34Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-202
references:
  - src/view/connection_listing.rs
  - src/projection/entry_points.rs
  - src/entry_view_tests.rs
  - docs/reference.md
ordinal: 224000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Match the reference entry experience separately from ordinary Project focus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare start versus candidate and framework badges, route labels, direct callee class previews, paging, overview and list controls and left-to-right exploration.
- [x] #2 Exercise search by handler, route and reachable class, inspect witness paths and partial coverage, return via history and preserve independent view state.
- [x] #3 Capture missing metadata, no matches, high fan-out and long routes using compiler-backed fixture journeys.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the verified headless TASK-202 checkpoint. TASK-203 is a sibling with live pointer transfer and source text interaction deferred. Reuse prepared connection rows, existing navigation and lookup. Connect entry overview activation, role badges, visible-range preview listing, separate zoom and history restoration, metadata messages and witness details. Verify with headless SDK scenes and CLI journeys including compiler-backed long routes, fan-out and empty cases. Keep live pointer, trackpad and visual acceptance pending.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Headless checkpoint from 449bafa tested as 903b26d8. Docs 37 and 38 record case mapping and SDK replacement criteria. Mac changes-y2wohggr passed 22 headless stages including 231 desktop and 74 UI cases (setup 16.01s, compile 386.50s, tests 199.29s, cleanup 4.48s, other 0.13s). Linux cloud-unit changes-lgexe80a and cloud changes-7w_lmuhn passed, 186 integration cases (setup 30.44s, compile 334.33s, tests 649.75s, cleanup 1.15s). Compared compiler-backed long routes, preview omissions and truncated witnesses using both CLI readers. Legacy missing metadata is derived from the compiled fixture. Fixed visible-range retention across filters at row 51. The native controls gate remains deferred. Leave AC1 open for live presentation, pinch and pointer comparison. Use the combined base 11aed0f when windowed acceptance resumes.

Desktop retry changes-dv5dvuhm passed 7/7 on develop ca5ceaf with --desktop-only --base 11aed0f. The current fingerprinted Blood controls passed, clearing the deferred automated gate. Setup 4.38 s, compilation skipped, tests 211.85 s, cleanup 1.54 s. AC1 still needs paired live overview and listing review including pointer and magnification behavior. The compiler fixture and headless interactions remain passing evidence.
<!-- SECTION:NOTES:END -->
