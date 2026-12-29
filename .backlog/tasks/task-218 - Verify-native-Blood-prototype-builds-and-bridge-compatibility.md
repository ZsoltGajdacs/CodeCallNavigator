---
id: TASK-218
title: Verify native Blood prototype builds and bridge compatibility
status: To Do
assignee: []
created_date: '2026-12-28T05:30:40Z'
updated_date: '2026-12-29T10:03:53Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Use the pinned 0.0.26 SDK and refreshed locks. Run each prototype in its own compiler store and check the post-pass ABI, right-click and pointer routing, refresh-rate behavior and both display scales. Record any custom bridge still required.
<!-- SECTION:NOTES:END -->
