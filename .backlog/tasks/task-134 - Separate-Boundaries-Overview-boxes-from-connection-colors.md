---
id: TASK-134
title: Separate Boundaries Overview boxes from connection colors
status: Done
assignee:
  - '@codex'
created_date: '2026-11-30T10:46:00Z'
updated_date: '2026-12-01T07:28:17Z'
labels: []
dependencies: []
references:
  - TASK-133
type: enhancement
ordinal: 156000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make module boxes visually distinct from connection lines in the desktop Boundaries Overview in dark and light mode.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Overview uses neutral box colors at Fit and detail, including bundle expansion and class tracing.
- [x] #2 Connection categories, dash patterns, graph geometry, focused boundary diagrams, and Listing previews preserve existing behavior.
- [x] #3 Native before and after captures of a dense external TypeScript graph demonstrate readable outlines and routes in both themes.
- [x] #4 Formerly blue Overview routes and their bundle controls use muted teal in both themes.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Run deterministic final verification and CodeScene review.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Select a shared box palette independently from heading density.
2. Simplify Listing preview rendering and keep accent colors for previews and focused views.
3. Verify native captures and interactions in both themes, deterministic verification, and CodeScene.

4. Use a theme-specific muted teal for direct and mixed bundles, their controls, and directly resolved class traces. Preserve existing amber and purple relationship colors.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented the Overview-specific theme palette through the shared box renderer, with heading density independent of surface styling. The Listing preview wrapper always uses the accent palette. Extracted boundary culling and passed the optional heading color directly after CodeScene identified method-length and argument-count regressions. All three changed Rust files subsequently scored 10.0 with no findings.

Development selector passed. Offscreen Metal comparison of the pinned external TypeScript overview in Auto mode generation in both themes showed matching box coordinates with the new neutral outline and fill at Fit and 55%. In both themes the overview kept the neutral palette during bundle expansion and class tracing. Listing previews and a focused boundary matched prior accent styling. Evidence: target/verification/boundary-palette-after/detail-comparison.png and the paired captures in boundary-palette-baseline and boundary-palette-after.

The user accepted the neutral boxes and requested a softer replacement for blue Overview connectors. Interrupted the first final run to verify both palette changes together.

Replayed the external TypeScript overview in Auto mode at Fit and 55% in both themes. Confirmed the neutral boxes and their positions, subdued teal routes and matching bundle controls, unchanged dashed amber routes, successful expansion and class tracing, and the original accent styling in Listing and focused views. Evidence: target/verification/boundary-palette-teal/fit-comparison.png and detail-comparison.png. Updated the existing route-cache assertion to expect the approved connector token after its first run still expected blue.

Development selector passed after updating the existing route-cache color assertion. Final selector passed 33 stages, including unit and CLI-backed integration, Cargo and Clippy, packaging and signature, and native C# acceptance. The CLI geometry report for the external TypeScript graph matched the preceding blue capture exactly (13 boxes, 227 cards, 375 connections, 151 bundles). Native Flow Comparison failed with Git gate proof changed, the same failure documented before this change in TASK-133. Flow Expansion, performance and the selector CodeScene step did not run. Independent CodeScene reviews scored all five touched Rust files 10.0 without findings. Setup 16.389s, compilation 275.160s, test execution 217.399s, cleanup 8.978s, other 167.570s. Evidence: target/verification/task-134-teal-final/summary.json. The task stays In Progress with final verification outstanding.

The user approved the teal palette and accepted closure with the existing native Flow Comparison failure (Git gate proof changed, previously recorded in TASK-133) and the checks it blocked: native Flow Expansion, the selected UI performance stages, and the selector CodeScene stage. Independent CodeScene file reviews passed. The final verification checklist remains unchecked to record the incomplete run. The ignored run artifacts were unavailable in the local workspace when the task was closed. The preceding run results and timings are recorded above.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Boundaries Overview uses neutral box outlines and fills plus muted teal for solid call bundles and direct class traces. Dashed amber relationships remain distinct. Offscreen Metal captures at Fit and 55% verified both themes, bundle expansion and class tracing. Focused diagrams and Listing previews retain their accent styling, and the saved external TypeScript graph geometry matched exactly. Closed with the accepted final-verification exception recorded in Implementation Notes.
<!-- SECTION:FINAL_SUMMARY:END -->
