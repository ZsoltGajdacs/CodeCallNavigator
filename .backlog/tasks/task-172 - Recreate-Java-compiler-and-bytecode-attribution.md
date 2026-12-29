---
id: TASK-172
title: Recreate Java compiler and bytecode attribution
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:39Z'
updated_date: '2026-12-29T17:38:43Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-171
references:
  - crates/codecallnavigator-engine/src/analyzers/java
  - tools/java-bytecode
  - crates/codecallnavigator-engine/src/analyzers/java/engine.rs
ordinal: 192000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Compiler and bytecode evidence must stay correlated across Java source and relationship views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare javac attribution, java-callgraph2 and BCEL bindings, class-file ownership, overloads, bridges, visibility, Java starts, lambda fingerprints, method references and ambiguity diagnostics with Rust.
- [x] #2 Verify chart extraction, Reactor operators, exceptional control paths, method policy and architectural facts on the frozen Java corpus. Missing or conflicting evidence stays conservative.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use TASK-171 compiled contexts, real JDK 25 ContextStager, Analyzer and SourceInventory. Verify status, ownership and compiler inputs before and after each job. Normalize bytecode and inventory facts in core, bind flows, lambda identities, references, Reactor and framework facts, and merge contexts conservatively. Compare snapshots, flows and diagnostics on paired real fixtures. Work in a separate checkout from the Linux-verified preparation code and commit after TASK-171.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 records JavaGraph and the helper replacement test. Blood 0.0.26 changes on 70f5275 passed development 7/7. Mac setup 15.686 s, compilation 714.705 s, execution 1435.845 s, cleanup 52.778 s, other stages 288.752 s. Linux from f5c8916 included the preceding changes. Setup 13.640 s, compilation 124.697 s, execution 264.612 s, cleanup 0.742 s. Keep open pending native acceptance.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Java compiler and bytecode attribution. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
