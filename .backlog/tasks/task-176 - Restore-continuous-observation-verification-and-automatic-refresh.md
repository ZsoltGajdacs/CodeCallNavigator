---
id: TASK-176
title: Restore continuous observation, verification and automatic refresh
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:46Z'
updated_date: '2026-12-30T12:39:29Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-175
  - TASK-167
references:
  - crates/codecallnavigator-engine/src/entrypoints/observer.rs
  - crates/codecallnavigator-engine/src/entrypoints/refresh_coordinator.rs
  - docs/graph-freshness.md
ordinal: 196000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One engine state machine must distinguish saved-input validity from active work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match verify, watch, observe, freshness and initial analysis sessions, bounded reasons, polling policy, generation changes and opt-in target binding.
- [x] #2 Exercise saved edits during work, burst coalescing, reused preparation, invalid builds, retry on a new edit, cancel attempt, disable session and client disconnect. Preserve last-good results.
- [x] #3 Compare cold and warm detection, edit-to-ready latency and idle resource use. Denied inputs, unsupported legacy policy and missing mappings never report a match.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build verification and full observation projections on the recorded-input policies. Add recursive verified polling, binding checks, coalescing, backoff and cancellation across watch and automatic observation. Retain proven preparation in the session, protect generation changes and separate Java extraction outputs. Pair real CLI streams and saved-edit recovery with Rust and measure detection, edit-to-ready latency and idle cost. Keep polling authoritative until a native watcher passes the same tests. Commit after TASK-175.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate pkg/watch for native change notifications with FSEvents and inotify. Coalesce bursts, handle overflow, replacement and missed events, and retain fingerprint verification and polling recovery. Compare idle CPU and refresh latency before adoption.

Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on 6937420 passed Mac development. Linux verification from 70f5275 included preceding changes. Setup 15.627 s, compilation 227.846 s, execution 733.82 s, cleanup 1.189 s. Linux ARM64 passed 14/14 stages including 126 integrations. Native verification remains open for the cumulative macOS selector from 643232f. Mac development setup 3.953 s, compilation 101.731 s, execution 38.017 s and cleanup 2.099 s.

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.

Blood 0.0.28 substitution review (TASK-223)

Compare pkg/watch against nested edits, renames, ignored paths, symlink boundaries and reconciliation after missed events. Observation must preserve the saved-generation checks and opt-in behavior.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Restored automatic refresh, observation and saved verification. Doc-37 records the parity results and remaining implementation tradeoffs. All deferred desktop checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
