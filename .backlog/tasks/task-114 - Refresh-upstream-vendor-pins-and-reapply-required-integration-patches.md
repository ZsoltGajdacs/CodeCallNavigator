---
id: TASK-114
title: Refresh upstream vendor pins and reapply required integration patches
status: Done
assignee:
  - '@codex'
created_date: '2026-11-25T15:02:00Z'
updated_date: '2026-11-25T20:12:00Z'
labels: []
dependencies: []
type: chore
ordinal: 123000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Refresh repository-owned vendor sources and reassess the active integration patches against upstream.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Check public upstream tips and refresh applicable vendor pins.
- [x] #2 Reproduce patched vendor sources from pinned revisions and checksums, retaining only necessary active changes.
- [x] #3 Run the deterministic final verification plan and record its results.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Confirm public vendor tips and exact local patch identities.
2. Port needed Rune integration changes and update vendor/package pins, documenting patch order and upgrade.
3. Refresh compatible workspace and tool dependencies under existing release policies.
4. Check fresh and existing vendor setup and run deterministic development and final verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
User expanded the scope to include a dependency update session. Rune dev has advanced by 928 commits. CallAtlas and java-callgraph2 are already at default-branch heads. Both patched local source trees byte-match their active pins.

Fetched Rune dev 8fa6403a and ported the observer and oriented-segment changes. Upstream supersedes the former Rune platform-warning fixes. Parley and tiny-skia nested patches reproduce published-source overlays exactly. Retained old Rune patches as revision-scoped checkpoints and added guarded bootstrap migration. Updated Graphviz 16.1.2, Gradle 9.9.2, BCEL 6.14.0, workspace Cargo dependencies with a seven-day resolver delay, and compatible Next/React types fixtures. Verified release source and bottle checksums. Byte-for-byte checkout verification and full preflight pass. Development verification underway.

Full verification is running in a matching isolated checkout because the original release directory is in use by a desktop app. Fixed the existing Clippy fixture initializer. The first isolated integration run exposed an obsolete hover assertion after Rune switched to topmost hit delivery. Updated the assertion with a preview identity check. The next run passed the preview test and exposed wheel bubbling from class method lists to canvas zoom. Restored native scroll precedence in the Rune patch and desktop handler. A private Maven fixture changed generated declarations between contexts on the second run after passing the first, so the current run uses a clean clone at the same revision. Source and patch checksums match in both workspaces.

Resumed the deterministic plan by reusing passed results and rerunning only the uncompleted stages plus required setup. The C# flow retry passed. The macOS package, signature, and native provenance for Graphviz 16.1.2 and libtool 2.6.2 passed. Automatic refresh, C# desktop/cleanup/ingestion, installed CLI, agent and MCP journeys, all performance stages, CodeScene, and cleanup passed. Native Compare initially stopped because AeroSpace did not report the owned window. The retry and native expansion were deferred because the macOS desktop is locked. A fresh desktop status probe confirmed LOCKED. Full verification remains incomplete until those two native gates pass. Evidence: target/verification/task-114-workspace/target/verification/{final-package-fix,resume-csharp,resume-compare}.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Refreshed Rune to 8fa6403a, retained and checksum-pinned the required integration changes, and verified bootstrap migration from the previous revision. CallAtlas and java-callgraph2 matched their upstream tips. Updated Cargo dependencies under the seven-day publish-age policy, Gradle, BCEL, Graphviz, and the Next.js fixture dependencies. The resumed automated plan passed compiler and lint checks, unit and integration tests, packaging, performance, CodeScene, and cleanup. The macOS lock deferred the native Compare and flow expansion automation. The user manually verified both scenarios and approved closure.
<!-- SECTION:FINAL_SUMMARY:END -->
