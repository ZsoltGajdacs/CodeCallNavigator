---
id: TASK-172
title: Recreate Java compiler and bytecode attribution
status: To Do
assignee: []
created_date: '2026-12-27T19:04:39Z'
updated_date: '2026-12-27T19:22:45Z'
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
- [ ] #1 Compare javac attribution, java-callgraph2 and BCEL bindings, class-file ownership, overloads, bridges, visibility, Java starts, lambda fingerprints, method references and ambiguity diagnostics with Rust.
- [ ] #2 Verify chart extraction, Reactor operators, exceptional control paths, method policy and architectural facts on the frozen Java corpus. Missing or conflicting evidence stays conservative.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
