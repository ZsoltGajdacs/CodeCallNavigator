---
id: TASK-146
title: Implement the Call boundaries map
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-03T11:13:21Z'
updated_date: '2026-12-03T15:19:17Z'
labels: []
dependencies: []
type: enhancement
ordinal: 166000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Give the desktop Call boundaries Overview the approved boundary-first map with individually visible standalone classes and directed links.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Call boundaries and its Auto fallback use the map while other boundary templates retain their behavior.
- [x] #2 Every eligible standalone class and directed connection is represented, including isolated classes and graphs with no regions.
- [ ] #3 Boundary summaries, directional counts, and selection inspection match the approved design.
- [ ] #4 Legacy CLI responses remain readable and the full selector, Code Health, and native evidence are recorded.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Restore the former expanded boundary presentation for the capture-only comparison, including the native member packing and full-size standalone cards.
2. Compare the earlier placement and routing with connection-driven area placement and straight-first, obstacle-avoiding crossing trunks, on identical saved data and card dimensions.
3. Capture Fit and matched detail views. Report geometry metrics and exercise pan and gateway drill-down before design review.
4. Keep the candidate opt-in and all changes uncommitted pending review.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The shared placement and route split passed baseline development verification. Added the additive standalone query payload, native map rendering and selection, compatibility coverage, and an opt-in real saved-graph capture. Review found and corrected the inspector placement, source navigation, and map hit-testing details. Final selector and visual review pending.

The initial native capture contained every eligible endpoint. Dense perimeter detours dominated Fit, so the Call map now uses local paths, quieter context strokes, and foreground selection. The pan assertion now starts on canvas background clear of controls.

The complete selector run passed 81 stages, including Rust integration, native saved-graph capture, packaging, and all performance stages. It deferred the C# desktop, flow comparison, and flow expansion live-window gates because the desktop was locked. CodeScene caught the enlarged depth test; the assertions were extracted without changing their coverage or production code. The subsequent Code Health safeguard passed for all 27 eligible files. Running the final selector again after the test refactor.

The user explicitly accepted deferring the three named locked-desktop checks: C# desktop, flow comparison, and flow expansion. The later selector rerun was interrupted at the user's request during Rust acceptance and completed category cleanup. The implementation and packaged app remain available. Acceptance criterion 4 remains open because the final selector rerun was stopped before completion.

The user rejected the current gridlike layout and unreadable Fit view. Prototype scope only. Current work can be overwritten and must remain uncommitted.

The user rejected collapsed boundaries and small standalone pills. Stopped the collapsed prototype selector after its integration stage passed. The replacement comparison reuses the original expanded boundary presentation and native class cards to isolate the placement and routing changes.

The expanded comparison preserved 45 boundaries, 483 member cards, 531 standalone cards and 2,917 directed crossing routes. Crossings fell from 1,268,020 to 225,548 and the median route length from 42,787 to 2,383 layout units. Straight routes rose from 1 to 534 (18.3%), below the earlier majority-straight target. Both versions recorded zero routes through unrelated cards. Native-rendered captures at Fit and matched zooms, pan, gateway drill-down, unit tests, integration, and Code Health passed. The full selector stopped on the packaged C# desktop resize timeout; subsequent acceptance and performance stages did not run. Design approval is pending. No commit was made.
<!-- SECTION:NOTES:END -->
