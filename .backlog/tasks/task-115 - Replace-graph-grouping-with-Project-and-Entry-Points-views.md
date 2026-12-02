---
id: TASK-115
title: Replace graph grouping with Project and Entry Points views
status: Done
assignee:
  - '@codex'
created_date: '2026-11-25T15:56:00Z'
updated_date: '2026-12-01T19:43:57Z'
labels: []
dependencies: []
type: feature
ordinal: 124000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the desktop grouping selector with Project and a horizontal Entry Points view backed by public queries. Retire unused grouping modes and desktop-only layer polling.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Project preserves module, class and method navigation.
- [x] #2 Recognized entry methods have one-hop rows and single-root horizontal focus with stable navigation.
- [x] #3 CLI owns entry semantics and retired desktop-only paths are removed.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Extract shared entry metadata and typed CLI operations. Cut desktop navigation over to Project and Entry Points. Remove obsolete paths. Verify at the lowest practical layer.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation for TASK-115 through TASK-117 lives in the isolated codex/project-connection-views worktree. The current final selector passed static checks, Clippy, 498 Rust unit tests and the complete integration stage. Key integration cases cover the generation-bound CLI round trip and real TypeScript desktop Entry Points, Double Shift, Overview and Boundaries. Light and dark native captures are in target/verification/project-connection-captures. Final acceptance, performance and CodeScene remain in progress.

Latest full selector report in the isolated worktree at target/verification/changes-1plcyur8/summary.json. Passed 125 stages and CodeScene. Live C#, flow comparison and flow expansion window gates were deferred because the macOS console is locked. Verified status remains open pending those gates.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Closed with the user's approval to waive the remaining live macOS window verification. Earlier verification results are retained. The deferred gates were not rerun, and any unchecked verification criteria remain unchecked.
<!-- SECTION:FINAL_SUMMARY:END -->
