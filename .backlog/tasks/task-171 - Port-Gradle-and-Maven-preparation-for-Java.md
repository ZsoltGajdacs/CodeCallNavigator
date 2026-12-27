---
id: TASK-171
title: Port Gradle and Maven preparation for Java
status: To Do
assignee: []
created_date: '2026-12-27T19:04:37Z'
updated_date: '2026-12-27T19:22:45Z'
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
- [ ] #1 Verify wrappers, reactor and composite builds, profiles, source sets, test compilation, classpaths, generated outputs and dependency observations without running application tests.
- [ ] #2 Compare cold and warm preparation, invalidation of relevant changes and missing tools. Fail on mismatched source and compiled output with usable diagnostics.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
