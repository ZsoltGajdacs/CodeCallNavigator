---
id: TASK-165
title: Own child processes, cancellation and engine resources in Blood
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:28Z'
updated_date: '2026-12-30T12:39:29Z'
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
- [x] #1 Verify resource discovery and checksums from development and relocated packages. Keep platform bindings limited to OS operations. Check pinned Blood process APIs for the required guarantees.
- [x] #2 Exercise drained stdout and stderr, closed stdin for one-shot commands, protocol pipes, deadlines, busy children, disconnect, descendant groups and reaping. Report unverifiable cleanup explicitly.
- [x] #3 Bound concurrent compiler work as the Rust scheduler does. Prove cancellation leaves no owned jobs, partial success or unrelated terminated processes.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Match the Rust serial compiler scheduler and half-CPU tool budgets. Verify pinned process guarantees and resource paths. Add isolated owned-child operations for nonblocking pipes, identity observation, bounded stop and reaping. Keep cancellation, output and protocol policy in Blood. Exercise real busy, detached, disconnected and relocated fixtures through the selector and record parity in doc-37.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Pinned Blood 0.0.25 provides std.sys.spawn_io and linear IoChild with timed reads and own_group. IoChild.abort does not report cleanup failure or provide descendant birth identities. Keep the POSIX adapter until standard APIs can reserve an unreaped leader, observe and verify separately grouped descendants, signal only current identities and report incomplete reap. Replacement must pass EngineProcesses including duplex backpressure, detached and hostile workers, timeout, cancellation, EOF and unrelated PID survival. ResourceDiscovery covers lock and patch trust, relocated binaries and manifest verification. A process that creates a new session and loses its parent before any observation can evade ancestry sampling, as in the Rust reference. The adapter does not provide kernel containment. Build-time pins must be supplied by the CLI launcher. Test and inventory integration in progress.

First full Mac selector from 5485bb4 passed the five new integration cases and stopped in Rust flow comparison desktop acceptance at the fresh post-cancellation lookup. Rune Latest.is_pending becomes false when an answer settles, before Workspace.poll publishes it. The driver now waits for the Loading phase to end as well as an idle worker and then checks exactly the same committed binding, endpoints and digests. The driver retains its overall timeout and reports terminal phase on failure. No runtime change to the Rust app.

Final Apple Silicon verification from 5485bb4 passed 7/7 development stages and 66/66 final stages including both comparison themes, all five new cases, native acceptance, performance and cleanup. cleanup 10.3s, compilation 561.6s, other 232.3s, setup 14.1s, tests 1276.3s. Linux process behavior was not run on this Mac.

Blood 0.0.26 substitution review (TASK-221)

Keep process supervision until the standard process API can demonstrate cancellation, process-group cleanup, descendant tracking and bounded pipe drainage under the existing failure probes.

Blood 0.0.28 substitution review (TASK-223)

Recheck std.sys.spawn_io pipe changes against blocked writes, saturated stderr, cancellation and ownership of detached descendants. Keep group cleanup and identity tracking until the same failure probes pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Blood-owned compiler jobs, cancellation, verified descendant cleanup and analyzer resource checks. The OS adapter and replacement criteria are documented in doc-37. Corrected the Rust acceptance driver to wait for publication before checking the binding. All Mac selector stages passed.
<!-- SECTION:FINAL_SUMMARY:END -->
