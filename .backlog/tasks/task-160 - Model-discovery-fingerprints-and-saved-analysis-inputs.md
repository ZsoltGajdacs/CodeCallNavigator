---
id: TASK-160
title: Model discovery, fingerprints and saved analysis inputs
status: To Do
assignee: []
created_date: '2026-12-27T19:02:27Z'
updated_date: '2026-12-27T19:22:43Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
references:
  - crates/codecallnavigator-core/src/discovery
  - crates/codecallnavigator-core/src/fingerprint
  - crates/codecallnavigator-core/src/freshness.rs
  - docs/graph-freshness.md
ordinal: 180000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep discovery metadata and verification decisions reusable across language adapters.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match solution, project, Maven, Gradle, TypeScript and Cargo targets, exclusions, ordering, defaults and linked-root mappings without executing builds during discovery.
- [ ] #2 Compare source, dependency, generated input, configuration and observed build fingerprints. Exclude graph outputs and volatile observations and preserve unresolved attribution.
- [ ] #3 Verify changes, deleted inputs, stale and unverifiable reasons, scan exclusions, symlinks, path escape and relocation cases on isolated fixtures.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
