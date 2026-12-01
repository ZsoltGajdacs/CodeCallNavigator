---
id: TASK-136
title: Select call lines and boxes in Boundaries Overview
status: Done
assignee:
  - '@codex'
created_date: '2026-11-30T14:26:33Z'
updated_date: '2026-11-30T17:46:32Z'
labels: []
dependencies: []
type: enhancement
ordinal: 158000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Let users follow exact connectors and trace visible relationships from enclosing boundary boxes in both Overview layouts.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A clicked connector highlights its exact endpoints and bundle strokes expand at Fit.
- [x] #2 A selected box traces filtered connections using Depth and survives depth refresh when the group remains.
- [x] #3 Selection, class tracing, canvas panning and existing controls coexist.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Share route visibility and relationship adjacency.
2. Add Overview-only selection and depth-aware emphasis.
3. Exercise pointer flows in both templates and run verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Shared route painting and picking, extracted the filtered relationship index, and centralized Overview selection. The first full integration run reproduced a lost box selection while the depth refresh rendered its loading placeholder. Carried the revision-bound group key across that placeholder and reran the development and final selectors.

Final selector passed 55 stages, including Cargo and Clippy, desktop unit and CLI-backed integration suites, package and signature checks, packaged-engine checks, and native C# acceptance. Verified line selection, bundle expansion at compact zoom, box tracing across Depth changes, drag behavior, class-trace restoration, and light and dark captures. CodeScene reviewed all 26 touched Rust files at 10.0 with no findings. The existing native Flow Comparison fixture failed with Git gate proof changed (also documented in TASK-133 and TASK-134). Native Flow Expansion, UI performance and the selector CodeScene step did not run. TASK-136 remains In Progress for final verification. Evidence: target/verification/task-136-final-depth/summary.json. Timing in seconds: setup 16.336, compilation 295.874, test 220.685, cleanup 8.523, other 175.689.

TASK-137 resolved the Git gate proof race. The successful selector in target/verification/task-137-final-retry/summary.json verified native Compare in dark and light and native Flow Expansion. TASK-136 already recorded native visual acceptance and per-file CodeScene reviews. At user direction, close based on the cleared blocker and existing evidence. The earlier task-specific UI performance and selector CodeScene stages remain outstanding. The wider retry was stopped at user direction.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Overview connector and box selection acceptance was recorded previously. The native Compare blocker is resolved. The task is closed at user direction with the previously skipped task-specific UI performance and selector CodeScene stages recorded.
<!-- SECTION:FINAL_SUMMARY:END -->
