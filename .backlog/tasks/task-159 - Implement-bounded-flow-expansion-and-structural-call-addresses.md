---
id: TASK-159
title: Implement bounded flow expansion and structural call addresses
status: To Do
assignee: []
created_date: '2026-12-27T19:02:26Z'
updated_date: '2026-12-27T19:22:43Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-158
  - TASK-156
references:
  - crates/codecallnavigator-core/src/flow/expanded
  - crates/codecallnavigator-core/src/query/expansion.rs
  - docs/cli-queries.md
ordinal: 179000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Repeated invocations and recursion must be addressable without conflating identical methods.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare structural occurrence IDs, explicit dispatch choices, entry, return, throw and cleanup edges, recursive stops, sibling expansions and exact owned source binding.
- [ ] #2 Exercise each documented depth, count, byte and source budget at and beyond its limit. Preserve caller paths and explain unsupported synchronous, async and deferred boundaries.
- [ ] #3 Demonstrate independent collapse and deterministic replay without changing the saved graph.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
