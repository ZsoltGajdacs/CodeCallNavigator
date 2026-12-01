---
id: TASK-129
title: Make Boundaries Auto require corroborated architecture evidence
status: Done
assignee:
  - '@codex'
created_date: '2026-11-27T11:13:00Z'
updated_date: '2026-12-01T07:17:19Z'
labels: []
dependencies:
  - TASK-128
type: enhancement
ordinal: 151000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Require connected compiler-backed evidence and explain conservative fallback.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Auto selects only a corroborated style with coverage, no confirmed violations and no credible rival.
- [x] #2 All six styles have explicit evidence requirements and structural qualifications.
- [x] #3 Java, C# and TypeScript persist compiler evidence with legacy artifact compatibility.
- [x] #4 CLI and desktop explain selection and fallback with real acceptance coverage.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extract declaration and package ownership while preserving behavior.
2. Add compiler facts and structured style evaluations.
3. Implement conservative selection and display.
4. Verify core, compiler, CLI and desktop acceptance and review Code Health.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Extracted declaration resolution and package ownership into shared evidence modules. Auto now uses connected operation evidence, scoped contradictions and entry coverage, with style-owned definitions and an additive CLI assessment consumed by desktop. Compiled the Java and CallAtlas resources and extended compiler-backed acceptance cases in Java, C# and TypeScript. Initial development runs caught incomplete compiler API wiring and a closed-module fixture with an undeclared API; corrected both. Development run changes-g_o0h124 passed, including all eleven style tests. Full selector run changes-4xsoyrun started outside the macOS sandbox after preflight passed.

Full verification changes-xfml8kv5 passed 86 stages. The unit architecture corpus, Java JAX-RS fixture, C# cold and warm fixture, retained TypeScript fixture, CLI-backed Boundaries journey, CallAtlas graph parity and declaration capability, package signature, bundled-engine checks, native refresh and C# desktop checks passed. Native Flow Comparison timed out at FlowFirst(Depth(SecondHopSource)), matching the pre-existing TASK-128 timeout. Its later acceptance stages, performance checks and selector CodeScene stage did not run. Per-file CodeScene reviews were performed separately. Setup 10.4s, compilation 352.2s, tests 1304.0s, cleanup 51.8s. Keep In Progress pending required final verification.

The native Compare probe now checks the active After-side preview of the comparison fixture helper for the saved Unchanged.cs expression-body excerpt, whose exact content is => 61. Development run changes-q9yzc9wg and per-file Code Health passed. At the user’s request, full run changes-1eqjtqmm was terminated during C# flow ingestion after 86 stages passed. Cleanup passed. The updated native Compare gate and later checks did not run, so the timeout fix has not been confirmed in a native run. The user explicitly requested closing the task and committing with that verification pending.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered corroborated Boundaries Auto in 92aace3 with compiler-backed Java, C#, TypeScript, and CLI-backed desktop acceptance. Corrected the native Compare excerpt expectation. The user accepted closure after stopping the full rerun before native Compare, later acceptance, performance, and selector Code Health.
<!-- SECTION:FINAL_SUMMARY:END -->
