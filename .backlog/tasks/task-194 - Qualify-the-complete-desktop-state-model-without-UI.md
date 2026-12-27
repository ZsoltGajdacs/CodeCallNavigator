---
id: TASK-194
title: Qualify the complete desktop state model without UI
status: To Do
assignee: []
created_date: '2026-12-27T19:05:20Z'
updated_date: '2026-12-27T19:23:28Z'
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
- [ ] #1 Replay the desktop journey inventory through real Blood engine and headless state transitions. Compare navigation, selection, layout facts, project switching, filters, analysis, freshness, source, flow and comparison outcomes.
- [ ] #2 Prove command-line desktop entry points, cache migration, bounded memory, child cleanup and no production fixture fallback. Track time to first useful view and repeated navigation including process costs.
- [ ] #3 Review duplicated decisions, bridge responsibilities and current Blood libraries. Resolve unexplained state or geometry differences before UI implementation.
- [ ] #4 Run a standalone desktop consumer with no graphics libraries or window. Replay typed actions against prepared views, check revision reuse and reader release, and pass the package dependency checks before native UI work.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
