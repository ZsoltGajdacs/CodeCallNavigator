---
id: TASK-185
title: Simplify desktop jobs and generation adoption
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:03Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-184
references:
  - src/jobs
  - src/background_work.rs
  - src/graph_install.rs
  - src/generation_reload.rs
ordinal: 205000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Centralize validation of project context, epoch and request identity before installing completed results.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Keep I/O, analysis, indexing, layout and persistence outside frame handlers. Test cancellation, project switch, superseded refresh, shutdown and reordered completions.
- [x] #2 One atomic adoption path handles open, reload and successful analysis. Retain the last usable workspace on failure and reconcile known navigation identities only for compatible projects.
- [x] #3 Exercise rapid project swaps and concurrent analysis, preview and layout on real processes. No obsolete job can move the camera or mutate saved addressing.
- [x] #4 Exercise pure transitions with explicit inputs. Let desktop schedule effects and publish complete views. No callback may retain a widget or mutate a frame under presentation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build a pure owner for per-lane tickets and immutable project, root, generation and epoch bindings. Route open, reload and analysis through one graph adoption transition, retaining only validated navigation and camera state for compatible projects. Run CLI, layout and preview off-frame in bounded cancellable workers. Verify reordered completions, cancellation and shutdown with unit cases plus concurrent real CLI analysis, preview and layout over rapid project swaps.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Check typed fork and stricter ownership against all worker lanes, including queued cancellation and replacement. Consider Box.into_inner only for single-owner transfers. Keep shared readers for concurrent views.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Centralized job acceptance and graph installation, preserved compatible navigation and added bounded cancellable worker lanes. Both CLI implementations passed real project swaps, concurrent refresh and active shutdown. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
