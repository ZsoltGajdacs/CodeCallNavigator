---
id: TASK-148
title: Benchmark interactive Blood UI with an embedded Metal graph
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T18:32:43Z'
updated_date: '2026-12-27T18:38:49Z'
labels: []
dependencies: []
ordinal: 168000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measure native window interaction and integration costs after TASK-147.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A separate Blood UI window supports interactive graph navigation and inspection.
- [x] #2 Measure the dense pan sequence and explain timing boundaries against the prior canvas and Rune.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use Blood UI for the native window and controls, embed the existing Metal draw path, exercise input and capture repeated GPU-complete timings.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built a separate BloodCanvasDesktop project with Blood UI controls, call inspector and custom Metal post-pass. Verified hover, pin, drag and focus with native window events and exercised the zoom handler. Blood checks, lint, both tests and release build passed. Native smoke emitted a window-move warning but passed twice. Five offscreen GPU-complete trials with the dense pan fixture produced median/p95 of 1.251/1.753 ms at 1x and 2.282/2.441 ms at 2x. Canvas-only p95 was 1.361/1.689 ms. Historical Rune p95 was 11.448/14.255 ms. These measurements omit display and input latency and include cached card labels. App complexity differs, so the results do not isolate language performance.
<!-- SECTION:FINAL_SUMMARY:END -->
