---
id: TASK-202
title: Match Files, complete search and relationship inspection
status: To Do
assignee: []
created_date: '2026-12-27T19:06:22Z'
updated_date: '2026-12-30T12:39:31Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-201
references:
  - src/view/explorer.rs
  - src/view/search_modal.rs
  - src/search_shortcut.rs
  - src/inspector.rs
  - src/ui_tests/project_explorer.rs
ordinal: 222000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace prototype dialog and truncated inspection with the full graph and keyboard workflows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify hidden files, lazy directories, symlink leaves, retry, file reveal across builds and reciprocal highlight without stealing focus. Match sidebar expansion and scrolling.
- [ ] #2 Match double Shift within 400 ms, Cmd or Ctrl-F, query retention, categories, complete search, paging, arrows, Enter, Escape, filtered hits and returning from flows.
- [ ] #3 Inspect exact signatures, source locations, counts, certainty, evidence, parallel calls and disabled actions. Verify all rows remain reachable without the prototype cap.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate Scene.scroll_range_of and shift_list for long virtualized result lists. Check selection and viewport stability during filtering, keyboard movement, resizing and incremental refresh.

Blood 0.0.28 substitution review (TASK-223)

Compare ui.doc word boundaries, selection, grapheme limits and undo/redo with Rust search behavior. Verify Unicode punctuation, keyboard selection, Escape, IME and list scrolling. Recheck upstream fixes for field selection after the next stable release.
<!-- SECTION:NOTES:END -->
