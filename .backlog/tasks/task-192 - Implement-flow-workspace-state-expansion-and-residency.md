---
id: TASK-192
title: Implement flow workspace state, expansion and residency
status: To Do
assignee: []
created_date: '2026-12-27T19:05:16Z'
updated_date: '2026-12-27T19:23:27Z'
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
- [ ] #1 Exercise ordinary flow entry, supported targets, step selection, source binding, previous function, graph return and unavailable bodies. Preserve independent camera and scroll state.
- [ ] #2 Compare occurrence-specific expand, collapse, stop reasons, cancel and retry, including stale replies, recursion and budget failures. Keep saved comparisons independent.
- [ ] #3 Verify hidden flow release after the reference 60-second interval and subsequent reload without semantic or navigation loss. CLI owns no desktop idle timer.
- [ ] #4 Publish prepared flow scenes, source spans and expansion availability. Exercise typed navigation and idle release with explicit time and no native event loop.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
