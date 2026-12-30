---
id: TASK-187
title: Model desktop discovery, analysis and refresh workflows
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:07Z'
updated_date: '2026-12-30T00:03:46Z'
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
- [x] #1 Test rescan, target retention, linked roots, Cargo options, manual analysis, headless analyze, layers, timings, cache clearing and busy/conflicting operations.
- [x] #2 Verify observe negotiation, validation, reconnect, new-generation reload, opt-in scope, cancel-attempt versus disable, retry and failed refresh. No implicit analysis on browsing or startup.
- [x] #3 Drive the same transitions from real CLI events and in-memory event sequences. Keep logs, stages, counts and actionable failure reasons accessible.
- [x] #4 Publish available commands, progress, authorization and recovery actions from desktop. Verify a disabled action is rejected even when invoked without widgets.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Implement independent discovery, manual jobs and authorization state with shared command guards. Negotiate real CLI operations, preserve target and Cargo choices, capture inferred roots, progress and diagnostics. Validate observation event lifecycles, stale reloads, retry, disable and cancellation. Exercise headless analyze, layers, timings and cache clearing against real CLI fixtures and test owner transitions without widgets.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added discovery, selection, Cargo and linked-root editing, analysis, cache controls, observation and authorized refresh. Both CLI implementations passed real headless and interactive workflow checks. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
