---
id: TASK-156
title: Unify boundary matching and invocation region queries
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:22Z'
updated_date: '2026-12-30T12:39:28Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-154
references:
  - crates/codecallnavigator-core/src/boundary/README.md
  - crates/codecallnavigator-core/src/query/invocation_boundaries.rs
  - crates/codecallnavigator-core/src/query/invocation_boundaries/overview.rs
documentation:
  - doc-37
ordinal: 176000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep cross-language inference and region membership independent of rendering and individual build tools.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Reuse one resolver for normalized calls and flow targets. Preserve ambiguity blockers, unsupported evidence, boundary configuration, HTTP/navigation and cross-project provenance.
- [x] #2 Compare single-gateway regions, member paging, directed crossing counts, isolated classes, no-region cases and deterministic ordering with the reference.
- [x] #3 Exercise both the committed response and TASK-146 additive standalone payload. Preserve legacy decoding and document candidate differences.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use TASK-155 class identities, recognized entries and boundary inventory. Match normalized scopes and conservative HTTP and navigation resolution once for both graph relationships and exact flow call targets. Detect single-gateway regions using source components and dominators, then implement paged views and directed counts. Compare both Rust overview payloads including standalone data and legacy absence, and test ambiguity, depth, ownership and missing evidence with the headless selectors. Keep disk configuration normalization for TASK-160 and flow chart composition for TASK-158.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 8063515, headless Mac passed 120 unit and 299 integration tests. Setup 7.66s, compile 18.93s, test 232.28s, cleanup 1.29s, static 0.33s. Offline Linux snapshot passed 11/11 stages, setup 6.14s, compile 18.93s, test 36.43s and cleanup 0.31s. No native checks needed.

Blood 0.0.28 substitution review (TASK-223)

YAML now rejects untagged integers as floats. Keep the explicit signed and unsigned checks in deployment_string. Verify numeric scalars, quoted numbers and malformed boundary definitions.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Matched conservative deployment routing and shared call-site evidence. Implemented single-gateway detection and paginated queries with additive standalone and legacy payload tests. Recorded eventual dominator replacement in doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
