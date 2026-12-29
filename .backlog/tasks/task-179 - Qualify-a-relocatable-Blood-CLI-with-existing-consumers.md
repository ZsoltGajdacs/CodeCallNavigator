---
id: TASK-179
title: Qualify a relocatable Blood CLI with existing consumers
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:52Z'
updated_date: '2026-12-29T17:38:43Z'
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
- [x] #1 Run CLI contract and real compiler acceptance across all four languages. Compare fresh graphs, warm refresh, cancellation, artifact bytes, saved queries and diagnostic differences with Rust.
- [x] #2 Run the current Rust desktop and current MCP against the isolated Blood engine, including analysis, navigation, stale reload, flow and comparison journeys. No fallback to a Rust engine is allowed.
- [x] #3 Verify standalone relocation, lockfiles, adapter resources and notices. Compare time, memory, process cleanup and cache behavior against the reference and revisit standard library exceptions.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build a separate frozen CLI distribution with the same two public binary names, pinned adapters and notices. Move it away from all build inputs, verify failure on missing resources, and test the installer and compiler results. Exercise current Rust desktop and MCP consumers against the isolated binary with explicit engine paths. Compare warm and fresh runs, cleanup and memory against Rust. Use the existing selector and commit after TASK-178. Record outstanding locked desktop journeys separately.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on 80cd717 passed Mac development. Linux verification from d46288e included preceding changes. Setup 11.436 s, compilation 194.415 s, execution 605.597 s, cleanup 1.093 s. Linux ARM64 passed 15/15 stages including 138 integrations. Cumulative macOS ARM64 verification from 643232f passed 118 of 121 stages, including all 419 Python integrations, 13 headless Rust desktop and MCP consumer checks, packaging, performance and cleanup. The locked Mac deferred windowed C#, flow comparison and flow expansion acceptance. These three checks remain open for TASK-166 through TASK-179. Final Mac setup 17.190 s, compilation 648.726 s, execution 1659.278 s, cleanup 49.455 s, other stages 193.829 s. Doc-39 describes the standalone distribution and handoff.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Qualified the relocatable Blood CLI with existing Rust desktop and MCP consumers. Rust remains the release default. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
