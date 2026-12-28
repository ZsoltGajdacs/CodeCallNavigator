---
id: TASK-153
title: Define the shared Blood model and canonical symbol identities
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:19Z'
updated_date: '2026-12-28T10:27:53Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-212
references:
  - crates/codecallnavigator-core/src/model.rs
  - crates/codecallnavigator-core/src/method_policy.rs
  - crates/codecallnavigator-core/src/artifact/identity.rs
documentation:
  - doc-37
ordinal: 173000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use a single typed representation of symbols, evidence and ownership across graph and flow operations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match Rust IDs, logical roots, signatures, source spans, anonymous disambiguation, method inclusion and legacy policy behavior across languages. Keep native bindings distinct from exported identities.
- [x] #2 Represent certainty, classification, counts, unavailable bodies, diagnostics and provenance without lossy string conversions. References and potential targets never imply execution.
- [x] #3 Reject collisions, unknown references and unmapped owned paths. Test stable IDs across relocated checkouts, overloads and reordered input.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Define typed nodes and relationships, source evidence, validation and pruning against Rust core. Implement root-aware canonical identities and separate native lookup with exact Rust-compatible JSON and semantic ownership. Verify relocation, reorder, overloads, anonymous names, invalid facts, policy versions and certainty with real fixtures through headless selector.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ddd45c2, initial red checks caught unmapped evidence paths. Fixed and covered registration, invocation and generation ownership. All 15 headless Mac and 11 offline Linux ARM64 stages passed, including 27 tests selected by the native Blood core invocation. Mac setup 5.650s, compilation 17.048s, tests 40.707s, cleanup 1.225s and other 2.206s. Python and Rust CodeScene checks passed, Blood unsupported.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the shared model, canonical ownership, relationship classification and pruning. Rust and Blood export identity sets agree on the cross-language fixture. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
