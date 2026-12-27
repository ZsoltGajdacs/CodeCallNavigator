---
id: TASK-175
title: Compose framework and cross-language relationships once
status: To Do
assignee: []
created_date: '2026-12-27T19:04:45Z'
updated_date: '2026-12-27T19:22:45Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-170
  - TASK-172
  - TASK-173
  - TASK-174
references:
  - crates/codecallnavigator-engine/src/analyzers/compose.rs
  - crates/codecallnavigator-engine/src/entrypoints/inference.rs
  - crates/codecallnavigator-core/src/boundary/README.md
  - docs/standalone-engine.md
ordinal: 195000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Normalize language facts once. Resolve them through the shared core before publishing graphs and flows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify Spring events, MediatR, DI, observers, callbacks, callable values, HTTP clients and server routes, navigation, supported framework entry points and mixed-language links.
- [ ] #2 Test duplicate routes, ambiguous receivers, near misses, unsupported blockers and reference-only facts. Graph and chart targets agree on certainty, evidence and source spans.
- [ ] #3 Compare incremental inference with clean rebuilds, including policy changes and clear-cache. Confirm no linkage based only on registration or spelling.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
