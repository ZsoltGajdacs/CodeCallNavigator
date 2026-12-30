---
id: TASK-152
title: Integrate Blood differential verification with the selector
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:18Z'
updated_date: '2026-12-30T12:39:28Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-217
references:
  - tools/verification/change-rules.json
  - tools/verification/test-inventory.json
  - verify-changes.sh
documentation:
  - doc-39
  - doc-37
ordinal: 172000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Protect semantic equivalence continuously while allowing a faster isolated development loop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Map Blood paths and inventory to component, category and requirements. Verify development unit selection, final consumer selection, full fallback, generated plan equivalence, cleanup and cancellation.
- [x] #2 Compare real Rust and Blood outputs on synthetic fixtures, normalizing only documented volatility. Demonstrate detection of changed certainty, dropped links, ordering and failure behavior with deliberate mutations.
- [x] #3 Report setup, compilation, tests and cleanup separately. Keep logs, screenshots and private runs ignored. Establish comparable cold and warm timings and verify unsupported CodeScene coverage is reported.
- [x] #4 Select desktop logic tests without a window or GPU. Propagate core changes to engine, desktop and affected UI checks. Verify UI-only edits select presentation coverage and package boundary checks.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Exercise real Rust GraphIndex incident edges against a Blood core operation on shared synthetic valid and invalid inputs. Compare exact ordered records and failure status with deliberate mutations. Register headless desktop behavior, selection, cancellation and cleanup checks. Capture cold/warm timing and tool coverage. Verify Mac and Linux from 649bb7d and record parity in doc-37.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Continue from the five packages at bf1f5b8. Extend the Linux image for real Rust reference comparisons and register portable checks. Native acceptance remains a qualification dependency on TASK-164.

Mutation checks rejected the initial status-only comparator in four output cases. Added exact byte and exit comparison, Rust graph and model propagation, explicit unsupported Blood reporting, isolated cold and warm compiles and a real timeout cleanup probe. First Linux run built Rust offline but Blood rejected its checkout-local cache. Moved stores into the owned category temporary directory.

Windowed run reached stage 55 and timed out during resize. Temporary float rule removed. Per user instruction continue headlessly, never launch window stages, and report them as deferred. Preserve selector coverage and cleanup for all other stages.

From 649bb7d the final ARM64 Linux offline run passed all 11 stages and the macOS --headless selector passed 75 of 78 with no failures. Incomplete exit 3 accurately preserves the three deferred window gates for C# desktop, saved flow comparison and expansion on TASK-151/216. Setup 14.668s, compilation 741.410s, tests 1354.519s, cleanup 52.818s, other 300.114s. Independent review, mutation checks, timeout reclamation, selector equivalence and CodeScene passed for supported sources. Blood unsupported. See doc-37 for the paired case and cold/warm measurements.

Blood 0.0.28 substitution review (TASK-223)

Give each selector workspace a new compiler store after cache format 43 to 47. Verify package receipts before offline builds. A read-only store alone permits archive downloads. Keep network isolation in Linux CI.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built a real GraphIndex differential fixture and headless selector with explicit window deferral, isolated compilation, dependency selection and negative checks. Exact ordered edges and exit behavior match on Linux and macOS. Broader semantics belong to TASK-153/154.
<!-- SECTION:FINAL_SUMMARY:END -->
