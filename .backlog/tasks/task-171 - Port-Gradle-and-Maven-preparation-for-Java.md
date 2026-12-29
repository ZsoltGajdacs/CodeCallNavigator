---
id: TASK-171
title: Port Gradle and Maven preparation for Java
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:37Z'
updated_date: '2026-12-29T17:38:42Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-169
references:
  - crates/codecallnavigator-engine/src/analyzers/java/build.rs
  - crates/codecallnavigator-engine/src/analyzers/java/gradle.rs
  - crates/codecallnavigator-engine/src/analyzers/java/maven
  - tools/maven-metadata
ordinal: 191000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve build-tool fidelity and incremental reuse separately from Java graph semantics.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Verify wrappers, reactor and composite builds, profiles, source sets, test compilation, classpaths, generated outputs and dependency observations without running application tests.
- [x] #2 Compare cold and warm preparation, invalidation of relevant changes and missing tools. Fail on mismatched source and compiled output with usable diagnostics.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Preflight native Gradle and Maven metadata for every Java target before compiling. Check module ownership, configuration, source sets, producer and dependency inputs. Run native incremental test compilation with execution disabled and verify fresh compiler journals, output membership and source identities. Expose a headless preparation probe to compare real fixtures with Rust. Leave graph extraction to TASK-172. Develop separately while TASK-170 verifies and commit after it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 links JavaPreparation and replacement conditions. Tested changes on 0c1fba1 with Blood 0.0.26. Linux verification based on f5c8916 included TASK-170. Setup 10.839 s, compilation 87.399 s, execution 206.693 s, cleanup 0.381 s. Apple Silicon development passed 7/7. Final setup 15.225 s, compilation 708.871 s, execution 1397.267 s, cleanup 53.353 s, other stages 209.891 s. All three Java comparisons passed. Keep open pending the locked desktop gates from 643232f.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented Gradle and Maven project preparation. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
