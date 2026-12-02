---
id: TASK-142
title: Fix Rust trait implementation IDs in CodeCallNavigator
status: Done
assignee:
  - '@codex'
created_date: '2026-12-02T11:48:36Z'
updated_date: '2026-12-02T12:55:59Z'
labels: []
dependencies: []
type: bug
ordinal: 163000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Rust worker flattened generic trait implementations to a qualified trait name and receiver, so several valid conversion methods in one module shared a graph ID and publication failed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Distinct generic trait impls for the same receiver yield distinct Rust graph IDs and retain their own flows.
- [x] #2 Rust IDs remain stable across trivia edits and feature analyses, and impls without explicit trait arguments retain their previous key.
- [x] #3 Reanalysis of the original workspace publishes all four conversion methods.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Complete the deterministic final verification plan.
- [x] #2 Review the changed Rust sources with CodeScene.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a public CLI regression to the existing Cargo fixture.
2. Separate display container and implementation key, and normalize trait arguments alongside the receiver syntax.
3. Run selected verification and CodeScene, then reanalyze the original workspace.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified the original workspace compiles with locked offline Cargo and reproduced the duplicate-ID failure with both the original workspace and a public synthetic fixture. Implemented the named container result and shared token normalization. Independent review found no actionable issues. Both changed Rust files scored 10.0 in CodeScene after extracting the CLI test assertion helper.

The first final run caught an argument borrow mismatch in the new integration test. Fixed it, then passed development verification, final cargo check, Clippy, and the CLI Rust regression. A byte-for-byte scratch copy of the original workspace passed locked offline Cargo check. The rebuilt worker and a CLI publication/query with an explicit sysroot mapping produced 923 nodes, 3,776 edges, and four distinct conversion IDs. Plain CLI publication separately fails because 38 clone nodes are attributed to Rust standard-library files outside the declared roots.

Deterministic final verification at target/verification/task-142-final-retry/summary.json passed 45 of 48 stages, including Rust unit and CLI integration, packaging, installed CLI, MCP, cleanup and CodeScene. The selector reported the macOS desktop was locked and did not run native C# desktop, Flow Comparison and Flow Expansion. Final DoD remains open. Timings in seconds: setup 17.453, compilation 424.183, test execution 779.484, cleanup 50.325, other 200.227.

The user explicitly requested closure and commit after being informed that three native desktop checks did not run. Closure accepts that verification exception. The deterministic final verification item remains unchecked to preserve the actual result.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Rust extractor includes explicit trait arguments in implementation IDs and shares token normalization with the receiver. Unit and CLI regression coverage verifies distinct methods, stable IDs across feature snapshots, and correct flows. The original workspace published all four conversions with a sysroot mapping. Plain publication still encounters a separate standard-library source attribution issue. Final verification passed 45 of 48 stages. The three native checks were skipped on a locked desktop and accepted for closure.
<!-- SECTION:FINAL_SUMMARY:END -->
