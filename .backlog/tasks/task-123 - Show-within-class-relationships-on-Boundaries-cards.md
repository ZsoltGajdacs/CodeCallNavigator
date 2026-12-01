---
id: TASK-123
title: Show within-class relationships on Boundaries cards
status: Done
assignee:
  - '@codex'
created_date: '2026-11-26T18:12:00Z'
updated_date: '2026-11-26T21:02:00Z'
labels: []
dependencies: []
type: bug
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Graphviz can route same-class loops behind nearby cards in the Boundaries canvas. Picture 3 from the design exploration places a count and an anchored breakdown on the owning class card. The BackfillTenantWorker screenshot illustrates the problem at BackfillPageWriter and BackfillErrors.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Project, Entry Points Overview and focus, Boundaries Overview, focus and Listing, and Compare show within-class counts on class cards; Entry Points Listing retains its existing preview.
- [x] #2 The shared accessible control opens a count breakdown and preserves each view’s filtering, traversal and independent navigation actions.
- [x] #3 Compare shows separate revision counts and decodes older responses; inter-class geometry and boundary bundles remain functional.
- [x] #4 Deterministic checks, Code Health and native visual verification cover the expanded scope.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Preserve typed counts from existing projections and add revision-specific Compare counts without affecting traversal.
2. Share card dimensions, relationship appearance, indicator and root overlay across covered native views.
3. Verify projection and wire behavior, native interaction, and existing navigation and bundle behavior with the deterministic selector.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented shared class summaries, accessible card controls and native coverage. Review caught a Boundary page query that dropped all same-class edges, so the query now returns separately bounded summaries for visible members. The first development run surfaced source wiring errors which were corrected; the selector was restarted.

Final selector run target/verification/changes-wug_zfl0/summary.json passed 87 of 90 stages with zero failures. The three live-window gates (C# desktop, Compare desktop, flow expansion desktop) were deferred because the macOS console was locked and remained locked at a follow-up check. The compiler-backed desktop journey passed with Project, Entry Points Overview/focus, and Boundaries Overview/focus/Listing captures under target/verification/within-class-captures. Compare per-revision query and compatibility tests passed. Static, compiler, Clippy, packaging, performance and CodeScene checks passed. Wall time by recorded stages: compile 422 s, setup 17 s, tests 882 s, cleanup 54 s, other checks 144 s. Task remains In Progress pending live-window acceptance.

The user manually verified the behavior and requested the commit. The three live-window automation gates remain recorded as deferred because macOS was locked during the selector run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Class cards now show within-class relationship counts and an accessible breakdown across the approved views. Compare keeps counts separate by revision. The deterministic selector passed 87 stages with zero failures and deferred three locked-desktop gates. The user manually verified the behavior and accepted the change.
<!-- SECTION:FINAL_SUMMARY:END -->
