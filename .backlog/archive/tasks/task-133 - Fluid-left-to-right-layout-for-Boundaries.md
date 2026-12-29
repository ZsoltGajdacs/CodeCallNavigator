---
id: TASK-133
title: Fluid left-to-right layout for Boundaries
status: Done
assignee:
  - '@codex'
created_date: '2026-11-30T09:02:49Z'
updated_date: '2026-12-02T09:48:02Z'
labels: []
dependencies:
  - TASK-132
type: enhancement
ordinal: 155000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The dense external TypeScript overview in Auto mode is hard to trace. Preserve the complete visible graph while making dependency flow readable.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Overview adapts left-to-right to graph size and preserves every visible bundle, without overlapping areas or routing through unrelated cards.
- [x] #2 external TypeScript Auto before and after captures show fewer crossings, less unrelated overlap, and distinguishable headings.
- [x] #3 Bundle expansion and class trace preserve existing interactions; dense and cyclic layouts complete deterministically.
- [x] #4 Boundary boxes, standalone cards, and class cards inside boxes use individually relaxed positions without fixed rows, columns, or strips.
- [x] #5 Boundary boxes have more routing room in the pinned external TypeScript view while retaining the continuous layout and all bundles.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Run selected final verification, CodeScene and native visual acceptance.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Capture the pinned Auto baseline and compare all subsequent layouts against it. For the optional saved-graph detail capture, set `CODECALLNAVIGATOR_BOUNDARY_TRACE_GATEWAY=Gateway.tsx` to the source filename of the gateway to trace, and set `CODECALLNAVIGATOR_BOUNDARY_AUTO_CAPTURE` to an ignored output path.
2. Place boundary boxes, standalone cards, and members using continuous call-guided coordinates and rectangle clearance. Reserve wider corridors between areas.
3. Route existing bundles around obstacles, separate exterior tracks, and preserve expanded connectors and trace restoration.
4. Verify the pinned external TypeScript and CodeGraph views, native captures, and selected repository gates. Record any remaining verification blockers.

Reuse the measured Style panel inset for active Boundaries Overviews and verify heading clearance with the production fixture journey and the full selector.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Captured the exact legacy external TypeScript Auto overview and geometry for the pinned saved generation before comparing the new layout. The current diagnostic preserves all 229 cards, 13 boxes, 378 connections and 153 visible bundles, with perpendicular contacts reduced from 2086 to 1488, unrelated collinear overlap reduced from 163203.8792 world units to zero, and no unrelated area intrusions. Evidence is in target/verification/task-133-evidence.
Development exposed a trace geometry rounding regression with fractional placement. Trace bounds now preserve the original rectangle when padding differs by floating-point roundoff; rerunning verification.

Superseded the initial strip-based candidate after the user reviewed the native capture. The first final selector run was interrupted through its cleanup handler before changing scope. User explicitly confirmed that layout inside boxes also needs to be free.

The continuous replacement uses dependency-guided free positions for both areas and member cards. On the pinned external TypeScript graph, the updated diagnostic measures 1565 contacts versus 2086 before and 85973.4509 units of unrelated collinear overlap versus 163203.8792 before. All 153 visible bundles and their original membership are preserved. The route probe found no unrelated area intrusions. The continuous development run passed; the final selector will verify the completed routing changes.

The user approved the free-form direction and asked for additional space between boundary boxes. Widened outer placement gutters. The exact saved-graph probe now gives median nearest-box clearance 86 versus 55 in the previous continuous preview. Compared with the original layout, perpendicular contacts drop from 2086 to 801 and unrelated collinear overlap from 163203.9 to 9047.2; no unrelated area intrusions and all 153 bundles are preserved. The preceding final selector passed 56 stages before the Flow Comparison fixture reported Git gate proof changed, leaving later stages pending.

Latest wider layout verified against the pinned external TypeScript generation at Fit and at 55% in native Metal captures. Unit and CLI-backed integration passed, including all 153 original bundles, forward and return bundle expansion, Escape restoring the traced view, and the 1916-card CodeGraph scale case. Median clearance between each boundary and its nearest boundary increased from 55 to 86 world points compared with the preceding preview. Final capture verified 2086 to 801 contacts and 163203.8792 to 9047.23 world units of unrelated overlap versus the original layout, with no unrelated area intrusions. The fixed Style panel partly covers the topmost heading at 9% Fit, so the heading acceptance remains open.

The final selector for the spaced layout passed 56 stages and stopped at the native Flow Comparison fixture with Git gate proof changed, the same failure as the preceding run. Flow Expansion, performance, and selector CodeScene stages did not run. Independent CodeScene reviews scored all 27 changed Rust source files 10.0, with no findings. Packaging, signature, packaged engine, and native C# acceptance passed. Setup 18.370s, compilation 311.718s, test execution 220.842s, cleanup 10.179s, other stages 182.069s. Evidence is under target/verification/task-133-spaced and target/verification/task-133-evidence.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Adaptive Boundaries Overview now reserves the measured Style panel inset at Fit. The original external TypeScript geometry comparison remains recorded in the implementation notes. With user approval, fresh compiler-backed replacement captures and heading clearance assertions at both viewport sizes close the visual criterion. Per-file Code Health scored both modified Rust files 10.0. Full verification changes-zi22csnj passed all 86 stages. Replacement captures are under target/verification/task-133-fit-captures.
<!-- SECTION:FINAL_SUMMARY:END -->
