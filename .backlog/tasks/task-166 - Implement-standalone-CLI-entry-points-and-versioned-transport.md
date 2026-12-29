---
id: TASK-166
title: Implement standalone CLI entry points and versioned transport
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:29Z'
updated_date: '2026-12-29T17:38:42Z'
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
- [x] #1 Compare argument handling, help, version, capabilities, discovery, graph-path, clear-cache, root mapping, layer and Cargo choices, limits and exit codes. Advertise only working features.
- [x] #2 Verify versioned serve-once, query and session framing with mixed valid and malformed requests, typed and legacy failures, explicit EOF, stdout isolation and cancellation.
- [x] #3 Exercise executable selection and analyzer resource version mismatches from outside the checkout. No desktop or Graphviz dependency for the standalone engine.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Share one engine dispatcher between the public CLI and internal executable. Reuse Blood discovery, Cargo selection and library operations. Keep line framing bounded with per-frame UTF-8 and JSON errors and route typed failures separately from legacy failures. Check executable and analyzer identity from outside the checkout and exercise paired CLI and protocol cases. Restrict capabilities to implemented operations.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented the CLI and framed transports. EngineCli and EngineTransport passed including three staged parser cases. Scope and replacement checks are in doc-37. Blood 0.0.25 selects downstream tests in core by default, so unit runs filter by package while engine tests use staged native libraries. Mac from 643232f passed 7/7 development and 63/66 final stages. Setup 14.3s, compilation 566.0s, tests and gates 1093.0s, cleanup 9.7s, other 232.7s. Desktop locked before C#, flow comparison and flow expansion acceptance. Retain base 643232f for the outstanding Mac run.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented standalone CLI entry points and versioned transport. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
