---
id: TASK-179
title: Qualify a relocatable Blood CLI with existing consumers
status: To Do
assignee: []
created_date: '2026-12-27T19:04:52Z'
updated_date: '2026-12-27T19:22:46Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-178
  - TASK-176
references:
  - tools/package.py
  - docs/cli-installation.md
  - docs/standalone-engine.md
  - src/engine_client
ordinal: 199000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Demonstrate engine parity before building replacement consumers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Run CLI contract and real compiler acceptance across all four languages. Compare fresh graphs, warm refresh, cancellation, artifact bytes, saved queries and diagnostic differences with Rust.
- [ ] #2 Run the current Rust desktop and current MCP against the isolated Blood engine, including analysis, navigation, stale reload, flow and comparison journeys. No fallback to a Rust engine is allowed.
- [ ] #3 Verify standalone relocation, lockfiles, adapter resources and notices. Compare time, memory, process cleanup and cache behavior against the reference and revisit standard library exceptions.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
