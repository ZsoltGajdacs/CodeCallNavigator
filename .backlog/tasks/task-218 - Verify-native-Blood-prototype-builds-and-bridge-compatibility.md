---
id: TASK-218
title: Verify native Blood prototype builds and bridge compatibility
status: To Do
assignee: []
created_date: '2026-12-28T05:30:40Z'
updated_date: '2026-12-28T10:42:07Z'
labels:
  - blood
  - verification
milestone: m-1
dependencies: []
ordinal: 238000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the seven-argument UiMetalPostPassFn calling convention in the shared prototype bridge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Build and smoke test the three experiments on macOS, rerun the selector from bf1f5b8 and record the results.
- [ ] #2 Verify that the shared Metal bridge preserves the upstream callback ABI.
<!-- AC:END -->
