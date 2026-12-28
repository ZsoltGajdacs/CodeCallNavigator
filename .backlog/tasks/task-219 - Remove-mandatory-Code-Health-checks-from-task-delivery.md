---
id: TASK-219
title: Remove mandatory Code Health checks from task delivery
status: Done
assignee:
  - '@codex'
created_date: '2026-12-28T10:40:38Z'
updated_date: '2026-12-28T10:46:38Z'
labels: []
dependencies: []
ordinal: 239000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Remove the repository-wide requirement for CodeScene without affecting behavioral verification.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Neither task instructions nor active acceptance criteria require Code Health.
- [x] #2 Focused, full and cloud verification have no CodeScene stage or dependency and preserve the other checks.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Remove prerequisite, plan and CLI coupling. Update regression tests and active Backlog guidance while preserving historical results. Run development and final headless selectors.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Headless comparison from 17dffb3 including TASK-155 passed 24/24 stages and 415 tests. Setup including bootstrap 8.97s, compile 17.75s, tests 228.67s, cleanup 1.27s, static 0.58s. Offline Linux snapshot passed 11/11 stages. Checked development, final, cloud and cloud-unit plans for absence of external review commands. Checked document syntax, paths and whitespace separately.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed external review requirements from active tasks, plans, instructions, command options, prerequisites and automatic verification. Historical reports and optional standalone tools remain available.
<!-- SECTION:FINAL_SUMMARY:END -->
