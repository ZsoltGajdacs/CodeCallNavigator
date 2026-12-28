---
id: TASK-157
title: Implement architectural layers and evidence-based style detection
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:23Z'
updated_date: '2026-12-28T11:42:07Z'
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
documentation:
  - doc-37
ordinal: 177000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use a single classification result for CLI consumers and desktop views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match repository rules, Spring and React presets, explicit roots, imports, signature invalidation, exclusions and invalid configuration behavior without modifying input files.
- [x] #2 Compare Auto and explicit styles including layers, Hexagonal, Clean or Onion, vertical slices, bounded contexts, modular monolith, build modules and Functional Core / Imperative Shell.
- [x] #3 Run positive, near-match, ambiguous and missing-evidence cases from doc-35. Verify abstention, contradictions, violations, ownership and fallback explanations.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Port versioned compiler facts and one evidence pipeline from declarations to bound operations, ownership, rules and reports. Keep read-only layer configuration separate from architecture style evaluation. Pin first-party YAML and regex from Blood 0.0.25, preserve capability boundaries and prepare offline package caches. Check exact rules, imports and cache signatures. Exercise corroborated styles, ambiguity, conflicts, missing evidence, build modules and functional core using doc-35, core fixtures and paired Rust query probes. Run the full computed headless selector, deferring only genuine window checks, and offline Linux verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 565e972 on macOS, development passed and full headless passed 65 stages. Three live desktop journeys remain deferred. Setup 8.5s, compilation 563.8s, tests 852.4s, cleanup 49s, other 491.3s. Linux snapshot passed 11 stages with setup 8.7s, compilation 25s, tests 48.4s and cleanup 0.4s.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added shared architecture detection and read-only layer rules with pinned YAML and regex packages. Documented adapter replacements and parity coverage.
<!-- SECTION:FINAL_SUMMARY:END -->
