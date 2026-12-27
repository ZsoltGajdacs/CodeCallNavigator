---
id: TASK-161
title: Read and write compatible graph manifests and compressed objects
status: To Do
assignee: []
created_date: '2026-12-27T19:02:28Z'
updated_date: '2026-12-27T19:22:43Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
  - TASK-158
  - TASK-160
references:
  - crates/codecallnavigator-core/src/artifact/storage
  - crates/codecallnavigator-core/src/artifact/validation.rs
  - docs/graph-contract.md
  - docs/graph.schema.json
  - docs/graph.manifest.schema.json
ordinal: 181000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Existing saved graphs must remain useful throughout parallel operation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cross-read Rust and Blood structure and flow objects, manifests and supported legacy cases. Compare canonical ordering and exact bytes where required, Zstandard level 9 and BLAKE3 generation digests.
- [ ] #2 Round trips preserve metadata, diagnostics, architecture, provenance, source ownership and flow order. Reject tampering, malformed IDs, wrong version and truncated objects before use.
- [ ] #3 Record the standard-library versus native codec decision, pinned dependencies, portable paths and replacement tests.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
