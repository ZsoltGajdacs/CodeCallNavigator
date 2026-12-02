---
id: TASK-141
title: Default to root builds in the Analyze dialog
status: Done
assignee:
  - '@codex'
created_date: '2026-12-02T10:14:58Z'
updated_date: '2026-12-02T10:52:15Z'
labels: []
dependencies: []
type: enhancement
ordinal: 162000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Default desktop analysis to root-declared build targets and order the manual picker by nesting depth.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Only root targets default to selected, with saved and explicit choices preserved.
- [x] #2 The manual picker orders targets by depth and alphabetical label.
- [x] #3 Confirmed exact targets drive analysis.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Share desktop depth logic, preserve selection reconciliation, and verify through the deterministic selector and CodeScene.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Reproduced the old behavior with the regression for two root C# projects and a nested solution. Kept desktop depth logic together, reused shared rules for root candidates, and used original target indices for ordered confirmation rows. Independent source review found no correctness issues. CodeScene scored all five modified Rust files 10.0.

Development verification passed all 239 selected unit registrations. The first final run passed 33 of 36 stages and timed out in light-theme native Worktree comparison after confirmation. The unchanged rerun passed all 36 stages, including both picker integration journeys, all three native acceptance gates, and CodeScene. The selector recorded 21.870 seconds setup, 345.846 compilation, 371.883 test execution, 10.647 cleanup, and 236.068 other, including 230.724 for packaging. Evidence: target/verification/changes-kt6_6f4f/summary.json.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Generate graph and Refresh preselect root builds for fresh selections and list nested targets by depth, then case-insensitive label. Existing selections are restored by identity. The real mixed-build acceptance verifies that an explicitly added nested build is saved and run with the root build. Final deterministic verification passed all 36 stages.
<!-- SECTION:FINAL_SUMMARY:END -->
