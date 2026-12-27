---
id: TASK-187
title: Model desktop discovery, analysis and refresh workflows
status: To Do
assignee: []
created_date: '2026-12-27T19:05:07Z'
updated_date: '2026-12-27T19:23:26Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-185
references:
  - src/build_discovery.rs
  - src/analysis_feedback
  - src/freshness_workspace
  - src/automatic_refresh.rs
  - src/cli.rs
ordinal: 207000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Represent loaded graph validity, analysis progress and authorization independently so one event cannot overwrite unrelated state.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Test rescan, target retention, linked roots, Cargo options, manual analysis, headless analyze, layers, timings, cache clearing and busy/conflicting operations.
- [ ] #2 Verify observe negotiation, validation, reconnect, new-generation reload, opt-in scope, cancel-attempt versus disable, retry and failed refresh. No implicit analysis on browsing or startup.
- [ ] #3 Drive the same transitions from real CLI events and in-memory event sequences. Keep logs, stages, counts and actionable failure reasons accessible.
- [ ] #4 Publish available commands, progress, authorization and recovery actions from desktop. Verify a disabled action is rejected even when invoked without widgets.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
