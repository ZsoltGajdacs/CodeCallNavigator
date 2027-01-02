---
id: TASK-205
title: Match invocation and architecture boundary maps
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:06:27Z'
updated_date: '2027-01-02T10:04:01Z'
labels:
  - blood
  - 05-ui
milestone: m-2
dependencies:
  - TASK-204
  - TASK-224
references:
  - src/view/graph_canvas/call_map.rs
  - src/view/graph_canvas/call_map_inspector.rs
  - src/view/architecture_status.rs
  - src/connection_overview_tests.rs
ordinal: 225000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the design and interaction of every boundary template while tracking the in-progress Call map separately.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exercise every architectural style, Auto, evidence, violations, ambiguity and fallback. Compare committed and opt-in TASK-146 scenes, including isolated classes and no-region graphs. Record the approved behavior before sign-off.
- [x] #2 Compare Fit and detail captures, crossings, label overlap, perimeter detours, selection emphasis, drag initiation and hit tests. Keep unresolved reference design decisions visible.
- [x] #3 Compare overview and listing, regions, standalone cards, directed bundles, gateway drill-down, member pages, crossing counts, graph inspector actions and independent camera state. Preserve source locations for later navigation in TASK-203.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep the existing desktop planner, public selection contracts and retained camera state. Compare default and TASK-146 candidate expectations independently. 2. Mount style selection, architecture reports, catalog previews and typed drill-down. 3. Draw regions, standalone cards and directed bundles using published geometry and connect selection, inspection, tracing and Escape. 4. Exercise headless journeys and style cases, compare Fit and detail evidence, and record unresolved TASK-146 decisions in doc-37 before sign-off.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Compare Mermaid subgraph directions only as an experiment. Require dense contact clearance, stable class anchors, bundle expansion, Escape restoration and TASK-146 design approval before changing the map planner.

Blood 0.0.30 first-party migration (TASK-224)

Reuse the public pointer capture and cursor decisions from TASK-226 where applicable. Keep desktop geometry and Graphviz until a first-party replacement proves identical anchors, routing and hit targets.

Implemented a first headless Blood boundary increment on develop from 94b897f. Expanded regions and full standalone cards are the default after the TASK-146 rejection of the compact prototype. The fixture retains both alternatives. Added architecture choices, listing targets and previews, boundary evidence and inspector actions, directed bundle lanes, trace restoration and gateway opening. Doc-37 TASK-205 records reference owners, visual differences, timings and remaining review. Development and final selector runs passed. Final changes-9zs6y8y0 passed all 17 stages including the headless boundary header pointer journey. Approval, dense reference and drag comparisons, mounted style coverage and the paged inspector round trip remain open.

The user chose expanded regions and full-size standalone cards for TASK-205. Keep that presentation for standalone-capable snapshots. Next verify mounted style and fallback controls, navigation, trace and pointer drag, and compare the engine payload variants and synthetic dense routing headlessly. Retain the TASK-146 routing decision separately.

The user selected expanded regions and full standalone cards. The final headless selector run passed all 19 stages, including mounted access to every architecture style and Auto fallback, detailed evidence, crossing navigation, the 14-member gateway across both pages, listing preview and Back, independent cameras, pointer drag, trace anchoring and Escape. The density tests port the reference topology, 600 extra cards and 2,000 duplicate calls. Doc-37 links the captures, measured synthetic cases and replacement tests. The saved TASK-146 routing pair remains open under AC1. Its exact scene is absent from the checkout. The controls fixture uses the actual Blood core and a headless window. Source assertions cover the retained call site and method target for TASK-203.

The user approved expanded regions and full standalone cards for Blood. Compared the committed payload switch and opt-in expanded placements against the TASK-146 record and shared reference graph. The original saved routing input is absent. Its high-density route metrics and outstanding Rust approval belong to TASK-146. Doc-37 records the comparison and the independent Blood decision. The matching unlocked macOS selector changes-mo00i5ic passed all four stages including access, shell and lookup-access with no deferrals.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered expanded invocation and architecture boundaries for Blood with style reports, class tracing, listing previews, directed connections, evidence inspection, gateway navigation and independent camera restoration. Headless verification passed 19 of 19 stages and the unlocked Mac retry passed 4 of 4. The original Rust routing metrics were compared from the recorded results. The historical dense snapshot was unavailable for replay.
<!-- SECTION:FINAL_SUMMARY:END -->
