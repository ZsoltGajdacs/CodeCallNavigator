---
id: TASK-162
title: Implement atomic graph storage, cache isolation and recovery
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:29Z'
updated_date: '2026-12-30T12:39:29Z'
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
documentation:
  - doc-37
ordinal: 182000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep canonical history separate from disposable SQLite stores and inference reuse.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Verify per-project locks, atomic publication, active readers, previous generation protection, deduplication and 2 GiB evictable history rules. Cancellation, crashes and concurrent writes retain the last good generation.
- [x] #2 Exercise SQLite schema compatibility, transactions, cache keys, sidecars and safe clear-cache against copied stores. Reject unsafe paths. Clearing never removes canonical graphs, navigation or build outputs.
- [x] #3 Demonstrate lazy flow loading and explicit release. Compare pinned native SQLite options with the real schema and recovery cases before adopting a replacement.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Prepare an isolated implementation on the verified TASK-161 snapshot. Keep catalog identities, retention and invalidation semantics in core. Put file locks, strict filesystem guards and the pinned SQLite service in engine. Exercise real temporary libraries including Rust-read and Rust-write compatibility, transaction rollback, deduplication, eviction, retained readers, lazy flow release, cache isolation and cancellation. Integrate and verify independently after prerequisites land.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 929a232. Development passed. Mac full headless setup 8.4s, compilation 559.7s, tests 815s, cleanup 49.8s, other 467.3s. Linux setup 6s, compilation 50.7s, tests 68.3s and cleanup 0.3s. Three desktop checks deferred to TASK-151 and TASK-216. Match native compilation deployment target to the Blood linker during TASK-164.

Blood 0.0.26 substitution review (TASK-221)

Evaluate the pinned first-party bsqlite and sql.sqlite against native SQLite using disposable copies. Verify schema compatibility, foreign keys, busy locks, concurrent WAL readers, crash recovery, interruption and disk usage. Retain the current adapter until StorageParity and Rust interoperability pass.

Blood 0.0.28 substitution review (TASK-223)

bsqlite now offers OpenBytes, export_bytes and improved FTS5 token lookup. Its documented prefix= exclusion still conflicts with unicode61 prefix indexes 2, 3 and 4. Keep SQLite until the existing schema, locks, recovery and both readers pass unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added atomic graph library publication, revision retention, protected readers, SQLite generations and isolated inference caches. Verified recovery and two-way interoperability using temporary stores on both platforms.
<!-- SECTION:FINAL_SUMMARY:END -->
