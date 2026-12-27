---
id: TASK-193
title: Implement saved-revision comparison workspace state
status: To Do
assignee: []
created_date: '2026-12-27T19:05:18Z'
updated_date: '2026-12-27T19:23:27Z'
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
- [ ] #1 Verify snapshot lookup, variants, preparation, Worktree refresh, changed-file and class mapping, missing graphs, retained Git diffs, source pairs and manual counterparts.
- [ ] #2 Compare class and function navigation, paired depth, independent cameras, call following and history. Reordered or cancelled results cannot mix generations or overwrite newer pane state.
- [ ] #3 Use isolated real Git histories with renames, additions, deletion, unsupported flow and a failed snapshot that preserves the last view.
- [ ] #4 Publish a consistent paired view including missing-side states, diff spans, enabled commands and pane geometry. Desktop owns pairing and synchronized navigation.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
