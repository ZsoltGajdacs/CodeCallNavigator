---
id: TASK-151
title: Establish isolated Blood packages and enforce dependency direction
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:16Z'
updated_date: '2026-12-30T12:39:28Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-150
references:
  - AGENTS.md
  - Cargo.toml
  - docs/standalone-engine.md
documentation:
  - doc-37
  - doc-38
ordinal: 171000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the working application and its installed commands usable throughout the rebuild.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A pinned compiler, standard library and locked packages build an isolated core without desktop or analyzer imports. Record build, upgrade and rollback commands for Apple Silicon.
- [x] #2 Automated negative cases reject core to consumer imports, desktop to engine library links, and MCP to any application package including test and source inclusion. Verify no Rust binary, PATH entry, live data or signing identity is overwritten.
- [x] #3 Define how package upgrades compare native Blood facilities with custom adapters. Seed the exception register for storage, compression, process control, MCP, UI and Metal, with a named owning task and removal test.
- [x] #4 Build five separate packages under blood/. Only engine and desktop import core. Only ui imports desktop. Keep mcp independent, including in tests. Use minimal build targets for later phases.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Register an isolated Blood compiler check and negative package cases through the selector. Pin the workspace, build all five minimal targets independently and verify allowed dependencies and forbidden test and source edges. Document exception retirement, upgrade and rollback. Preserve full verification for manifest edits.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Six negative and positive boundary cases passed after an initial missing-module failure. All five independent frozen builds passed in the full selector. Rust 1.100.0 matches release CI and passed Clippy. Python review and safeguard passed after simplifying the dependency scanner. CodeScene explicitly rejects Blood files as unsupported. Additional full-plan checks pending.

Full plan from 335988f with the TASK-216 resolver passed 65 of 68 stages. All five frozen builds, six architecture tests, compiler-backed integration, packaging, performance, CodeScene and cleanup passed. Timings in seconds were 13.346 setup, 559.570 compilation, 1002.348 tests, 48.926 cleanup and 203.107 other. Only three native checks were deferred by the locked macOS session, covering C# desktop, flow comparison and flow expansion. The earlier C# desktop run passed at 1050 × 680 in both themes with an approved temporary Spaceman float rule for dev.codecallnavigator.app. The rule has been removed. Keep this task open pending native acceptance or explicit exception. Doc-37 links the cases, SDK delta and doc-38 replacement register.

Cloud implementation may proceed via TASK-217 and TASK-152. Outstanding acceptance remains mandatory before TASK-164.

Full Mac selector from 335988f at 69f10d2 passed all 106 stages. All five frozen packages and the native C# desktop, saved comparison and flow expansion journeys passed. Both themes used 1050 × 680. See doc-37 for measurements.

Blood 0.0.28 substitution review (TASK-223)

Keep the five product imports unchanged. If adopting Ffi.archives, extend the exact manifest checker for pinned per-target hashes and reviewed exports. Prove a missing archive fails offline and an unapproved link remains rejected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified the five isolated Blood packages and dependency boundaries. Native acceptance is complete in both themes.
<!-- SECTION:FINAL_SUMMARY:END -->
