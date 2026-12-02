---
id: TASK-119
title: Make Entry Points and Boundaries scrollable
status: Done
assignee:
  - '@codex'
created_date: '2026-11-26T09:12:00Z'
updated_date: '2026-12-01T19:43:58Z'
labels: []
dependencies: []
type: enhancement
ordinal: 128000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace desktop catalog paging with continuous native graph-card overviews and support focused boundary depth.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both catalogs scroll continuously and restore position after focus.
- [x] #2 The lower pill stays on one line and focused Depth works.
- [x] #3 Boundary depth preserves whole-region counts and existing contracts.
- [ ] #4 Verification and native design QA cover the changed workflows.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add the backward-compatible boundary neighborhood query.
2. Implement cancellable catalog and preview jobs, the shared overview canvas, and single-row controls.
3. Verify CLI and desktop journeys, compare native captures, and review CodeScene findings.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Task recorded before implementation. The first development selector stopped during compilation while Core edits were in flight, so it supplied no test result. Core neighborhood and desktop overview code are now ready for coordinated verification.

Implemented virtual native catalog overviews, stable boundary card geometry, focused Depth, and an additive CLI neighborhood selection. The real TypeScript desktop journey passed with 52 entries and 52 boundaries, including wheel navigation, Overview restoration, and the narrow pill. Earlier integration runs exposed stale cross-view scrolling and moving boundary rows. Resetting catalog position and fixing boundary row height addressed those failures. Native visual comparisons are recorded in target/verification/task-119-design/design-qa.md. The exact CodeScene gate passed after separating layout target selection and job scheduling. Final selector run changes-gzpl53ij is in progress.

Final selector run changes-gzpl53ij passed 79 of 82 stages, including CodeScene, packaged tests, the CLI-backed desktop journey and performance. The macOS console was locked, so the live C# desktop, flow comparison and flow expansion gates did not run. Verification remains incomplete and criterion 4 remains open. Passed-stage timings were 19.0 s setup, 538.1 s compilation and packaging, 928.5 s test and benchmark execution, 12.5 s cleanup and 26.7 s other verification.

The user confirmed the implemented graph views work and requested a commit. The three deferred live-window gates remain open.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Closed with the user's approval to waive the remaining live macOS window verification. Earlier verification results are retained. The deferred gates were not rerun, and any unchecked verification criteria remain unchecked.
<!-- SECTION:FINAL_SUMMARY:END -->
