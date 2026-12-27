---
id: TASK-154
title: Implement graph indexing, filtering and traversal
status: To Do
assignee: []
created_date: '2026-12-27T19:02:20Z'
updated_date: '2026-12-27T19:22:42Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
references:
  - crates/codecallnavigator-core/src/graph.rs
  - crates/codecallnavigator-core/src/graph/filter.rs
  - crates/codecallnavigator-core/src/query/selection.rs
ordinal: 174000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One semantic graph service must answer bounded agent queries and full desktop selections.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match code visibility and independent relationship and resolution filters, excluded endpoint policy, parallel edges, self-loops, cycle and hidden counts, shortest paths, direction and depth semantics.
- [ ] #2 Compare overview, file, class, neighbors, inspect, path and neighborhood results including order, roots, omission counts, traversal limits and empty graphs. Keep render membership complete before grouping.
- [ ] #3 Benchmark memory and traversal on sparse and dense inputs. Compare the pinned Blood graph package against requirements before adding custom index code.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
