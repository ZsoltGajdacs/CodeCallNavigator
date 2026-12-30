---
id: TASK-192
title: Implement flow workspace state, expansion and residency
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:16Z'
updated_date: '2026-12-30T09:31:54Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-185
references:
  - src/flow_workspace
  - src/flow_residency.rs
  - src/engine_client/flow_expansion.rs
  - docs/function-flowcharts.md
ordinal: 212000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep method history, expanded occurrences and owned source separate from call graph navigation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exercise ordinary flow entry, supported targets, step selection, source binding, previous function, graph return and unavailable bodies. Preserve independent camera and scroll state.
- [x] #2 Compare occurrence-specific expand, collapse, stop reasons, cancel and retry, including stale replies, recursion and budget failures. Keep saved comparisons independent.
- [x] #3 Verify hidden flow release after the reference 60-second interval and subsequent reload without semantic or navigation loss. CLI owns no desktop idle timer.
- [x] #4 Publish prepared flow scenes, source spans and expansion availability. Exercise typed navigation and idle release with explicit time and no native event loop.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Preserve typed flow and expansion addresses from the CLI. Prepare Graphviz scenes, analyzed source and occurrence actions in a separate worker. Add method history, guarded edits, cancel, retry and explicit 60-second idle release. Verify routing, paired saved CLI journeys, stale replies and resource reload before comparison work.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added generation-bound flow sessions, prepared scenes, history, explicit occurrence edits, retry and idle release. Verified both real CLI sessions and 60-second unload and reload. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
