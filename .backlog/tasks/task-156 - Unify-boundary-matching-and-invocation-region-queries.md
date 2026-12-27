---
id: TASK-156
title: Unify boundary matching and invocation region queries
status: To Do
assignee: []
created_date: '2026-12-27T19:02:22Z'
updated_date: '2026-12-27T19:22:42Z'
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
ordinal: 176000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep cross-language inference and region membership independent of rendering and individual build tools.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reuse one resolver for normalized calls and flow targets. Preserve ambiguity blockers, unsupported evidence, boundary configuration, HTTP/navigation and cross-project provenance.
- [ ] #2 Compare single-gateway regions, member paging, directed crossing counts, isolated classes, no-region cases and deterministic ordering with the reference.
- [ ] #3 Exercise both the committed response and TASK-146 additive standalone payload. Preserve legacy decoding and document candidate differences.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
