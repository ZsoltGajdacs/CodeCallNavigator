---
id: TASK-209
title: Benchmark real desktop latency, memory and rendering under parity
status: To Do
assignee: []
created_date: '2026-12-27T19:06:34Z'
updated_date: '2026-12-30T12:39:32Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-208
references:
  - src/ui_tests/canvas_gpu_performance.rs
  - src/pan_profile
  - tools/pan_profile.py
  - tools/query_benchmark.py
ordinal: 229000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-147 through TASK-149 exposed differences in workload, process memory and timing boundaries. Measure the complete product on equivalent work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare pinned release builds on the same machine and isolated generation. Match filters, semantic membership, visible nodes, links, zoom, labels, clipping, viewport and scale. Exercise 300 cards and 6000 edges, real saved views and large graph, flow and comparison journeys.
- [ ] #2 Repeat cold and warm runs. Separate load, first usable frame, first query, refocus, search, analysis, refresh, CPU preparation, GPU completion and actual presentation intervals. Use 10 warmups and 30 measured frames for the synchronous comparison and three ten-second native drags.
- [ ] #3 Report median, p95, worst frame, sample losses, desktop and child RSS, concurrent peak, idle retention, repeated switches, cancellation and post-release memory. Reject resized or incomplete runs and resolve unexplained regressions without reducing detail.
- [ ] #4 Report desktop preparation, UI submission and rendering separately. Include snapshot reuse, copied bytes and GPU resource retention. Count the shared desktop and UI process once when totaling memory.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Measure Scene.set_frame_rate and current and peak display Hz on macOS during idle, hover, pan, zoom and layout animation. Compare delivered frame intervals, CPU, GPU and memory at both scales. Verify actual host behavior before adopting adaptive pacing.

Blood 0.0.28 substitution review (TASK-223)

Repeat 300/6000 and saved-graph runs with the same geometry, zoom, scales and input traces. Separate CPU publication, GPU wait and complete frame latency. Record glyph retries, memory and resource counts after replacement.
<!-- SECTION:NOTES:END -->
