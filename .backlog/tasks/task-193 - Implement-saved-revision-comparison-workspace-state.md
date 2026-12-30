---
id: TASK-193
title: Implement saved-revision comparison workspace state
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:18Z'
updated_date: '2026-12-30T12:39:30Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-192
references:
  - src/flow_comparison
  - src/engine_client/flow_comparison
  - docs/function-flowcharts.md
ordinal: 213000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use explicit before and after identities and one publication rule for asynchronous comparison work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Verify snapshot lookup, variants, preparation, Worktree refresh, changed-file and class mapping, missing graphs, retained Git diffs, source pairs and manual counterparts.
- [x] #2 Compare class and function navigation, paired depth, independent cameras, call following and history. Reordered or cancelled results cannot mix generations or overwrite newer pane state.
- [x] #3 Use isolated real Git histories with renames, additions, deletion, unsupported flow and a failed snapshot that preserves the last view.
- [x] #4 Publish a consistent paired view including missing-side states, diff spans, enabled commands and pane geometry. Desktop owns pairing and synchronized navigation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Bind comparison work to project, generation, endpoint variants and independent Git and graph comparison IDs. Prepare changed files, class and function pairs, historical targets, source diffs, depth and navigation with guarded publication. Exercise status, preparation, confirmed Worktree refresh, stale replies and failed recovery against isolated Git histories and both CLIs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Compare pkg/diff CRLF handling and pkg/git worktree resolution against captured Git and analyzed sources. Preserve paired line annotations and missing-source behavior.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added independent Git and graph comparison bindings, snapshot and refresh lifecycle, historical source, paired navigation and guarded publication. Verified the three new real Git journeys with both engines. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
