---
id: TASK-169
title: Build one analysis lifecycle for commands and sessions
status: To Do
assignee: []
created_date: '2026-12-27T19:04:34Z'
updated_date: '2026-12-27T19:22:44Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-166
references:
  - crates/codecallnavigator-engine/src/analyzers/session.rs
  - crates/codecallnavigator-engine/src/analyzers/compose.rs
  - crates/codecallnavigator-engine/src/entrypoints/analysis
  - crates/codecallnavigator-engine/src/entrypoints/analysis_session.rs
ordinal: 189000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Unify selection, preparation, evidence, composition and publication across interactive and headless callers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Use explicit transitions covering selection, preparation, normalization, verification, publication, cancellation and terminal failure. A partial target set cannot publish as success.
- [ ] #2 Verify lock ownership and expected-generation checks before preparation, mid-build input changes, progress ordering, stage metrics, last-good retention and typed failure recovery.
- [ ] #3 The same operation handles analyze and versioned desktop requests. Keep build execution separate from compiler fact processing and graph policy.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
