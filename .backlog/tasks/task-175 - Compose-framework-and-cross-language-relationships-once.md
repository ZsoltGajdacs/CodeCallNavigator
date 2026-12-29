---
id: TASK-175
title: Compose framework and cross-language relationships once
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:45Z'
updated_date: '2026-12-29T17:38:43Z'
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
- [x] #1 Verify Spring events, MediatR, DI, observers, callbacks, callable values, HTTP clients and server routes, navigation, supported framework entry points and mixed-language links.
- [x] #2 Test duplicate routes, ambiguous receivers, near misses, unsupported blockers and reference-only facts. Graph and chart targets agree on certainty, evidence and source spans.
- [x] #3 Compare incremental inference with clean rebuilds, including policy changes and clear-cache. Confirm no linkage based only on registration or spelling.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Bind captured deployment scopes to selected builds, validate application ownership and resolve merged compiler facts exactly once. Compare paired mixed-language Spring and ASP.NET projects, ambiguous routes, dispatch, entries and exact flow evidence. Exercise policy and source invalidation, disabled inference cache and clear-cache against clean Rust and Blood builds. Commit after TASK-174.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on 35d2898 passed Mac development. Linux verification from 70f5275 included preceding changes. Setup 10.577 s, compilation 136.576 s, execution 566.307 s, cleanup 0.986 s. Linux ARM64 passed 14/14 stages including 118 integrations. Native verification remains open for the cumulative macOS selector from 643232f. Mac development setup 3.812 s, compilation 100.756 s, execution 37.192 s and cleanup 2.106 s.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Composed framework and cross-language inference. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
