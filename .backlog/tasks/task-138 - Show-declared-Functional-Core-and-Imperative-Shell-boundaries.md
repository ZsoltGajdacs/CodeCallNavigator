---
id: TASK-138
title: Show declared Functional Core and Imperative Shell boundaries
status: In Progress
assignee:
  - '@codex'
created_date: '2026-11-30T21:18:11Z'
updated_date: '2026-12-01T05:55:32Z'
labels: []
dependencies: []
type: feature
ordinal: 160000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a generation-owned declared-role style and a dedicated desktop template.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Saved declarations drive explicit style across desktop, CLI, and MCP.
- [x] #2 Overview preserves routing, selection, trace, filters, and camera behavior.
- [ ] #3 Verification and Code Health pass.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Factor report assembly and fixed-template routing.
2. Capture and validate declarations with the analysis generation.
3. Connect explicit CLI, MCP, and desktop support.
4. Exercise deterministic and native verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented generation-owned manifest capture, shared evaluation, explicit CLI and MCP support, and a dedicated shell/core desktop template. Added unit and real desktop/MCP coverage. Fixed initial inventory and Rust signature issues during development verification. Full verification will run with TASK-139 because the C# patch selects the complete matrix.

Full run changes-my7u4omc passed automated declared-role, generation persistence, MCP, and desktop layout tests. Three live-window gates were deferred on a locked desktop. Its saved profiling copy had a Vertical Slice view with no renderable relationships under the benchmark fixture. Retrying full verification with Project view in an isolated copy of the same saved graph.

The user stopped automated verification and will verify manually. Earlier runs passed the feature-specific compiler, CLI, MCP, and desktop Runtime checks. The full retry passed the live C# and Flow Comparison gates, then timed out in light-theme Flow Expansion before performance and the final CodeScene stage. Offscreen captures prompted a Fit adjustment to reserve the measured style-panel inset for the new template. CodeScene reviewed the adjustment, and its isolated development run was interrupted before tests at the user’s request. Verification evidence is under target/verification/changes-ju_jnomz.
<!-- SECTION:NOTES:END -->
