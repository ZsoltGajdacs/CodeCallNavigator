---
id: TASK-118
title: Add JAX-RS support to Entry Points
status: Done
assignee:
  - '@codex'
created_date: '2026-11-25T21:41:00Z'
updated_date: '2026-12-01T05:44:06Z'
labels: []
dependencies: []
type: feature
ordinal: 127000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Discover compiler-bound javax and jakarta resource contracts for Entry Points. HTTP request inference is out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cross-module resource contracts resolve to concrete implementation methods in Entry Points and search.
- [x] #2 Spring route behavior is preserved and JAX-RS facts stay outside HTTP request matching.
- [x] #3 Unit, Maven, packaged Maven acceptance project and CodeScene verification is recorded.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Share Spring route serialization and compiler annotation helpers.
2. Implement and unit-test JAX-RS route policy and compiler extraction.
3. Publish typed facts and verify the packaged behavior.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Development verification passed. Final selector passed compiler checks, unit tests and Rust integration, including the cross-module JAX-RS saved-generation case and both existing Spring HTTP cases. Independent review identified an unrelated-interface attribution gap, fixed and covered by the real Maven fixture. A signed isolated app assembled from selector-built release binaries published 239 Maven acceptance project entries and verified the exact PUT route, concrete implementation, search result and downstream service edge through its bundled CLI. Evidence: target/verification/changes-k4n0vxlc and target/verification/jax-rs-Maven acceptance project/cli-observations.json. Packaged desktop captures and the remaining full verification stages are in progress.

The signed packaged app passed offscreen Metal overview, Double Shift search and focused graph checks on the real Maven acceptance project copy. Evidence: target/verification/jax-rs-Maven acceptance project/{overview,search,focus-settled}.png. Native window replay was unavailable because macOS was locked. The first full run passed all runtime and performance stages but CodeScene rejected a null score for a body-free Java fixture interface. Added a narrow declaration-only classifier and mock-free unit coverage. The development selector and a real CodeScene rerun over all changed files passed; full final rerun pending at target/verification/changes-jtsciizd.

Final deterministic rerun passed 74 of 77 stages with no failures, including both Maven/Spring integration and package checks, performance, the CodeScene safeguard and verification cleanup. The verifier deferred C# desktop, flow comparison and flow expansion because the macOS console was locked. Independently verified Maven acceptance project overview, search and focus through the signed app using offscreen Metal. All task acceptance criteria have evidence. Keep In Progress while the three native-window gates remain unverified. Final stage timings and outcomes: target/verification/changes-jtsciizd/results.json.

User verified the feature manually and explicitly accepted closing the task. The automated verifier deferred three native-window checks because the macOS console was locked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented compiler-bound JAX-RS entry discovery for javax.ws.rs and jakarta.ws.rs, including cross-module resource interfaces. Mock-free unit tests, Maven integration, packaged Maven acceptance project offscreen acceptance and CodeScene passed. The final verification run recorded 74 passed stages and three deferred native-window gates. The user manually verified the feature and accepted closure.
<!-- SECTION:FINAL_SUMMARY:END -->
