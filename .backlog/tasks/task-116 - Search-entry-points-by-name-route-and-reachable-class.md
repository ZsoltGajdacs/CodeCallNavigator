---
id: TASK-116
title: Search entry points by name, route, and reachable class
status: To Do
assignee: []
created_date: '2026-11-25T15:56:00Z'
updated_date: '2026-11-25T18:35:00Z'
labels: []
dependencies:
  - TASK-115
type: feature
ordinal: 125000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Extend Double Shift with a CLI-backed Entry Points search that can locate an entry by a downstream class.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Entry-point matches include name, handler and route searches.
- [x] #2 Class matches report reachability certainty, witness context and truncation.
- [x] #3 Search result activation focuses the matching entry and displays witness context.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Shared entry-point search ranks entry labels and follows method-level calls to reachable classes. The saved-graph CLI integration resolved OrderDao to its entry point and used the witness in focus. The existing real TypeScript desktop journey verified the Double Shift tab, entry activation and return to Overview. Evidence: isolated worktree target/verification/changes-xjd40dcv/90-integration-test-rust.log.

The refactored implementation passed the generation-bound CLI search and witness round trip, real desktop Double Shift acceptance, unit coverage, and CodeScene. The overall final selector remains incomplete because three live-window gates require an unlocked macOS console.
<!-- SECTION:NOTES:END -->
