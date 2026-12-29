---
id: TASK-222
title: Retry windowed acceptance through --desktop-only
status: Done
assignee:
  - codex
created_date: '2026-12-29T17:36:10Z'
updated_date: '2026-12-29T17:46:17Z'
labels: []
dependencies: []
ordinal: 241000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Run only the inventory gates that require an unlocked desktop against an existing packaged app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Support planning and running on a clean checkout with explicit partial scope and normal cleanup.
- [x] #2 Reject conflicting modes and preserve locked-session deferral.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use inventory desktop metadata, reuse the acceptance runner, cover selection in existing tooling tests and document the retry.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
macOS ARM64 tooling passed all 16 stages including 105 unit and 275 integration tests. Setup 8.685 s, compilation 0 s, execution 195.603 s, cleanup 1.227 s, other 0.394 s. The actual --desktop-only --run passed all six stages against the existing packaged app. Setup 3.729 s, compilation 0 s, windowed tests 204.614 s and cleanup 1.212 s. Selection contained exactly three gates. Locked desktop deferral uses the existing runner and requires_desktop metadata.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added --desktop-only planning, preflight and execution against the existing app. The report marks partial verification and the CLI rejects conflicting modes. AGENTS.md documents the revision requirement.
<!-- SECTION:FINAL_SUMMARY:END -->
