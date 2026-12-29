---
id: TASK-170
title: Port C# build preparation and CallAtlas integration
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:36Z'
updated_date: '2026-12-29T17:38:42Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-169
references:
  - crates/codecallnavigator-engine/src/analyzers/csharp
  - patches/README.md
  - docs/standalone-engine.md
ordinal: 190000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rebuild the application-owned C# adapter in Blood while preserving the verified Roslyn extraction boundary.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exercise evaluated MSBuild inputs, SDK selection, solutions, linked files, test projects, collisions, source encoding, generated files, ownership and per-target evidence on real fixtures.
- [x] #2 Compare symbol identities, dispatch, entry points, evaluated inputs, architectural facts, effects and C# flow availability, exceptions and unsupported cases.
- [x] #3 Reapply pinned CallAtlas patches via bootstrap. Verify missing SDKs, invalid code, stale inputs and cancellation leave prior results intact.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the shared TASK-169 lifecycle. Evaluate MSBuild with the selected SDK and run patched CallAtlas through the owned process boundary. Capture and recheck compiler inputs, source ownership and imports. Normalize compiler identities, dispatch, entries, architecture, flows and diagnostics into core. Exercise real projects and failure recovery against Rust through the selector and keep the pending desktop gates from 643232f.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 links CSharpAnalysis to the reference cases. Tested changes on f5c8916 with Blood 0.0.26. Linux setup 7.513 s, compilation 91.580 s, execution 182.281 s, cleanup 0.381 s. Apple Silicon development passed 7/7. Final setup 16.858 s, compilation 761.800 s, execution 1309.100 s, cleanup 52.461 s, other stages 195.830 s. All four C# comparisons passed. Keep open pending the locked desktop gates from 643232f.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Integrated C# preparation and the patched CallAtlas adapter. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
