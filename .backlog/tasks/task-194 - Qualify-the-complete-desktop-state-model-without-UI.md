---
id: TASK-194
title: Qualify the complete desktop state model without UI
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:20Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-214
references:
  - src/ui_tests/cli_backend
  - src/cli.rs
  - docs/reference.md
ordinal: 214000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Require observable behavior before adding widgets. The earlier BloodGraph prototype is a learning aid, not a feature ceiling.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Replay the desktop journey inventory through real Blood engine and headless state transitions. Compare navigation, selection, layout facts, project switching, filters, analysis, freshness, source, flow and comparison outcomes.
- [x] #2 Prove command-line desktop entry points, cache migration, bounded memory, child cleanup and no production fixture fallback. Track time to first useful view and repeated navigation including process costs.
- [x] #3 Review duplicated decisions, bridge responsibilities and current Blood libraries. Resolve unexplained state or geometry differences before UI implementation.
- [x] #4 Run a standalone desktop consumer with no graphics libraries or window. Replay typed actions against prepared views, check revision reuse and reader release, and pass the package dependency checks before native UI work.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Expose a scoped headless desktop runtime using existing workers. Exercise the public package through a standalone consumer and the real Blood CLI. Measure time to useful geometry and repeated navigation with process ownership. Reconcile the Rust journey inventory, check package and bridge boundaries and run Linux and deferred macOS verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
macOS ARM64 focused final changes-lad4lrov passed all 17 stages with 170 desktop unit tests and 42 integration cases. External consumer reached first useful layout in 305 ms, repeated navigation in 157/160/129 ms and exited with no surviving sampled descendants. See doc-38 for the composition contract. Phase base f7a5ab7. Linux ARM64 and deferred macOS verification still pending.

Linux ARM64 offline build from f7a5ab7 to verification snapshot 8081508e1adf1ca45a0a29d2149b570116563595dc963ff8077ff81056421b4c passed cloud-unit changes-9dc4m_rm and cloud changes-busm2o8b (16 stages, 170 desktop units, 185 integration cases). Linked libm for SQLite FTS5, checked /proc executable identity when Linux Node reports MainThread. Packaged engine external consumer passed with 31 sampled descendants reaped. macOS phase-wide verification and native acceptance pending.

Final macOS ARM64 phase selector from f7a5ab7 passed 93/93 stages (changes-1discp7c), including all nine acceptance gates and performance and cleanup. The executable tree matches Linux snapshot 8081508e. No deferred checks remain for this phase. See doc-37 and doc-38 for timings, coverage, SDK replacement criteria and UI-specific work.

Blood 0.0.28 substitution review (TASK-223)

Keep the scoped DesktopHost composition root. Exercise worker services, staged external consumers and child shutdown on both platforms. Verify process identity through the executable when Linux Node reports MainThread.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Composed a scoped desktop runtime over existing service lanes. Qualified typed replay, stale revision rejection, worker cleanup, saving, trace anchors and reader release from a headless client. Both Linux and macOS passed. Native widget fidelity and dense-map visual review remain in the UI phase.
<!-- SECTION:FINAL_SUMMARY:END -->
