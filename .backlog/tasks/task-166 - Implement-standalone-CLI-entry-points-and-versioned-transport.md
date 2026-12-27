---
id: TASK-166
title: Implement standalone CLI entry points and versioned transport
status: To Do
assignee: []
created_date: '2026-12-27T19:04:29Z'
updated_date: '2026-12-27T19:22:44Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-165
references:
  - crates/codecallnavigator-engine/src/ccnavigator.rs
  - crates/codecallnavigator-engine/src/entrypoints/arguments.rs
  - crates/codecallnavigator-engine/src/entrypoints/machine.rs
  - docs/standalone-engine.md
ordinal: 186000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the public command and internal executable thin over the same Blood operations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare argument handling, help, version, capabilities, discovery, graph-path, clear-cache, root mapping, layer and Cargo choices, limits and exit codes. Advertise only working features.
- [ ] #2 Verify versioned serve-once, query and session framing with mixed valid and malformed requests, typed and legacy failures, explicit EOF, stdout isolation and cancellation.
- [ ] #3 Exercise executable selection and analyzer resource version mismatches from outside the checkout. No desktop or Graphviz dependency for the standalone engine.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
