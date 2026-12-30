---
id: TASK-177
title: Restore local Git snapshots, preparation and retention
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:48Z'
updated_date: '2026-12-30T12:39:29Z'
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
- [x] #1 Verify local ref resolution, variants, build selection, linked roots, snapshot-status, prepare-snapshot, detached worktrees and dependency reuse across checkouts.
- [x] #2 Test dirty worktrees, missing commits, unsupported lockfiles, changed inputs, cancellation, concurrent readers, retention and owned temporary worktree removal. Preserve user changes and live graph state.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the shared catalog and immutable artifact format. Resolve local Git revisions and normalized target selections, own detached worktrees with verified cleanup, and support status and preparation via the CLI and protocol. Require compiler input evidence and Git content proofs before retaining a generation. Test dirty, unavailable and changed revisions, variants, concurrency, linked checkouts and cancellation. Commit after TASK-176.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate pkg/git for local refs, objects, history and status alongside the Git CLI. Compare packed objects, dirty and linked worktrees, detached heads and missing commits. Keep unsupported checkout operations with Git and preserve repository ownership.

Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on 32efe1a passed Mac development. Linux verification from 70f5275 included preceding changes. Setup 14.184 s, compilation 234.843 s, execution 678.309 s, cleanup 0.983 s. Linux ARM64 passed 14/14 stages including 130 integrations. Native verification remains open for the cumulative macOS selector from 643232f. Mac development setup 3.791 s, compilation 0 s, execution 10.406 s and cleanup 0.652 s.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.

Blood 0.0.28 substitution review (TASK-223)

Re-evaluate pkg/git nested repository handling and pkg/diff CRLF patches on linked worktrees and dirty snapshots. Preserve captured revision identities, permissions, deletion and cleanup.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented local Git snapshots, worktree preparation and retention. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
