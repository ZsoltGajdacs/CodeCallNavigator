---
id: TASK-189
title: Project entry, invocation and architecture boundary views
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:10Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-188
references:
  - src/graph_queries
  - src/projection/boundary_overview
  - src/boundary_selection.rs
  - src/connection_listing.rs
ordinal: 209000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep entry and boundary overview, list and detail state separate from semantic recognition in the CLI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare entry search witnesses, catalogs, gateway drill-down, member pages, crossing evidence, architectural styles and explained fallback. Preserve independent cameras and filters.
- [x] #2 Verify the current Call boundaries candidate with standalone classes, isolated graphs, directed bundles, directional totals and selection details. Retain distinct legacy behavior and pending TASK-146 decisions.
- [x] #3 Compare route ownership, card anchors, area placement, labels and obstacle handling before rendering. Expose all data required for source and inspector actions.
- [x] #4 Emit prepared overview, list and detail views with stable identities. Ensure ui needs no graph traversal, evidence interpretation or grouping rules.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Reuse pinned CLI entry, invocation and architecture answers. Build separate overview, catalog and detail navigation with saved cameras, selection, search witnesses and paging. Compare typed ownership, crossings, routing and inspection with the Rust projector and real CLI fixtures. Preserve legacy fallback and pending TASK-146 design decisions.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Try the updated Mermaid nested groups and cross-group directions on a small layout experiment. Require the existing Rust anchors, edge identity, expansion order, trace restoration and hit targets before replacing any routing.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added entry, invocation and architecture overview, listing and focused pages with source evidence and prepared geometry. Matched compact map geometry on the Rust fixture. Expanded dense placement remains a visual review item and TASK-146 stays open.
<!-- SECTION:FINAL_SUMMARY:END -->
