---
id: TASK-189
title: Project entry, invocation and architecture boundary views
status: To Do
assignee: []
created_date: '2026-12-27T19:05:10Z'
updated_date: '2026-12-27T19:23:27Z'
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
- [ ] #1 Compare entry search witnesses, catalogs, gateway drill-down, member pages, crossing evidence, architectural styles and explained fallback. Preserve independent cameras and filters.
- [ ] #2 Verify the current Call boundaries candidate with standalone classes, isolated graphs, directed bundles, directional totals and selection details. Retain distinct legacy behavior and pending TASK-146 decisions.
- [ ] #3 Compare route ownership, card anchors, area placement, labels and obstacle handling before rendering. Expose all data required for source and inspector actions.
- [ ] #4 Emit prepared overview, list and detail views with stable identities. Ensure ui needs no graph traversal, evidence interpretation or grouping rules.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
