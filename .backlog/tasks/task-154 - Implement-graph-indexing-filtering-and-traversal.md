---
id: TASK-154
title: Implement graph indexing, filtering and traversal
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:20Z'
updated_date: '2026-12-30T12:39:28Z'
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
documentation:
  - doc-37
ordinal: 174000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One semantic graph service must answer bounded agent queries and full desktop selections.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match code visibility and independent relationship and resolution filters, excluded endpoint policy, parallel edges, self-loops, cycle and hidden counts, shortest paths, direction and depth semantics.
- [x] #2 Compare overview, file, class, neighbors, inspect, path and neighborhood results including order, roots, omission counts, traversal limits and empty graphs. Keep render membership complete before grouping.
- [x] #3 Benchmark memory and traversal on sparse and dense inputs. Compare the pinned Blood graph package against requirements before adding custom index code.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Compared the Blood 0.0.25 pkg.sig graph API before implementation. CsrDiGraph has weights, reverse, BFS and SCC, but built-in traversal lacks per-query endpoint and classification predicates, native edge identity tie breaks and witness-aware multi-root bounds. Avoid duplicating neighbor arrays or rebuilding per filter. Use two compact offset arrays pointing to original edge IDs, cached classifications and iterative traversal. Exercise query and complete render outputs against Rust, including errors and omissions, and measure sparse/dense traversal and peak memory headlessly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 52d98f7 Mac headless passed 15/15. Setup 5.32s, compilation 18.25s, tests 43.18s, cleanup 1.29s, other 3.02s. Linux offline staged snapshot passed 11/11, respectively 5.78s, 20.54s, 34.77s, 0.25s. CodeScene Rust and Python 10, Blood unsupported. No window required.

Blood 0.0.26 substitution review (TASK-221)

Compare pkg/graph and pkg/bitmap against the existing core index on filtered neighborhoods, cycle handling, traversal order and large sparse and dense graphs. Keep identity, certainty and filtering in core. Require matching results and retained-memory measurements before changing representations.

Blood 0.0.28 substitution review (TASK-223)

No new production graph traversal API in the tagged change qualifies for replacing core. Compare edge order, parallel edges, direction, distance and overflow on the incident and path fixtures before adopting pkg/graph.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented filtered directed indexes, iterative cycle detection and shared bounded queries and complete render selections. Recorded benchmark and standard replacement conditions in doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
