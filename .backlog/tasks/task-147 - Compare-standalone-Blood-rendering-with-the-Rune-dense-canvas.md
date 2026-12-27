---
id: TASK-147
title: Compare standalone Blood rendering with the Rune dense canvas
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T18:25:52Z'
updated_date: '2026-12-27T18:30:20Z'
labels: []
dependencies: []
ordinal: 167000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Evaluate a potential desktop migration using the existing synthetic pan workload in an isolated prototype.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Blood is installed and the prototype renders 300 cards and 6000 edges.
- [x] #2 Compare GPU-complete timings at both scales with Rune and document differences.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Inspect the fixture and retained Rune measurements, implement an isolated Blood renderer, validate pixel output and measure synchronized frames.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Installed Blood 0.0.25 and built a separate BloodCanvas prototype. Blood prepares clipped cubic routes, dashes, arrow and card instances. An Objective-C host submits one Metal draw with cached card textures. Five runs on Apple M4 Pro with 10 warmups and 30 measured synchronous frames per scale gave median-of-run p95 of 1.361 ms at 1x and 1.689 ms at 2x. Historical Rune gpu-final p95 was 11.448 and 14.255 ms. Mean segments 56771 versus 56768. This compares a specialized canvas with the whole Rune UI, without proving a language speedup. Inspected output and checked final frame counts. Blood check, test and lint passed. The repository selector stopped at prerequisites including unavailable Rust tools, so no fresh Rune timing was obtained.
<!-- SECTION:FINAL_SUMMARY:END -->
