---
id: TASK-155
title: Restore symbol search and entry point semantics
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:21Z'
updated_date: '2026-12-30T12:39:28Z'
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
documentation:
  - doc-37
ordinal: 175000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Entry candidates and verified executable starts need separate identities. Search must remain independent of canvas limits.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare ranked class, file-backed and method results across visibility, overload, duplicate name, Unicode, pagination and no-hit cases. Preserve build and container identity.
- [x] #2 Match compiler-verified starts, framework and uncalled candidates, catalogs, route and reachable-class search, witness paths, focus depth, filters and missing metadata.
- [x] #3 Prove hidden symbols remain searchable and incomplete traversal is reported.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build a full-generation name index preserving class triples and method aliases independently from canvas limits. Add route metadata to support recognized entry descriptions while keeping generic candidates separate. Reuse indexed traversal for overview and witness-aware focus. Match reverse search ranking, certainty upgrades, pagination, completeness and limits. Compare real Rust and Blood search outputs, exercise hidden and Unicode cases and validate via headless Mac and offline Linux selectors.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 17dffb3 with TASK-219, 68 core tests passed. Mac 24/24 including setup 8.97s, compile 17.75s, tests 228.67s, cleanup 1.27s, static 0.58s. Offline Linux snapshot 11/11, setup 5.80s, compile 18.72s, tests 36.36s, cleanup 0.31s. Rare Unicode final sigma context remains approximate pending standard Unicode case properties. No window required.

Blood 0.0.28 substitution review (TASK-223)

Recheck fuzzy against core substring and exact-match semantics using case, Unicode punctuation, escaped spaces, tie order and paged results. Query parsing changes alone cannot justify a production dependency.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented ranked symbol search, route recognition, catalog pages, focus, overview and bounded reverse witnesses. Preserved uncalled candidates separately and recorded Unicode replacement tests in doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
