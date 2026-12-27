---
id: TASK-162
title: Implement atomic graph storage, cache isolation and recovery
status: To Do
assignee: []
created_date: '2026-12-27T19:02:29Z'
updated_date: '2026-12-27T19:22:43Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-161
  - TASK-156
references:
  - crates/codecallnavigator-core/src/artifact/publish.rs
  - crates/codecallnavigator-core/src/store.rs
  - crates/codecallnavigator-core/src/boundary/cache.rs
  - docs/standalone-engine.md
ordinal: 182000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep canonical history separate from disposable SQLite stores and inference reuse.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify per-project locks, atomic publication, active readers, previous generation protection, deduplication and 2 GiB evictable history rules. Cancellation, crashes and concurrent writes retain the last good generation.
- [ ] #2 Exercise SQLite schema compatibility, transactions, cache keys, sidecars and safe clear-cache against copied stores. Reject unsafe paths. Clearing never removes canonical graphs, navigation or build outputs.
- [ ] #3 Demonstrate lazy flow loading and explicit release. Compare pinned native SQLite options with the real schema and recovery cases before adopting a replacement.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
