---
id: TASK-213
title: Define typed desktop actions and prepared views for the UI
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:22:53Z'
updated_date: '2026-12-29T21:08:41Z'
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
- [x] #1 Drive project, navigation, graph, source, flow and comparison examples with typed actions. Expose read-only view data, available commands, progress and recoverable errors without toolkit or core imports in consumers.
- [x] #2 Specify snapshot ownership across paint, cancellation and generation replacement. Demonstrate that retired data stays valid through an outstanding read and is released afterwards.
- [x] #3 Accept logical viewport, time, scale and measured text as values. Return semantic roles and geometry. Test matching hit results at two scales without fonts, widgets or a GPU.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Define a typed action reducer and private workspace state for selection, project open, source, flow and comparison, with explicit work tickets for effect completion and cancellation. Publish immutable Shared view snapshots with command eligibility, recoverable failure and progress. Drive the real UI package consumer and headless tests with supplied text metrics, logical bounds, time and physical scale. Verify ownership through replacement and final release and reject stale actions. Follow with the private CLI client in TASK-184.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
macOS ARM64 development and all ten final stages passed from f7a5ab7. Eight Blood tests plus frozen cold and warm UI consumer checks. See doc-37.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added typed workspace actions, revision-checked dispatch, progress and retry, shared immutable paint snapshots and measured logical geometry. The UI consumer exercises the public boundary without host services.
<!-- SECTION:FINAL_SUMMARY:END -->
