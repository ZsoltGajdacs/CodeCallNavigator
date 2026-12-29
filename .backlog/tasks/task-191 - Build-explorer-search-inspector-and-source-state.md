---
id: TASK-191
title: Build explorer, search, inspector and source state
status: To Do
assignee: []
created_date: '2026-12-27T19:05:14Z'
updated_date: '2026-12-29T10:03:52Z'
labels:
  - blood
  - 04-desktop
milestone: m-1
dependencies:
  - TASK-185
references:
  - src/explorer
  - src/search.rs
  - src/inspector.rs
  - src/source_popup
  - src/source_view.rs
ordinal: 211000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Maintain one source and symbol context across live browsing and immutable historical views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Verify paged complete-index search, hidden results, class and file focus, lazy directory loading, retry, symlink leaves, reveal and reciprocal graph selection.
- [ ] #2 Compare inspector facts, parallel relationships, source origin, exact byte and line mapping, syntax spans, copy ranges and missing locations. Live preview cannot replace analyzed flow source.
- [ ] #3 Exercise cancellation, hover supersession, stale requests, preview close, same-name symbols and linked roots with real CLI responses.
- [ ] #4 Publish styled span roles, selection ranges, copy content and available actions. Keep platform clipboard operations and final colors in ui.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare pkg/fuzzy against Rust symbol and project search using Unicode, ties, exact matches and large result sets. Require the same stable ranking and measure latency. Keep ranking decisions in desktop.
<!-- SECTION:NOTES:END -->
