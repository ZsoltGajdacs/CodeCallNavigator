---
id: TASK-201
title: Restore Project grouping, focus and graph history
status: In Progress
assignee:
  - codex
created_date: '2026-12-27T19:06:20Z'
updated_date: '2026-12-31T11:48:33Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-200
references:
  - src/projection
  - src/view/within_class.rs
  - src/ui_tests/traversal
  - src/view/workspace_navigation.rs
ordinal: 221000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Match exploration paths across the entire graph, rather than a bounded flat diagram.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Reproduce overview, hierarchy drill-down, independent class-list scrolling, within-class methods with external context, layer selection and every grouping and direction. Compare paging at display limits.
- [ ] #2 Check callers above, callees below, hierarchy depth, expansion preservation, focus centering, cycles, cross-links, path order, hidden counts, Back, Forward and Overview with identical reference clicks.
- [x] #3 Verify filtered and empty graphs, refresh reconciliation and camera restoration across real analyzer fixtures and copied sessions.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Use TASK-200 checkpoint a0f37f8 for headless development. Keep native sign-off separate and deferred. Align projection adoption, focus and camera, bounded history, selection, direction and path state with Rune.
2. Connect grouping, expansion, path endpoints, empty and filtered graph feedback and persisted navigation to the prepared desktop model. Preserve toolbar geometry and independent member scrolling.
3. Exercise navigation and refresh using the real analyzer and copied sessions, paging and grouping against the Rust reference, and headless SDK input. Run the selector with --headless and Linux checks. Record evidence and outstanding live acceptance separately.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Headless checkpoint from a0f37f8 tested as ed3e1947. Docs 37 and 38 record parity coverage and replacement conditions. Fixed class expansion under a collapsed project, stale route editing, linked-file layer identity and retry after layout failure. Corrected copied session fixture to use the compact UTF-8 identifier produced by Rust. Mac changes-9gfwgptw passed 31 stages (setup 18.98s, compilation 542.24s, tests 215.36s, cleanup 6.83s, other 0.28s), incomplete only for the deferred windowed controls. Linux cloud-unit changes-h7qim5ga and cloud changes-xoyq8a54 passed with 185 integration cases (setup 30.74s, compilation 334.72s, tests 695.36s, cleanup 1.14s). AC2 remains open for identical native input sequences. Compare with Rune using the combined base 11aed0f when desktop checks resume.

Desktop retry changes-dv5dvuhm passed 7/7 on develop ca5ceaf with --desktop-only --base 11aed0f. The current fingerprinted Blood controls passed, clearing the deferred automated gate. Setup 4.38 s, compilation skipped, tests 211.85 s, cleanup 1.54 s. AC2 still needs matching pointer sequences through the Rune and Blood graph views. The Rust projection comparison uses supplied navigation states.
<!-- SECTION:NOTES:END -->
