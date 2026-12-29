---
id: TASK-177
title: Restore local Git snapshots, preparation and retention
status: To Do
assignee: []
created_date: '2026-12-27T19:04:48Z'
updated_date: '2026-12-29T10:03:51Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-175
  - TASK-167
references:
  - crates/codecallnavigator-engine/src/entrypoints/snapshots
  - crates/codecallnavigator-engine/src/entrypoints/snapshot_worktree.rs
  - crates/codecallnavigator-engine/src/entrypoints/snapshot_retention.rs
  - docs/standalone-engine.md
ordinal: 197000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep revision analysis separate from read-only comparison and protect the user's working checkout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify local ref resolution, variants, build selection, linked roots, snapshot-status, prepare-snapshot, detached worktrees and dependency reuse across checkouts.
- [ ] #2 Test dirty worktrees, missing commits, unsupported lockfiles, changed inputs, cancellation, concurrent readers, retention and owned temporary worktree removal. Preserve user changes and live graph state.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate pkg/git for local refs, objects, history and status alongside the Git CLI. Compare packed objects, dirty and linked worktrees, detached heads and missing commits. Keep unsupported checkout operations with Git and preserve repository ownership.
<!-- SECTION:NOTES:END -->
