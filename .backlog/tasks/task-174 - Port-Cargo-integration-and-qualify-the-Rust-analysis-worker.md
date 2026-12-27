---
id: TASK-174
title: Port Cargo integration and qualify the Rust analysis worker
status: To Do
assignee: []
created_date: '2026-12-27T19:04:43Z'
updated_date: '2026-12-27T19:22:45Z'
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
- [ ] #1 Compare workspace and package selection, features, no-default-features, configured targets, locked snapshots, build scripts, procedural macro inputs and source verification limitations.
- [ ] #2 Verify binary starts, Axum and Actix routes, symbol and flow evidence, unresolved indirect calls and worker failure behavior against real Cargo projects.
- [ ] #3 Inventory application policy in the existing worker. Move portable policy to Blood and document any compiler-only bridge and its replacement conditions. No production Rust application executable is required.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
