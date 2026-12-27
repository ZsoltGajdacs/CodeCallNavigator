---
id: TASK-165
title: Own child processes, cancellation and engine resources in Blood
status: To Do
assignee: []
created_date: '2026-12-27T19:04:28Z'
updated_date: '2026-12-27T19:22:44Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-164
references:
  - crates/codecallnavigator-engine/src/analyzers/process
  - crates/codecallnavigator-core/src/process_ownership
  - tools/bootstrap.py
  - analyzers.lock.json
ordinal: 185000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One owner must manage compiler and session process trees independently of the desktop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify resource discovery and checksums from development and relocated packages. Keep platform bindings limited to OS operations. Check pinned Blood process APIs for the required guarantees.
- [ ] #2 Exercise drained stdout and stderr, closed stdin for one-shot commands, protocol pipes, deadlines, busy children, disconnect, descendant groups and reaping. Report unverifiable cleanup explicitly.
- [ ] #3 Bound concurrent compiler work as the Rust scheduler does. Prove cancellation leaves no owned jobs, partial success or unrelated terminated processes.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
