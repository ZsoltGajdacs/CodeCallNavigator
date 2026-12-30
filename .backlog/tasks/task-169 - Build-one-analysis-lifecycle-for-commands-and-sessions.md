---
id: TASK-169
title: Build one analysis lifecycle for commands and sessions
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:34Z'
updated_date: '2026-12-30T12:39:29Z'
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
- [x] #1 Use explicit transitions covering selection, preparation, normalization, verification, publication, cancellation and terminal failure. A partial target set cannot publish as success.
- [x] #2 Verify lock ownership and expected-generation checks before preparation, mid-build input changes, progress ordering, stage metrics, last-good retention and typed failure recovery.
- [x] #3 The same operation handles analyze and versioned desktop requests. Keep build execution separate from compiler fact processing and graph policy.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Share selection, project lease, expected generation, stage progress, preparation, normalization, evidence checks, encoding and publication between CLI and machine attempts. Exercise a first real compiler path with the existing TypeScript adapter, deferring full adapter qualification to TASK-173. Prove cancellation, stale input and partial failures retain the previous graph. Keep automatic observation and refresh for TASK-176 and Git attribution for TASK-177. Carry the pending desktop gates from 643232f.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 records the paired publication and lifecycle evidence. The 0.0.26 upgrade verified these working changes before the upgrade commit. macOS development passed 7/7. Final compilation 582.950 s, setup 13.823 s, tests 1054.241 s, cleanup 48.713 s and other stages 188.618 s. Linux ARM64 passed 13/13. Keep open pending the three desktop checks from 643232f. The TASK-221 waiver applied only to the upgrade.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.

Blood 0.0.28 substitution review (TASK-223)

Check worker fork and cancellation after typed fork lowering. Preserve staged publication, cancellation deadlines and exact-once cleanup across the compiler adapters.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Unified command and session analysis publication and cancellation. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
