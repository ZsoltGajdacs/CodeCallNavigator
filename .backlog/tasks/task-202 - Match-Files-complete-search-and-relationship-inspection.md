---
id: TASK-202
title: Match Files, complete search and relationship inspection
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:22Z'
updated_date: '2026-12-31T13:37:21Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-201
references:
  - src/view/explorer.rs
  - src/view/search_modal.rs
  - src/search_shortcut.rs
  - src/inspector.rs
  - src/ui_tests/project_explorer.rs
ordinal: 222000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace prototype dialog and truncated inspection with the full graph and keyboard workflows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Verify hidden files, lazy directories, symlink leaves, retry, file reveal across builds and reciprocal highlight without stealing focus. Match sidebar expansion and scrolling.
- [x] #2 Match double Shift within 400 ms, Cmd or Ctrl-F, query retention, categories, complete search, paging, arrows, Enter, Escape, filtered hits and returning from flows.
- [x] #3 Inspect exact signatures, source locations, counts, certainty, evidence, parallel calls and disabled actions. Verify all rows remain reachable without the prototype cap.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Use the verified headless TASK-201 checkpoint. Keep native controls and physical input deferred. Reuse prepared panels and desktop commands for Files, search and inspection.
2. Connect lazy tree selection, reveal, retry and scrolling. Implement retained search, four categories, paging, keyboard travel, double Shift and focus restoration. Expose all inspector sections and evidence with disabled action semantics.
3. Exercise headless scenes, host event sequences and real CLI fixture journeys. Record native keyboard, IME and accessibility gaps in docs 37 and 38 and run both selectors.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate Scene.scroll_range_of and shift_list for long virtualized result lists. Check selection and viewport stability during filtering, keyboard movement, resizing and incremental refresh.

Blood 0.0.28 substitution review (TASK-223)

Compare ui.doc word boundaries, selection, grapheme limits and undo/redo with Rust search behavior. Verify Unicode punctuation, keyboard selection, Escape, IME and list scrolling. Recheck upstream fixes for field selection after the next stable release.

Headless implementation from fdc98fd tested as a9416abe. Docs 37 and 38 record headless journeys and SDK replacement conditions. The 224 desktop and 68 UI tests passed, including Shift timing and scene keyboard and mouse tests. Mac changes-afb1m58x passed 20 stages, incomplete only for deferred controls (setup 15.43s, compilation 363.57s, tests 194.82s, cleanup 4.72s, other 0.04s). Linux cloud-unit changes-rvi0tj2k and cloud changes-szy59szr passed with 185 integration cases (setup 28.09s, compilation 313.04s, tests 649.00s, cleanup 1.29s). Physical modifier, IME, accessibility and file icon fidelity remain for native validation. Source and Flow route to desktop commands, with their UI owned by TASK-203 and TASK-206. Inspector copies complete values rather than selecting substrings. Leave AC2 and AC3 open pending those checks. Combined native base 11aed0f.

Desktop retry changes-dv5dvuhm passed 7/7 on develop ca5ceaf with --desktop-only --base 11aed0f. The current fingerprinted Blood controls passed, clearing the deferred automated gate. Setup 4.38 s, compilation skipped, tests 211.85 s, cleanup 1.54 s. AC2 and AC3 still need the native search and inspector journeys. The window probe tests shell keys and project dialogs. It does not deliver double Shift to search or navigate the populated inspector.

Native follow-up plan: extend the retained controls runner with visible window event replay, check resulting presentation and actions against the existing semantic fixtures, and pair the results with the reference and real engine checks. Keep incomplete criteria open until verified.

See doc-37. macOS from 722ab37. Corrected scoped run changes-k4jsd3o_ passed 11/11 including all five window modes (setup 7.14 s, compilation 123.47 s, tests 12.27 s, cleanup 2.47 s). Final changes-m08lvtlo passed 43 stages including 461 Python integrations (setup 22.05 s, compilation 438.85 s, tests 1193.98 s, cleanup 9.64 s, other 178.28 s). Four desktop gates deferred on lock. Desktop retry changes-l5g46qqu remained locked. The task-specific window checks passed on the same corrected sources in changes-k4jsd3o_. The wider package desktop retry remains pending. The new probes exercise window-local input and explicit presentation fixtures. Physical hardware and pixel review are outside this run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified window-local double Shift, Cmd-F and Ctrl-F, retention, arrows, Enter, Escape, Unicode, native accessibility names, caller paging and keyboard selection of parallel relationships. Corrected the probe to scroll to the visible Copy button and click it before asserting full evidence and certainty. Paired with saved-graph lookup and flow tests.
<!-- SECTION:FINAL_SUMMARY:END -->
