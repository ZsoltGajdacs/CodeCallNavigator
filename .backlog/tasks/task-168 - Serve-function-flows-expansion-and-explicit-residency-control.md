---
id: TASK-168
title: Serve function flows, expansion and explicit residency control
status: To Do
assignee: []
created_date: '2026-12-27T19:04:33Z'
updated_date: '2026-12-27T19:22:44Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-167
references:
  - crates/codecallnavigator-engine/src/entrypoints/flow_expansion.rs
  - crates/codecallnavigator-engine/src/entrypoints/query
  - docs/cli-queries.md
ordinal: 188000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep ordinary graph navigation independent of loading all flow bodies.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare flow, availability, expansion, owned source and diagnostics against saved Rust graphs including generation mismatches and limits.
- [ ] #2 Show that ordinary queries avoid flow hydration. Exercise first load, repeated use, explicit release, reload, cancellation and corrupt flow objects with the same structure generation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
