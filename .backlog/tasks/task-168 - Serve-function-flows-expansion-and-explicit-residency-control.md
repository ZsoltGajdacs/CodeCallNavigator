---
id: TASK-168
title: Serve function flows, expansion and explicit residency control
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:33Z'
updated_date: '2026-12-29T17:38:42Z'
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
- [x] #1 Compare flow, availability, expansion, owned source and diagnostics against saved Rust graphs including generation mismatches and limits.
- [x] #2 Show that ordinary queries avoid flow hydration. Exercise first load, repeated use, explicit release, reload, cancellation and corrupt flow objects with the same structure generation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build paired flow and expansion cases against the real Rust reference. Keep portable resident flow inventory separate from structural indexes. Preserve generation and root ownership, verify the flow object before publishing residency, and allow explicit release after a catalog replacement. Check cancellation, corruption, retry and limits with the selector. Carry the pending desktop gates from 643232f.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
FlowQueries and QueryCancellation passed, including repeated use, corrupted inventory replacement and portable expansion without a mapped secondary checkout. See doc-37. Fixed test-only fixture placement discovered during cold compilation. Development passed 7/7 stages from 7fc36f5. Final Mac selector from 643232f passed 72/75 stages. Setup 14.0s, compilation 558.6s, tests and gates 1083.5s, cleanup 9.4s, other 224.2s. C# desktop, flow comparison and flow expansion acceptance remain pending while locked.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added flow queries, expansion and explicit residency control. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
