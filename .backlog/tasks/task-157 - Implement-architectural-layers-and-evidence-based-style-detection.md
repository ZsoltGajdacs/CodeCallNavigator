---
id: TASK-157
title: Implement architectural layers and evidence-based style detection
status: To Do
assignee: []
created_date: '2026-12-27T19:02:23Z'
updated_date: '2026-12-27T19:22:42Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-154
references:
  - crates/codecallnavigator-core/src/architecture
  - crates/codecallnavigator-core/src/query/architecture_boundaries.rs
  - docs/architectural-layers.md
ordinal: 177000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use a single classification result for CLI consumers and desktop views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match repository rules, Spring and React presets, explicit roots, imports, signature invalidation, exclusions and invalid configuration behavior without modifying input files.
- [ ] #2 Compare Auto and explicit styles including layers, Hexagonal, Clean or Onion, vertical slices, bounded contexts, modular monolith, build modules and Functional Core / Imperative Shell.
- [ ] #3 Run positive, near-match, ambiguous and missing-evidence cases from doc-35. Verify abstention, contradictions, violations, ownership and fallback explanations.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
