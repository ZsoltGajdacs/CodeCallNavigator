---
id: TASK-199
title: Qualify a replaceable native graph renderer
status: To Do
assignee: []
created_date: '2026-12-27T19:06:17Z'
updated_date: '2026-12-27T19:23:28Z'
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
- [ ] #1 Compare current Blood standard drawing and batched mesh APIs against the same dense and saved visual fixtures. Choose the simplest path meeting geometry, text, quality and frame requirements. Keep custom Metal behind a drawing-only interface when necessary.
- [ ] #2 Match z-order, antialiasing, caps, clipping, alpha, gradients where present, curved routes, glyph scaling, arrowheads, dashed semantics and visible instances. Prove no dropped primitives or per-card render targets.
- [ ] #3 Verify resize, backing-scale changes, font cache invalidation, resource disposal and repeated graph changes. Record the test and threshold for retiring custom drawing and platform bindings.
- [ ] #4 Draw prepared visible geometry and retain only presentation resources keyed by desktop revisions. No engine requests, semantic filtering, routing or independent hit testing in the renderer.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
