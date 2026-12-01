---
id: TASK-137
title: Fix the native Flow Comparison cancellation race
status: Done
assignee:
  - '@codex'
created_date: '2026-11-30T15:20:45Z'
updated_date: '2026-11-30T16:31:15Z'
labels: []
dependencies: []
type: bug
ordinal: 159000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Concurrent base-commit readers can overwrite the held Git proof during the native cancellation journey. The repeated failure has blocked later verification stages, including in TASK-136 and TASK-133.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The native probe arms only after comparison work drains and cancels a pending Before snapshot lookup while preserving the prior comparison binding.
- [x] #2 A second matching Git invocation cannot replace the observed process proof, and the fixture reports the collision with both process identities.
- [x] #3 The native cancellation and fresh lookup checks pass in both themes under the final selector.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add regressions for outstanding work and competing exact Git calls.
2. Harden probe sequencing and immutable gate proof, preserving process cleanup and the private protocol.
3. Review Code Health and run deterministic development and final verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Reproduced the original error with two actual bundled-engine query sessions. The second process replaced the proof, and the uncancelled read returned git_timeout at 30 seconds. Added independently classified Rust and Python integration regressions.
The first final selector passed 48 stages and timed out in the dark native call-hover preview before the first external request. Query cleanup passed. A complete unchanged retry passed all 54 stages, including both new regressions, native Compare dark and light, Flow Expansion and CodeScene. In each theme the held and observed proofs match, no collision was recorded, and query cleanup cleared.
Evidence: target/verification/task-137-final/summary.json and target/verification/task-137-final-retry/summary.json. Retry seconds: setup 19.435, compilation 421.184, tests 1343.045, cleanup 57.841, other 219.574.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The native probe waits for Compare work to drain before arming the Git gate and reports cleanup after the original held process is reaped. The first proof is immutable, and a competing Git invocation leaves separate diagnostics. Both native themes confirmed cancellation, preservation of the comparison, and a successful fresh lookup. All 54 stages and CodeScene passed on the final retry.
<!-- SECTION:FINAL_SUMMARY:END -->
