---
id: TASK-186
title: Restore projects, sessions and the derived presentation cache
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:05Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-185
references:
  - src/workspace.rs
  - src/project_open.rs
  - src/presentation_cache.rs
  - src/cache_retention.rs
  - src/recent_projects.rs
ordinal: 206000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Separate editable project selection from the loaded graph and keep canonical state out of the desktop store.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Open copied Rust workspaces including recents, pinned generations, root mappings, build selection, pane settings, legacy filters and invalid navigation. Recover independent settings without losing valid graph addressing.
- [x] #2 Prove serialized retention and latest-pending behavior, marker matching, restart, migration, disk failure and safe rejection of unknown formats. Rebuild derived data through CLI rather than treating it as canonical.
- [x] #3 Demonstrate independent Blood data locations, opt-in import from copies and reversible return to Rust with unchanged originals.
- [x] #4 Drive save and restore through desktop actions alone. Verify ui receives restored values and never opens a store or chooses a migration.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Decode copied Rust sessions in independent sections and preserve graph addressing separately from editable project settings. Restore by CLI, serialize saves and derived cache retention with one latest pending request, verify marker reuse, reject unknown storage and publish settings via desktop actions. Test migration, restart, failure, stale results and rollback on isolated copies and compare pkg/cache capabilities.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare pkg/cache with the existing generation-aware presentation cache for byte limits, eviction, stale-result rejection and project isolation. Keep all generation and invalidation policy in desktop.

See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Consider SQLite byte snapshots for disposable workspace copies. Require consistent WAL handling, interrupted restore, stale-read rejection and unchanged on-disk compatibility before switching.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Restored editable project, builds, filters, navigation and pane settings via desktop actions. Isolated Rust import and Blood storage, guarded save ordering and verified restart, failure and cache recovery across both engines. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
