---
id: TASK-143
title: Show where TypeScript analysis failed
status: Done
assignee:
  - '@codex'
created_date: '2026-12-02T13:33:16Z'
updated_date: '2026-12-02T14:57:21Z'
labels: []
dependencies:
  - TASK-89
type: bug
ordinal: 164000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Expose compiler diagnostics with source locations and distinguish project, engine, desktop and connection failures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 TypeScript diagnostics report compiler, counts and copyable locations across manual and automatic analysis.
- [x] #2 Engine, desktop and connection failures have separate attribution, with compatibility for existing consumers.
- [x] #3 Real compiler and desktop recovery checks preserve previous publications and retry behavior.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Refactor TypeScript diagnostics into a typed adapter failure. 2. Carry bounded details through the shared engine classifier and compatible transports. 3. Normalize desktop feedback and verify the assembled paths.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Confirmed compiler rejects the same diagnostic locations and codes outside analysis. Implemented the typed worker error, negotiated failure metadata, and unified desktop feedback. Extended real compiler, mixed-build recovery, prior-generation retention and process fault checks. Corrected clipboard ownership conversion found in the initial development build.

Verification evidence spans unchanged source. Run changes-mzlc6ahk passed 82 stages, including every build, runtime, native and performance stage. Its shell-default CodeScene executable omitted a score. The configured CodeScene executable passed 29 source reviews and the safeguard in changes-mzlc6ahk/codescene-configured-client.json. Run changes-ezulul9d passed the TypeScript and desktop regression tests again before the native flow-expansion light-theme capture timed out. The focused retry recorded both theme captures as passing and cleared their query processes. A later native inactivity check proved the standalone fixture idle and cleanup reclaimed it. Suite timing for the first final run was 18 seconds setup, 9m11s compilation, 18m33s testing and 51 seconds cleanup.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Analysis details identifies project TypeScript rejections, known engine faults, desktop-client failures and connection failures. TypeScript details include compiler version, counts and copyable source locations. Real compiler and desktop tests verified matching manual and automatic diagnostics, retention of the previous graph and explicit Java-only recovery. All required checks have passing evidence across the verification runs and focused retries.
<!-- SECTION:FINAL_SUMMARY:END -->
