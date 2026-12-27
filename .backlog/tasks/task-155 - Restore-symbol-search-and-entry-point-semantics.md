---
id: TASK-155
title: Restore symbol search and entry point semantics
status: To Do
assignee: []
created_date: '2026-12-27T19:02:21Z'
updated_date: '2026-12-27T19:22:42Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-154
references:
  - crates/codecallnavigator-core/src/search.rs
  - crates/codecallnavigator-core/src/entry_points.rs
  - crates/codecallnavigator-core/src/query/entry_points.rs
ordinal: 175000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Entry candidates and verified executable starts need separate identities. Search must remain independent of canvas limits.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare ranked class, file-backed and method results across visibility, overload, duplicate name, Unicode, pagination and no-hit cases. Preserve build and container identity.
- [ ] #2 Match compiler-verified starts, framework and uncalled candidates, catalogs, route and reachable-class search, witness paths, focus depth, filters and missing metadata.
- [ ] #3 Prove hidden symbols remain searchable and incomplete traversal is reported.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
