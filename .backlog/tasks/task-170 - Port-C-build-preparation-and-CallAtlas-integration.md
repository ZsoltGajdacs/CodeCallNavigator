---
id: TASK-170
title: Port C# build preparation and CallAtlas integration
status: To Do
assignee: []
created_date: '2026-12-27T19:04:36Z'
updated_date: '2026-12-27T19:22:44Z'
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
- [ ] #1 Exercise evaluated MSBuild inputs, SDK selection, solutions, linked files, test projects, collisions, source encoding, generated files, ownership and per-target evidence on real fixtures.
- [ ] #2 Compare symbol identities, dispatch, entry points, evaluated inputs, architectural facts, effects and C# flow availability, exceptions and unsupported cases.
- [ ] #3 Reapply pinned CallAtlas patches via bootstrap. Verify missing SDKs, invalid code, stale inputs and cancellation leave prior results intact.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
