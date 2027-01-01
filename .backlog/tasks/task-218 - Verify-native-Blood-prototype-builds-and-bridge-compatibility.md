---
id: TASK-218
title: Verify native Blood prototype builds and bridge compatibility
status: To Do
assignee: []
created_date: '2026-12-28T05:30:40Z'
updated_date: '2027-01-01T09:59:37Z'
labels:
  - blood
  - verification
milestone: m-1
dependencies:
  - TASK-224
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

Blood 0.0.28 substitution review (TASK-223)

Use the 0.0.28 locks and separate compiler stores. The tagged UiMetalPostPassFn still takes context, device, command buffer, texture, width, height and scale. Smoke-test window routing, both scales and teardown before removing the shared adapter.

TASK-223 macOS arm64 upgrade check from 5a53714 with 0.0.28. All three prototype scripts built successfully in isolated stores. Five offscreen Metal runs completed. Native canvas smoke reported 56 passes, focus, selection and 1.25 zoom with a window-move warning. The graph client loaded a synthetic TypeScript working graph from the packaged Rust CLI (4 nodes, 2 edges), navigated and returned to 4 nodes. The tagged ui_abi.h callback matches all seven bridge parameters. This upgrade check does not cover the separate bf1f5b8 selector range or both display scales.

Blood 0.0.30 first-party migration (TASK-224)

Use the TASK-224 compiler and locks in separate stores. Verify the three prototypes, both display scales and Metal callback ABI against the tagged SDK. Keep the original selector range and record any remaining gap.
<!-- SECTION:NOTES:END -->
