---
id: TASK-120
title: Add canvas overviews for Entry Points and Boundaries
status: Done
assignee:
  - '@codex'
created_date: '2026-11-26T13:04:00Z'
updated_date: '2026-11-26T15:42:00Z'
labels: []
dependencies: []
references:
  - TASK-119
type: enhancement
ordinal: 129000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a complete horizontal canvas alongside each existing scrollable listing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Entry Points shows all filtered reachable calls from recognized entries with shared classes.
- [x] #2 Boundaries shows every region, member and directly crossing endpoint and call.
- [x] #3 Switching modes and drilling down preserve the originating mode and position.
- [ ] #4 Deterministic verification, native acceptance and Code Health cover the change.
- [x] #5 Both overview canvases have an independent Depth selector with All and numbered call distances.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add complete generation-bound core queries.
2. Separate listing navigation and reuse projection, clusters and the canvas.
3. Exercise the CLI-backed desktop journey and run deterministic verification.

4. Add overview depth controls and generation-bound depth filtering in both canvases, retaining All as the default.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented complete generation-bound projections, the segmented Overview and Listing switch, and shared canvas rendering with multiple boundary boxes. History snapshots the overview camera and listing offset.
Development selector changes-ge7zxx6a passed all seven stages. Per-file CodeScene reviews passed after simplifying the desktop rendering and layout paths. The final selector is running outside the macOS sandbox.

The real CLI-backed desktop journey passed in changes-aom10by2 and again on the last source revision in changes-h09clw9p. It verified both complete canvases, wheel and pinch zoom, drag, Fit, drill-down return, per-mode and history positions, boundary previews on re-entry, and a refresh during overview loading. Reviewed Metal captures of both views in light and dark at normal and narrow widths.
Changes-aom10by2 passed 83 stages before the native Compare SecondHopSource timeout already recorded in TASK-112. Split layout dispatch from scheduling in response to the exact CodeScene safeguard. The isolated exact gate then passed all 43 reviewed Rust files and development run changes-g7v9q837 passed all seven stages. Replaying full verification on the last revision.

Final selector changes-h09clw9p on the last revision passed 83 of 100 stages. The full integration suite, saved-graph CLI round trip, packaged tests and live C# desktop acceptance passed. Native Compare again timed out in FlowFirst(Depth(SecondHopSource)), matching the prior baseline recorded in TASK-112. Sixteen stages were not reached, including later acceptance, benchmarks and the selector CodeScene stage. The exact CodeScene gate passed separately for the final source in changes-aom10by2/codescene-recheck.json. The final run recorded 17.6 s setup, 351.6 s compilation, 1175.3 s test execution, 55.0 s cleanup and 160.5 s other checks. Criterion 4 remains open.

Added independent Overview Depth controls. All is the default, and numbered depths apply outgoing call distances from entry methods or each gateway. Returning across views with a pending depth layout refits the new graph. Development selector changes-a57e1pke passed all seven stages, and the selected CodeScene safeguard passed on 45 Rust files. The user requested manual verification and routine checks only, so changes-i5tnqqld was interrupted and its cleanup stages passed. Overview Depth is awaiting the user’s manual acceptance.

The user manually checked Depth in the Entry Points and Boundaries overviews, confirmed both worked well, and requested closure and a commit.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered horizontal Overview canvases and the existing Listing mode for Entry Points and Boundaries. Each overview has an independent Depth selector that defaults to All. Development checks and CodeScene passed, and the user manually accepted both Depth controls. The user requested routine checks and manual acceptance for the Depth follow-up. The full verification criterion remains unchecked because the earlier run hit the recorded native Compare timeout and the Depth run was stopped at the user’s request.
<!-- SECTION:FINAL_SUMMARY:END -->
