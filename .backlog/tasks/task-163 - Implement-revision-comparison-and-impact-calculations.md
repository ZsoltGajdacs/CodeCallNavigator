---
id: TASK-163
title: Implement revision comparison and impact calculations
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:31Z'
updated_date: '2026-12-28T13:55:41Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-161
  - TASK-154
references:
  - crates/codecallnavigator-core/src/artifact/compare.rs
  - crates/codecallnavigator-core/src/artifact/comparison_changes
  - crates/codecallnavigator-core/src/artifact/impact.rs
  - docs/cli-queries.md
documentation:
  - doc-37
ordinal: 183000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Provide one comparison model for machine consumers and paired views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare exact changes in methods, relationships, classes, files, source and flows with verified revision and snapshot identities. Preserve absent sides, ambiguous attribution, rename and manual counterpart behavior.
- [x] #2 Verify caller impact, changed-source attribution, diff ordering, limits, paging and unchanged results against real saved revisions. Keep Git edits distinct from saved semantic differences.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Work on isolated validated TASK-161 endpoint inputs only until that dependency lands. Preserve raw extensions, missing fields, typed graph facts and source presence. Port canonical detailed differences and binding plus method, class, file and flow comparisons. Attribute Git ranges separately via bounded reverse evidence. Compare complete serialized Rust results, revision labels, limits and pages against Blood with real portable endpoints. Keep Git and retrieval effects outside core. Integrate and verify separately in dependency order.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 95d17ab, development and final passed. Mac setup 5.3s, compilation 39.6s, tests 59.3s, cleanup 1.6s. Offline Linux setup 5.8s, compilation 47s, tests 48.5s, cleanup 0.3s. No windows selected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented revision comparisons, paged changes, conservative attribution from captured Git edits, explicit flow pairing and caller impact. Verified repeated lines and strongly asymmetric edits against Rust.
<!-- SECTION:FINAL_SUMMARY:END -->
