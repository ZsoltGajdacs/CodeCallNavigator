---
id: TASK-224
title: Upgrade the five packages and prototypes to Blood 0.0.30
status: Done
assignee:
  - '@codex'
created_date: '2027-01-01T09:58:44Z'
updated_date: '2027-01-01T12:50:32Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-223
references:
  - blood/workspace.blood
  - tools/verification/blood_boundaries.py
  - tools/verification/blood_build.py
  - https://github.com/anomalyco/blood/releases/tag/v0.0.30
ordinal: 243000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The local SDK is ahead of the repository pin. Align the workspace, three experiments, bootstrap, verification and distribution while keeping the five-package boundaries and the working Rust reference. See doc-38 for isolated migration findings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pin 0.0.30 with verified macOS and Linux archives, enforce compatible Clang versions on ARM64 and refresh first-party locks and notices. Verify all resolved Blood packages, including transitive and test dependencies, come from approved Anomaly sources.
- [x] #2 Migrate YAML parsing and supported Ffi.links declarations together with the manifest checker, negative dependency tests and packaging helpers. Preserve per-platform grants and symbols.
- [x] #3 Check all five entry points and prove independent production builds. Retain the desktop command as a separate root where required. Remove redundant workspace staging only with equivalent isolation and verification.
- [x] #4 Run the final selector from the pre-upgrade revision and the Linux handoff checks. Record package, native and rollback evidence in docs 37 and 38. Leave TASK-220 closed.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Start at 635feba. Recheck release hashes and Clang floors. Refresh first-party locks, YAML and Ffi.links in the product and experiments, update enforcement and verify negative fixtures. Keep separate command roots per the reproduced desktop service wiring error. Use the deterministic selector on macOS and Linux, record rollback and handoff evidence, and leave TASK-220 closed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TASK-224 from 635feba on macOS arm64 verified all three release archive hashes, 18 product dependencies and ten per UI prototype. Updated Ffi.links, YAML, lock checks, notice provenance and Clang floors. The new toolchain test failed before the helper was implemented. Development changes-ufma3i02 passed 7/7. A nested Linux clone triggered the ownership guard in changes-o0ciob1d. Moved the finished clone outside the scan without weakening cleanup. Offline Linux arm64 snapshot b41dfcb passed cloud-unit changes-jrk9pf_0 and cloud changes-azu8ysce (16 stages, 186 integration cases, setup 23.14 s, compile 266.13 s, tests 632.64 s, cleanup 1.08 s). Mac changes-pl__70os passed 71 stages, including independent builds, package consumers and 468 Python integrations (setup 19.00 s, compile 668.60 s, tests 1909.97 s, cleanup 50.07 s, other 179.72 s). Four desktop gates deferred on lock. Retain the desktop command root and the existing prototype smoke work in TASK-218.

The user narrowed remaining verification to Blood. The updated 0.0.30 Blood window gate passed in changes-01ktahn1. Rust application desktop gates are outside the remaining scope.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pinned Blood 0.0.30 and first-party locks, refreshed tooling and SDK notices, migrated native linking and YAML parsing. All five product builds, Linux handoff and Blood window journeys passed. See docs 37–39 for the scoped results and rollback.
<!-- SECTION:FINAL_SUMMARY:END -->
