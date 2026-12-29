---
id: TASK-176
title: Restore continuous observation, verification and automatic refresh
status: To Do
assignee: []
created_date: '2026-12-27T19:04:46Z'
updated_date: '2026-12-29T10:03:38Z'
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
- [ ] #1 Match verify, watch, observe, freshness and initial analysis sessions, bounded reasons, polling policy, generation changes and opt-in target binding.
- [ ] #2 Exercise saved edits during work, burst coalescing, reused preparation, invalid builds, retry on a new edit, cancel attempt, disable session and client disconnect. Preserve last-good results.
- [ ] #3 Compare cold and warm detection, edit-to-ready latency and idle resource use. Denied inputs, unsupported legacy policy and missing mappings never report a match.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate pkg/watch for native change notifications with FSEvents and inotify. Coalesce bursts, handle overflow, replacement and missed events, and retain fingerprint verification and polling recovery. Compare idle CPU and refresh latency before adoption.
<!-- SECTION:NOTES:END -->
