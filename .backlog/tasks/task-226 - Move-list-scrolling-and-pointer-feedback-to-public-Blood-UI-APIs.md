---
id: TASK-226
title: Move list scrolling and pointer feedback to public Blood UI APIs
status: To Do
assignee: []
created_date: '2027-01-01T09:59:00Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-224
  - TASK-204
references:
  - blood/ui/entry_listing_state.blood
  - blood/ui/explorer.blood
  - blood/ui/search_state.blood
  - blood/ui/select.blood
  - blood/ui/graph_input.blood
ordinal: 245000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Files, Search, selection menus and Entry Points write internal scroll state. Evaluate public SDK operations without changing desktop navigation, virtualized row ownership or graph gesture semantics.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare Scene.set_host_scroll with existing reveal and restoration behavior on all four surfaces. Preserve wheel momentum, keyboard focus, clamping, independent offsets and variable-height rows.
- [ ] #2 Use Scene.has_pointer_capture and View.cursor where they can replace local routing or feedback. Preserve pointer cancellation, off-canvas release, graph zoom and drag.
- [ ] #3 Remove equivalent custom paths. For gaps record the exact failed case and removal condition in doc-38. Pass focused scene checks and the Project, lookup and Entry Points native journeys.
<!-- AC:END -->
