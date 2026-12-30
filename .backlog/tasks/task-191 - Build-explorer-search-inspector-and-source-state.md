---
id: TASK-191
title: Build explorer, search, inspector and source state
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:05:14Z'
updated_date: '2026-12-30T12:39:30Z'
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
- [x] #1 Verify paged complete-index search, hidden results, class and file focus, lazy directory loading, retry, symlink leaves, reveal and reciprocal graph selection.
- [x] #2 Compare inspector facts, parallel relationships, source origin, exact byte and line mapping, syntax spans, copy ranges and missing locations. Live preview cannot replace analyzed flow source.
- [x] #3 Exercise cancellation, hover supersession, stale requests, preview close, same-name symbols and linked roots with real CLI responses.
- [x] #4 Publish styled span roles, selection ranges, copy content and available actions. Keep platform clipboard operations and final colors in ui.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build typed explorer, search, inspector and source actions on the CLI worker. Retain the authoritative CLI ordering and evaluate SDK fuzzy ranking separately. Verify lazy directory queues, linked roots, complete-index activation, hidden results, evidence, immutable versus live source, byte mapping, styling, cancellation and hover supersession with unit and saved-project integration cases.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Compare pkg/fuzzy against Rust symbol and project search using Unicode, ties, exact matches and large result sets. Require the same stable ranking and measure latency. Keep ranking decisions in desktop.

See doc-37 for the Rust case, test coverage, timing and replacement conditions. The phase-wide macOS run from f7a5ab7 will cover the deferred native gates.

Blood 0.0.28 substitution review (TASK-223)

Keep fuzzy test-only until ranking parity includes escaped spaces, Unicode and repeated ties. Check tree_sitter ABI 13 support against available grammars, byte offsets and incremental edits before replacing Java, C# or TSX handling.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added lazy explorer, complete-index lookup, inspector and source actions with guarded worker delivery. Both CLI sessions passed the saved cases. Retained CLI ordering after SDK comparison. See doc-37.
<!-- SECTION:FINAL_SUMMARY:END -->
