---
id: TASK-153
title: Define the shared Blood model and canonical symbol identities
status: To Do
assignee: []
created_date: '2026-12-27T19:02:19Z'
updated_date: '2026-12-27T19:23:26Z'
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
ordinal: 173000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use a single typed representation of symbols, evidence and ownership across graph and flow operations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match Rust IDs, logical roots, signatures, source spans, anonymous disambiguation, method inclusion and legacy policy behavior across languages. Keep native bindings distinct from exported identities.
- [ ] #2 Represent certainty, classification, counts, unavailable bodies, diagnostics and provenance without lossy string conversions. References and potential targets never imply execution.
- [ ] #3 Reject collisions, unknown references and unmapped owned paths. Test stable IDs across relocated checkouts, overloads and reordered input.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
