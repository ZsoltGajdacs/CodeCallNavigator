---
id: TASK-203
title: Match source preview, pinning and text interaction
status: To Do
assignee: []
created_date: '2026-12-27T19:06:24Z'
updated_date: '2026-12-30T12:39:31Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-202
references:
  - src/source_popup
  - src/source_view.rs
  - src/source/syntax.rs
  - src/ui_tests/source_popup.rs
ordinal: 223000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the distinct live preview experience and source fidelity.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match the 400 ms hover, pointer transfer, filtered group file list, open and Back, pin, resize, two-axis scrolling, line highlight, selection, copy, close and Escape.
- [ ] #2 Verify syntax, Unicode, tabs, CRLF, long lines, unavailable lines and files, 16 MiB limit, stale source and superseded requests. Keep live content visibly distinguishable from analyzed snapshots.
- [ ] #3 Compare popup size, placement near each edge, z-order, persisted session geometry, view-change dismissal and focus behavior.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Evaluate tree_sitter for incremental source highlighting only. Compare UTF-8 byte ranges, stale edits, grammar availability and licensing. Compiler-backed symbol and call evidence remain authoritative.

Blood 0.0.28 substitution review (TASK-223)

Test native two-axis scrolling, tabs, CRLF and grapheme selection against the source fixtures. Evaluate tree_sitter ABI 13 grammars with byte-accurate spans and licensing. Standard syntax still lacks dedicated Java and C# modes. Preserve TSX masking and compiler authority.
<!-- SECTION:NOTES:END -->
