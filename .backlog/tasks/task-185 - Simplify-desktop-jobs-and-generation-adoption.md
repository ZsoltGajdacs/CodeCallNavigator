---
id: TASK-185
title: Simplify desktop jobs and generation adoption
status: To Do
assignee: []
created_date: '2026-12-27T19:05:03Z'
updated_date: '2026-12-27T19:23:26Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-184
references:
  - src/jobs
  - src/background_work.rs
  - src/graph_install.rs
  - src/generation_reload.rs
ordinal: 205000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Centralize validation of project context, epoch and request identity before installing completed results.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Keep I/O, analysis, indexing, layout and persistence outside frame handlers. Test cancellation, project switch, superseded refresh, shutdown and reordered completions.
- [ ] #2 One atomic adoption path handles open, reload and successful analysis. Retain the last usable workspace on failure and reconcile known navigation identities only for compatible projects.
- [ ] #3 Exercise rapid project swaps and concurrent analysis, preview and layout on real processes. No obsolete job can move the camera or mutate saved addressing.
- [ ] #4 Exercise pure transitions with explicit inputs. Let desktop schedule effects and publish complete views. No callback may retain a widget or mutate a frame under presentation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
