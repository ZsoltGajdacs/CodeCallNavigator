---
id: TASK-117
title: Show single-gateway invocation boundaries
status: To Do
assignee: []
created_date: '2026-11-25T15:57:00Z'
updated_date: '2026-11-25T18:35:00Z'
labels: []
dependencies:
  - TASK-116
type: feature
ordinal: 126000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Find and visualize boxes of connected production classes sharing a single inbound gateway class, including across build modules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Core discovers maximal non-overlapping call regions and disqualifies additional inbound classes.
- [x] #2 CLI exposes typed catalog/detail with membership and crossing relationships.
- [x] #3 Desktop draws boxed regions with visible gateways, crossing calls and paging.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Single-gateway regions are derived from production invocation edges in core and exposed as CLI catalog/detail. Unit cases cover cross-build discovery, multiple gateway methods, cycles, uncertain bypass calls and outgoing shared dependencies. The real TypeScript desktop journey rendered dbService.ts as the gateway for both DAO members. Evidence: isolated worktree target/verification/changes-xjd40dcv/90-integration-test-rust.log and target/verification/project-connection-captures.

The refactored implementation passed the real desktop gateway-box journey, CLI round trip, mock-free boundary and projection tests, and CodeScene. Light and dark captures are under target/verification/project-connection-captures in the isolated worktree. The overall final selector remains incomplete because three live-window gates require an unlocked macOS console.
<!-- SECTION:NOTES:END -->
