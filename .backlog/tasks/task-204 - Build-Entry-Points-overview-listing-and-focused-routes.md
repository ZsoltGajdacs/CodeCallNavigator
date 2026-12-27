---
id: TASK-204
title: Build Entry Points overview, listing and focused routes
status: To Do
assignee: []
created_date: '2026-12-27T19:06:26Z'
updated_date: '2026-12-27T19:22:50Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-202
references:
  - src/view/connection_listing.rs
  - src/projection/entry_points.rs
  - src/entry_view_tests.rs
  - docs/reference.md
ordinal: 224000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Match the reference entry experience separately from ordinary Project focus.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare start versus candidate and framework badges, route labels, direct callee class previews, paging, overview and list controls and left-to-right exploration.
- [ ] #2 Exercise search by handler, route and reachable class, inspect witness paths and partial coverage, return via history and preserve independent view state.
- [ ] #3 Capture missing metadata, no matches, high fan-out and long routes using compiler-backed fixture journeys.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
