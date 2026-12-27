---
id: TASK-213
title: Define typed desktop actions and prepared views for the UI
status: To Do
assignee: []
created_date: '2026-12-27T19:22:53Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-183
references:
  - src/app.rs
  - src/workspace.rs
  - src/presentation.rs
  - src/graph_interaction.rs
ordinal: 233000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Put the public contract in desktop. Use small domain operations and a thin effect coordinator. Keep raw CLI payloads, native events and mutable state private to their owners.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Drive project, navigation, graph, source, flow and comparison examples with typed actions. Expose read-only view data, available commands, progress and recoverable errors without toolkit or core imports in consumers.
- [ ] #2 Specify snapshot ownership across paint, cancellation and generation replacement. Demonstrate that retired data stays valid through an outstanding read and is released afterwards.
- [ ] #3 Accept logical viewport, time, scale and measured text as values. Return semantic roles and geometry. Test matching hit results at two scales without fonts, widgets or a GPU.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
