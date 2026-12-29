---
id: TASK-186
title: Restore projects, sessions and the derived presentation cache
status: To Do
assignee: []
created_date: '2026-12-27T19:05:05Z'
updated_date: '2026-12-29T10:03:51Z'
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
- [ ] #1 Open copied Rust workspaces including recents, pinned generations, root mappings, build selection, pane settings, legacy filters and invalid navigation. Recover independent settings without losing valid graph addressing.
- [ ] #2 Prove serialized retention and latest-pending behavior, marker matching, restart, migration, disk failure and safe rejection of unknown formats. Rebuild derived data through CLI rather than treating it as canonical.
- [ ] #3 Demonstrate independent Blood data locations, opt-in import from copies and reversible return to Rust with unchanged originals.
- [ ] #4 Drive save and restore through desktop actions alone. Verify ui receives restored values and never opens a store or chooses a migration.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare pkg/cache with the existing generation-aware presentation cache for byte limits, eviction, stale-result rejection and project isolation. Keep all generation and invalidation policy in desktop.
<!-- SECTION:NOTES:END -->
