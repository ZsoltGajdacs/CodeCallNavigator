---
id: TASK-132
title: Reduce crossings in Boundaries Overview and rearrange classes on selection
status: Done
assignee:
  - '@codex'
created_date: '2026-11-27T21:13:55Z'
updated_date: '2026-11-27T22:17:25Z'
labels: []
dependencies:
  - TASK-131
type: enhancement
ordinal: 154000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make visible overview bundles and selected class relationships easier to follow in dense graphs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Free placement reduces bundle crossings and preserves expansion.
- [x] #2 Selecting a class repacks its box and anchors the class. Clearing restores the overview.
- [x] #3 Unit and headless tests verify routing and interaction.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Separate packing, routed crossing scoring and free placement.
2. Implement asynchronous trace geometry and unify canvas geometry reads.
3. Verify with unit, headless and CodeGraph scale evidence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented free area placement against the prior column baseline, with measured route crossings and obstacle-aware ports. Class traces use a cancellable background job, world-space camera compensation, and one transient geometry source for cards, routes, and hit targets. Kept the trace and overview work in desktop presentation and added unit coverage plus richer assertions in the existing CLI-backed headless journey.

Development verification passed 216 tests. The CLI-backed headless run verified switching traces, framing the active bundle control, restoring the original overview, and preserving the selected class anchor. The saved CodeGraph graph showed four boxes, 1,868 cards and 9,167 relationships, with measured rendered bundle crossings reduced from 22 to zero. The scale trace exercised a class with 123 neighbors.

Final selector target/verification/boundary-repack-settled/summary.json reported 64 stages passed, one failed and seven did not run. Clippy, unit, CLI-backed headless desktop, packaged engine and native C# passed. The native Flow Comparison window did not enter the requested AeroSpace state. The prior run instead failed that gate with Git gate proof changed. Later flow expansion, performance and selector CodeScene stages did not run. Per-file CodeScene reviews were 10.0 with no findings. Settled screenshots are in target/verification/boundary-repack-codegraph/. The dense trace retains truncation for long Rust labels at 55% zoom. Leave the task In Progress pending full verification.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Freely place boundary boxes to reduce bundle crossings. Repack the selected class and its neighbors within the box while keeping the selected card anchored. Escape restores the original arrangement. The saved CodeGraph overview went from 22 measured bundle crossings to zero.

Unit, headless desktop, packaged-engine, and native C# checks passed. The pre-commit Code Health safeguard passed across 35 eligible files. The final selector passed 64 stages, failed one, and skipped seven. Native Flow Comparison failed because its owned window did not enter the requested AeroSpace state. The prior attempt stopped at Git gate proof changed.

Skipped stages

- Native Flow Expansion acceptance
- Performance preparation
- Performance profile snapshot
- Performance CLI compilation
- Performance Rust test compilation
- Performance Rust tests
- Selector CodeScene stage (per-file reviews and the pre-commit safeguard passed separately)

Closed at the user’s request with this verification gap recorded.
<!-- SECTION:FINAL_SUMMARY:END -->
