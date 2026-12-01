---
id: TASK-122
title: Share Project filters with Entry Points and Boundaries
status: Done
assignee:
  - '@codex'
created_date: '2026-11-26T16:56:00Z'
updated_date: '2026-12-01T05:43:36Z'
labels: []
dependencies: []
type: enhancement
ordinal: 131000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Entry Points exposed the shared Filters menu while its query discarded every choice except Calls. Boundaries lacked the menu, even though its displayed links can be filtered independently of region detection. Use the existing graph evidence so saved projects can show relationships such as Maven acceptance project's Reactor step references.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Entry Points honors the shared graph filter.
- [x] #2 Boundaries filters display links without changing region membership, depth, or legacy CLI behavior.
- [ ] #3 Verify saved Maven acceptance project V2 steps and run the required quality checks.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Honor shared Entry Points filters.
2. Separate Boundary discovery from display links and forward the filter through desktop jobs.
3. Verify contracts, Maven fixture behavior, and Code Health.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
User approved Project filter parity and display-only Boundary filtering. Reproduced missing V2 links using the saved Maven acceptance project graph.

Implemented the shared core filter and separate production-discovery and display paths for Boundaries. Independent review caught a stale class-index iteration and prompted a version-2 wire round-trip regression check.

The development selector passed. CodeScene MCP scored all 24 touched Rust files 10.0 after splitting page and test responsibilities. The initial final run failed preflight on a mismatched TypeScript package. A matching TypeScript 6.0.3 installation passed retry preflight.

Verified the saved Maven fixture generation with the rebuilt release CLI and an isolated native desktop. All five V2 step links appeared with Function references enabled. The checkbox setting carried into Boundaries, and CLI checks preserved all 29 region memberships at depths All, 1, and 4. The CLI-backed desktop integration test passed with Boundary filtering checked across Overview, Listing, and focus. Evidence is in target/verification/filters-final-122-retry/Maven acceptance project-filter-queries.json and target/verification/filters-native-122-refined/.

The final selector passed 63 of 76 stages, including units, integration, signed packaging, and native C# desktop acceptance. Native Compare timed out in FlowFirst(Depth(SecondHopSource)), matching the baseline blocker recorded in TASK-112. The runner left 12 stages unrun, including performance and its CodeScene stage. Separate MCP Code Health reviews passed. Timing was 353.1 s compilation, 17.2 s setup, 1126.3 s test execution, and 55.0 s cleanup. See target/verification/filters-final-122-retry/summary.json and the native Compare dark report. Keep the final verification criterion open.

The user manually verified the feature and requested closure and a local commit with the recorded automated verification limitation. The combined final verification criterion stays unchecked because the runner stopped before completing all selected stages. The staged CodeScene safeguard passed for all 24 eligible source files.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Project, Entry Points, and Boundaries now share the graph filter. Entry Points follows selected relationships. Boundaries applies the filter to display links while production calls still determine membership and depth. The user verified the feature manually, and the saved Maven acceptance project V2 checks and pre-commit CodeScene safeguard passed. The final selector passed 63 stages before the known native Compare depth-two source-preview timeout. Twelve stages remained pending at user-approved closure.
<!-- SECTION:FINAL_SUMMARY:END -->
