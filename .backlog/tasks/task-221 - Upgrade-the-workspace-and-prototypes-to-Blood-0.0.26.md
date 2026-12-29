---
id: TASK-221
title: Upgrade the workspace and prototypes to Blood 0.0.26
status: Done
assignee:
  - '@codex'
created_date: '2026-12-29T10:01:21Z'
updated_date: '2026-12-29T11:48:48Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies: []
ordinal: 240000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Upgrade before resuming the engine phase and preserve the paused implementation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pin the toolchain, first-party dependencies, Linux bootstrap, verification workspaces and prototype builds to 0.0.26.
- [x] #2 Run the selector and record platform coverage, compiler identity and rollback instructions.
- [x] #3 Repeat the TASK-220 benchmark and update existing tasks with substitution checks.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Keep 0.0.25 installed for rollback. Update version and integrity pins, regenerate locks with the new compiler and isolate each compiler database. Run development and final verification, compare 100 paired edits, and record adoption criteria in the relevant tasks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated the five-package workspace, differential harness, three prototype manifests, dependency locks and Linux installers. The active Apple Silicon SDK is 0.0.26 with store 33f2e756. See doc-38 for hashes and rollback to the retained SDK at revision 3a495ad. The compiler requires a service-using executable to be a root. Stage the CLI separately from the dependent probe until one workspace can build both entries with identical service boundaries. The selector checks both cold and warm builds and runs the CLI and transport tests.

Reviewed 24 existing tasks against current packages. The reviews are evaluation notes, with ownership, dependencies and status unchanged. TASK-220 contains the repeated 206-build results and methodology. Native prototype smoke and Metal bridge qualification remain with TASK-218.

Tested the working tree above 3a495ad with the pending TASK-169 changes, including 643232f as the macOS selector base. Linux ARM64 cloud-unit and offline cloud passed in a disposable copy using Docker --init to reap orphaned workers. All 13 stages passed with 16 unit and 93 integration cases. Compilation took 110.025 s, setup 9.671 s, tests 66.796 s and cleanup 0.657 s. No x86_64 runtime check. The initial macOS final run passed 81 of 84 stages. A locked desktop prevented C# desktop, saved comparison and flow expansion acceptance.

Final macOS verification after the CI correction used the working tree above 3a495ad with --base 643232f. Development passed 7/7 stages. The final selector passed 81/84 including 271 Blood core tests, 374 Python integration cases, packaging, performance and cleanup. Compilation took 582.950 s, setup 13.823 s, test execution 1054.241 s, cleanup 48.713 s and other stages 188.618 s. No stage failed. The locked Mac again deferred C# desktop, saved flow comparison and flow expansion acceptance. Keep TASK-221 in progress pending an unlocked final selector run with the same base.

The user waived the three deferred macOS desktop checks for this upgrade only. The waiver supersedes the earlier instruction to hold TASK-221 open. These checks remain enabled for subsequent verification.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Upgraded the workspace, prototypes and verification environment to Blood 0.0.26. Recorded replacement checks on 24 tasks and the repeated build benchmark in TASK-220. Linux ARM64 passed 13/13 stages. macOS passed 81/84 with no failures. The user waived the unrun C# desktop, saved flow comparison and flow expansion checks for this task while the Mac was locked.
<!-- SECTION:FINAL_SUMMARY:END -->
