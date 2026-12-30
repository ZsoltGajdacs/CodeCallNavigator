---
id: TASK-199
title: Qualify a replaceable native graph renderer
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:17Z'
updated_date: '2026-12-30T20:12:16Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-195
references:
  - src/view/graph_canvas.rs
  - src/edges
  - src/canvas_fixture.rs
  - src/ui_tests/canvas_gpu_performance.rs
  - patches/README.md
ordinal: 219000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Match current rendering quality first. Use the prior Metal prototype only to inform measurements and integration choices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare current Blood standard drawing and batched mesh APIs against the same dense and saved visual fixtures. Choose the simplest path meeting geometry, text, quality and frame requirements. Keep custom Metal behind a drawing-only interface when necessary.
- [x] #2 Match z-order, antialiasing, caps, clipping, alpha, gradients where present, curved routes, glyph scaling, arrowheads, dashed semantics and visible instances. Prove no dropped primitives or per-card render targets.
- [x] #3 Verify resize, backing-scale changes, font cache invalidation, resource disposal and repeated graph changes. Record the test and threshold for retiring custom drawing and platform bindings.
- [x] #4 Draw prepared visible geometry and retain only presentation resources keyed by desktop revisions. No engine requests, semantic filtering, routing or independent hit testing in the renderer.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Use desktop-prepared strokes, arrows, animated cards and labels. Keep offsets, clipping and paint order explicit. Do not duplicate routing or semantic decisions.
2. Compare standard analytic strokes in bounded chunks and a triangle mesh with the same cards and text. Count emitted primitives and drops and test resource changes. Qualify custom Metal only if necessary.
3. Exercise dense and copied saved scenes at 1x and 2x in the release profiling group. Compare GPU-complete frame times and captures with Rune, test scale and scene changes, and record tradeoffs and removal conditions in the parity inventory.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare standard ui and gpu drawing against the existing Metal post-pass. Evaluate objc for remaining platform glue and shader tools for shader preparation. Keep the renderer replaceable and use identical prepared geometry for the 300-card, 6000-edge scene.

Blood 0.0.28 substitution review (TASK-223)

Compare standard UI, batched GPU drawing and the Metal post-pass on identical prepared scenes. Inspect glyph overflow and retry behavior, TextRun and IconRun point sizes, overlay order, clipping, resource release and 1x/2x output. The image slot increase to 1024 does not prove dense graph throughput.

TASK-195 is complete. TASK-196 was awaiting windowed acceptance when this independent branch of the dependency graph started. Isolated renderer qualification used the same executable tree as the pending shell. The performance selector copies the saved profile and sends the settled Rune layout and camera over stdin. No project paths, native captures or labels are checked in. Compare 40 frames, 10 warmups and 30 GPU-complete samples. Rune measures the window with controls, Blood measures the graph only. Do not interpret these as displayed FPS or an application speedup.

Early standard and mesh replay (0o7r4z1n) passed but ellipsized all small titles. Measured two-line wrapping and local clips lowered the dense 1x mean absolute RGB channel difference against the Rune crop from 6.63 to 3.25, including Rune controls. Metal draws clipped round strokes and arrowheads behind the SDK cards through a transparent destination. Native changes-z9_5jxn2 passed all 9 focused stages including three backends, both scales, the empty/replacement cycle, font rebind, resize, exact encoding checks and trace guards. A diagnostic replay (ituluz2g) rounded only the input control points at screen scale to Rune f32 precision. It matched Rune at 56,768 mean segments at both scales, explaining the difference from 56,816 with the existing f64 desktop. Removed the experimental rounding. Keep full precision and require all three Blood paths to submit identical primitive totals. Final timings pending.

Linux arm64 from 11f6c605 on matching staged snapshot 3f2c61f1 passed cloud-unit 4/4 (wgqgkdv5, setup 3.09 s, tests 19.06 s, cleanup 0.07 s) and cloud 16/16 (qwgc7e3o, setup 20.50 s, compilation 325.06 s, tests 720.94 s, cleanup 1.86 s). All 28 UI unit cases and 185 integration cases passed. Linux verifies the portable layer, not native drawing.

macOS arm64 changes-1l8lchb8 from 11f6c605 tested a653e00e in an isolated checkout with identical executable content to the staged change from d85525e. 73 stages passed. Four native gates deferred while locked. Setup 15.27 s, compile 936.80 s, tests 2419.64 s, cleanup 51.76 s, other checks 193.08 s. Prior 297ds9eb stopped on a Rust framework test cleanup signal error. No matching group remained and the complete rerun passed that test unchanged. See doc-37 for the full median and p95 table. Dense Metal median/p95 4.48/4.80 ms at 1× and 4.98/6.40 ms at 2×. Retain the custom pass for the dense scene and the standard fallback. See doc-38 for removal criteria. Desktop retry pending.

Desktop-only changes-dwk9jrrg passed all 7 stages against the unchanged isolated build after unlock. Setup 5.44 s, test 230.75 s, cleanup 1.61 s. Previous e7js34j5 passed C# and exited 46 on restoring the native window size after full screen. Repeated the entire desktop plan unchanged. No pending checks for this task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Qualified standard, mesh and Metal rendering for dense-canvas and saved-canvas. Kept desktop geometry and shared cards. Retained Metal for dense frames with a standard drawing fallback. Documented frame scopes, visual differences, the precision check and replacement criteria in doc-37 and doc-38. TASK-215 covers consumer substitution and TASK-200 mounts the scene in the shell.
<!-- SECTION:FINAL_SUMMARY:END -->
