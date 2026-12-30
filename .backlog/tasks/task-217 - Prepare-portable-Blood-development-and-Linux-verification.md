---
id: TASK-217
title: Prepare portable Blood development and Linux verification
status: Done
assignee:
  - '@codex'
created_date: '2026-12-28T04:48:44Z'
updated_date: '2026-12-30T12:39:32Z'
labels:
  - blood
  - cloud
milestone: m-1
dependencies: []
documentation:
  - doc-39
ordinal: 237000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Enable development on Linux without a logged-in Mac and preserve the native gates.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Preserve sanitized sources of all three prototypes.
- [x] #2 Run deterministic headless checks in a clean Linux environment and distinguish deferred checks.
- [x] #3 Document setup and continuation in project instructions and Backlog.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Audit prototype inputs, pin Linux SDK checksums, project the selector onto Blood checks in Linux, validate in clean Docker, document deferred macOS requirements and publish develop.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Offline Linux ARM64 passed 8 unit cases and 5 frozen builds. Setup 6.132s, tests including compilation 6.673s, cleanup 0.116s. x86_64 emulation rejected the SDK CPU ISA. Development passed. Mac final against bf1f5b8 passed 68 of 72 stages including performance and cleanup. Setup 17.129s, compilation 585.527s, tests 999.745s, cleanup 48.829s and other 189.183s. Three desktop checks deferred on locked Mac. CodeScene returned no score for script-only reports and the direct safeguard flagged the fixed seven-argument Metal callback.

Blood 0.0.28 substitution review (TASK-223)

Use the new Linux ARM64 and x86_64 archive hashes, a fresh SDK directory and isolated compiler stores. Verify the refreshed lock and receipts before offline execution. Read-only compiler stores alone do not ensure offline FFI archive resolution.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added three source prototypes, Linux SDK setup, ARM64 CI, deterministic cloud phases and the handoff in doc-39. Resume at TASK-152. Native and prototype quality follow-ups remain open.
<!-- SECTION:FINAL_SUMMARY:END -->
