---
id: TASK-223
title: Upgrade to Blood 0.0.28 before native UI work
status: Done
assignee:
  - codex
created_date: '2026-12-30T12:30:15Z'
updated_date: '2026-12-30T13:56:29Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-194
ordinal: 242000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Adopt the two SDK releases while preserving the headless qualification baseline.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pin and verify the compiler, packages, three prototype manifests and Linux bootstrap.
- [x] #2 Repeat the paired 100-edit benchmark and record the results in TASK-220.
- [x] #3 Update affected Backlog tasks and replacement guidance with adoption criteria, risks and platform evidence.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Keep 0.0.26 for rollback. Verify official archives, refresh locks and bootstrap pins, run the paired core benchmark in isolation, check prototype builds and run development and final selectors from 5a53714 on macOS and Linux. Record release-specific opportunities before TASK-195.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Base develop 5a537147c487d67db8d54332f0ab90e843de264150e203b3f452813afd904bf3. Linux arm64, offline Docker snapshot f4bba0ab716148c2e73fd95c9c514cfd4ad8c37a3c0ace409d572990dc4898ac, all executable changes included. Layered the verified installer and packages on the TASK-194 image. Cloud-unit 4/4 passed (setup 3.81 s, tests 24.84 s, cleanup 0.12 s). Cloud 16/16 passed (setup 35.15 s, compilation 410.82 s, tests 877.86 s, cleanup 1.98 s), including 185 integration tests. No Linux x86_64 runtime run. Mac development 7/7 passed (setup 4.46 s, compile 260.27 s, tests 93.44 s, cleanup 3.79 s). See TASK-218 for Metal smoke evidence and TASK-220 for the paired builds.

Final macOS 27.2.1 arm64 selector from 5a53714 with the same executable tree as f4bba0ab passed 69/69 stages including packaging, native desktop journeys, performance and cleanup. Setup 30.09 s, compilation 1355.30 s, tests 2506.69 s, cleanup 71.62 s, other checks 227.85 s. No deferred stages. Only Backlog records changed after verification.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pinned Blood 0.0.28 and its matching standard store and package sources across the five-package workspace and three experiments. Verified the installer on Linux arm64 and the native prototypes on macOS. Repeated TASK-220 and recorded substitution criteria on 40 existing tasks. TASK-195 now depends on this upgrade. No UI implementation changes.
<!-- SECTION:FINAL_SUMMARY:END -->
