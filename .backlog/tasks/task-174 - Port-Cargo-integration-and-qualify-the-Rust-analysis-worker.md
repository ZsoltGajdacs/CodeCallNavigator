---
id: TASK-174
title: Port Cargo integration and qualify the Rust analysis worker
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:43Z'
updated_date: '2026-12-29T17:38:43Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-169
references:
  - crates/codecallnavigator-engine/src/analyzers/rust.rs
  - tools/rust-analyzer
  - tools/rust_worker.py
  - docs/standalone-engine.md
ordinal: 194000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Analyzing Rust is a feature of the current application. Preserve rust-analyzer as a compiler dependency where required and isolate any remaining Rust-specific code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare workspace and package selection, features, no-default-features, configured targets, locked snapshots, build scripts, procedural macro inputs and source verification limitations.
- [x] #2 Verify binary starts, Axum and Actix routes, symbol and flow evidence, unresolved indirect calls and worker failure behavior against real Cargo projects.
- [x] #3 Inventory application policy in the existing worker. Move portable policy to Blood and document any compiler-only bridge and its replacement conditions. No production Rust application executable is required.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Reuse Cargo selection and run a pinned compiler-only rust-analyzer worker with separate production and test facts. Port overlay and diagnostic policy into core. Guard watched inputs and source hashes. Compare real workspaces, routes, cfg, procedural macro and build inputs, locked mode and failures with Rust. Commit after TASK-173.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on 0e67ab5 passed Mac development. Linux verification from 0c1fba1 included preceding changes. Setup 18.38 s, compilation 151.649 s, execution 359.307 s, cleanup 0.782 s. Linux ARM64 passed 14/14 stages including 115 integrations. Native verification remains open for the cumulative macOS selector from 643232f. Mac development setup 3.757 s, compilation 106.778 s, execution 37.537 s and cleanup 2.279 s.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Cargo analysis with a compiler-only Rust worker. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
