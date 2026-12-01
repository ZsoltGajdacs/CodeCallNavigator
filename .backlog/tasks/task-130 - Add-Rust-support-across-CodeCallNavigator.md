---
id: TASK-130
title: Add Rust support across CodeCallNavigator
status: Done
assignee:
  - '@codex'
created_date: '2026-11-27T14:04:00Z'
updated_date: '2026-11-30T17:46:32Z'
labels: []
dependencies: []
type: feature
ordinal: 152000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Support Cargo projects through desktop, CLI, and MCP, with the same saved results across every graph view.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Desktop, CLI, and MCP independently discover and analyze Rust with equivalent results for the same Cargo settings.
- [x] #2 Project, Entry Points, Boundaries, focused flows, and Compare support Rust workspaces, including Axum and Actix Web.
- [x] #3 Features and target triples persist through refresh and verified snapshots. Failed and canceled analysis preserves the previous graph.
- [x] #4 Shared preparation and selection refactors preserve existing language behavior.
- [x] #5 New coverage uses unit tests and headless UI wherever practical. Real Cargo and process checks cover only actual boundaries.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Refactor Java preparation ownership and exact selection.
2. Add Cargo discovery, input evidence, and pinned rust-analyzer HIR extraction.
3. Integrate graph views, Axum and Actix Web routes, and HTTP boundary evidence.
4. Add selectable variants and snapshots through CLI, MCP, and desktop.
5. Package and run deterministic verification and Code Health. The user authorized deferring live-window acceptance on the locked desktop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented Cargo discovery/variants, pinned HIR extraction, framework routing, all graph views, and release packaging through one engine path. Refactored Java preparation ownership, shared build settings, and Rust worker extraction boundaries.
Development verification passed at target/verification/changes-wpar7t9c/summary.json. The integrated run changes-j_zok8c_ passed static checks, Clippy, unit tests, integration tests including the Rust CLI variant/Compare case and real headless Rust UI case, and packaged engine and MCP installation checks.
Real packaged CLI confirmed Axum GET/HEAD /api/stock and Actix Web GET /api/orders and GET /health. CodeCallNavigator workspace extraction completed after attaching rust-analyzer’s semantic database: 10,470 nodes, 178,446 relationships, 8,150 flows in both debug and release workers.
Recorded user-approved live-window deferral. Latest full rerun still required for the workspace-scale fix and added failed-refresh regression assertion.

Final code verification at target/verification/changes-ymlmen8b/summary.json passed 143 stages through the Rust unit, integration, and headless desktop journeys, existing language fixtures, and signed packaging. The headless Rust CLI case verified same-commit feature variants and kept the saved graph after an invalid feature failed.
Latest packaged CLI and MCP produced the same Rust graph generation for the same selection (packaged-rust-client-parity.json). Packaged MCP passed six Rust operations (packaged-rust-mcp-smoke.json). Packaged watch preserved the selected aarch64-apple-darwin target and alternate feature while refreshing after adding src/bin/extra.rs (packaged-rust-watch-smoke.json).
CodeScene completed with no findings for 100 eligible files using the installed 1.5.20 binary (standalone-codescene.json). The preceding integrated run passed the performance suite and independently installed MCP journey.
The final selector stopped at native Compare with Git gate proof changed; 16 remaining stages did not run in that invocation. A previous run recorded the three live-window checks deferred on a locked Mac. The implementation criteria are verified. Leave the task In Progress because the final native gate did not pass.

TASK-137 resolved the Git gate proof race. The successful selector in target/verification/task-137-final-retry/summary.json verified native Compare in dark and light, native C# and Flow Expansion, and CodeScene on the gate fix. The existing TASK-130 record covers Rust CLI, MCP, desktop and packaging, with performance from the earlier integrated run. At user direction, close based on the cleared blocker and existing evidence. The new wide selector did not complete, and no complete repeat of the Rust task selection is claimed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Rust support was verified across desktop, CLI, and MCP. The native Compare blocker that kept this task open is resolved and both native themes passed.
<!-- SECTION:FINAL_SUMMARY:END -->
