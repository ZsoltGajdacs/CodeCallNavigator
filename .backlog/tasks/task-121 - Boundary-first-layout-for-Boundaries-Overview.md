---
id: TASK-121
title: Boundary-first layout for Boundaries Overview
status: Done
assignee:
  - '@codex'
created_date: '2026-11-26T15:57:00Z'
updated_date: '2026-12-01T07:27:40Z'
labels: []
dependencies: []
references:
  - TASK-120
type: enhancement
ordinal: 130000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Pilot boundary-first placement, traffic-sensitive clearance, and expandable crossing connections.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Directed boundary layout gives busy crossings more room.
- [x] #2 Crossing bundles expand in place and preserve connector evidence.
- [x] #3 Readable opening frame, Fit, and camera restoration are verified in the native review of a saved external graph.
- [ ] #4 Deterministic verification and Code Health cover the pilot.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Implement isolated two-stage desktop placement. 2. Add bundle presentation and opening framing. 3. Verify geometry, interaction, and native acceptance.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented the isolated internal and area Graphviz passes, distinct crossing splines, expandable connector overlays and initial camera framing. Added pure connector topology coverage and the real CLI-backed desktop journey. Early development attempts exposed a duplicated projection test inventory entry and a Rust module path issue, both corrected. Native visual verification uses a copy of the saved Depth 4 graph.

The saved external graph passed native visual review at Depth 4 and All. At Depth 4 the fitted graph widened from 27 px to 264 px in the comparison capture. Verified the legacy camera opens at a readable gateway, Fit, actual caller tracing and exact camera restoration after Back. A four-connector bundle expanded and collapsed in place. The first full selector caught a narrow-window assertion during resize feedback. The journey now settles the responsive layout before making the same bounds assertion. Native evidence is in target/verification/external-csharp-boundary-acceptance/native-summary.md.

Final run changes-570fkmpu passed 45 of 53 stages, including all 186 selected unit registrations, all 252 selected integration registrations, the actual CLI-backed connection overview journey, macOS packaging and signature verification, packaged tests, and live C# desktop acceptance. CodeScene per-file reviews completed for the changed Rust files. The run stopped at the recurring native Compare timeout in FlowFirst(Depth(SecondHopSource)), also recorded on the baseline in TASK-112. Flow expansion, performance and the final selector CodeScene stage were not reached, so verification remains unchecked. Measured stage time was 15.7 s setup, 385.8 s compilation and packaging, 328.2 s test execution including the timeout, 10.2 s cleanup, and 1.7 s other checks.

The user manually verified the pilot and requested committing and closing TASK-121 with the previously disclosed verification limits. The CodeScene pre-commit safeguard passed for all 17 eligible files. Acceptance criterion 4 remains unchecked because the full automated run stopped at the recurring Compare timeout. Flow expansion and performance were not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered the boundary-first layout, expandable crossing bundles, and readable opening frame with camera restoration. The user manually verified the pilot and accepted closing it. Unit, integration, packaged and live C# checks passed, along with the CodeScene pre-commit safeguard. Full automated verification remains incomplete after the baseline Compare timeout.
<!-- SECTION:FINAL_SUMMARY:END -->
