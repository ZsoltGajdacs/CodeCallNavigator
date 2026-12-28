---
id: TASK-218
title: Resolve Blood prototype CodeScene coverage and verify native builds
status: To Do
assignee: []
created_date: '2026-12-28T05:30:40Z'
labels:
  - blood
  - verification
milestone: m-1
dependencies: []
ordinal: 238000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Track the two script-only reports without numeric scores and the required seven-argument UiMetalPostPassFn in the shared prototype bridge. Preserve the upstream calling convention.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Obtain valid reviews for both reports and resolve or explicitly document an approved ABI exception without weakening general checks.
- [ ] #2 Build and smoke test the three experiments on macOS, rerun the selector from bf1f5b8 and record the results.
<!-- AC:END -->
