---
id: TASK-228
title: Verify native Blood main graph visuals and interaction against Rust
status: Done
assignee: []
created_date: '2027-01-02T06:31:32Z'
updated_date: '2027-01-02T13:02:17Z'
labels:
  - blood
  - verification
milestone: m-2
dependencies:
  - TASK-227
ordinal: 247000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review the graph subset independently of the complete product review in TASK-208.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare matching light and dark scenes for Project, Files, search, Inspector, Entry Points, invocation and architecture maps. Check labels, connectors, emphasis, clipping and focus.
- [x] #2 Exercise mouse, keyboard and trackpad navigation, drill-down, filtering, pan, zoom, Back and refresh on real analyzer fixtures. Resolve discrepancies or document accepted differences and display limitations.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build the original Rust reference, analyze matching inputs with isolated storage, compare rendered scenes at the same size in both themes and exercise navigation through mounted controls. Record differences and any missing device evidence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The reference ran from its own published SQLite graph and the normal session loader. The offscreen Blood journey ran the production shell loop with the real process client and packaged analyzer. Compared both appearances for grouped and focused Project, Files, search, Inspector, Entry Points, listing and Boundaries. Observed the same nullishPrimary signature, location and logicalNullish caller, project counts, directional connectors, dashed reference links and GET/HEAD /api path. Blood keeps the chosen full cards and evidence panel in Boundaries. Compact Rust tags, fitted scale, initial camera, toolbar spacing, project folder label and Inspector disclosure styling differ. The deferred source, flow and comparison actions are hidden. Reviewed selection, contrast, connector emphasis, focus and clipping. The pane clips a panned graph at its viewport and Fit restores the overview. Verified double Shift, search focus, activation, pointer Back, symbol and Files reveal, group double click, entry drill, listing, style changes, toggle and reset Tests, refresh and restore. Posted host wheel, drag and pinch inputs with the real event handlers, including 100% to 111% to 139% zoom. Checked Command-F focus and Escape. Physical devices were not instrumented. Evidence is local only. The managed fixture did not require a separate project compiler installation.

Final parity audit compared 12 byte-identical TypeScript inputs and independent published graphs. All 59 symbols matched on identity, label, kind, signature, container, source location, language and flags. The multiset of 41 directed links matched on endpoints, kind, certainty, count, provenance and evidence. Entry points, invocation boundaries, architecture file facts and 13 diagnostics matched with project roots and folder aliases normalized. Activated Auto, Call boundaries and all eight named architecture styles in both rendered desktops and both appearances. Confirmed presentation membership under Layered, the single build region, empty inference and missing declaration fallback. Rust compact badges and inline trace affordances differ from expanded Blood cards, which group evidence in Inspector and suppress lone route captions at Fit. User-selected standalone card treatment is preserved. Main graph comparison and packaged session evidence are stored only under ignored verification output.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Compared native 1420×900 light and dark renders of the release Rust desktop and the mounted Blood shell on matching copies of a TypeScript analyzer sample. Each found 59 symbols and 41 links. Matched project expansion, Files double activation, symbol lookup and activation, Inspector caller and callee details, GET/HEAD /api and the connection into callables.ts, boundary ownership and routed links. Widened the connection presentation switch after observing Overview truncation. Differences recorded in notes.
<!-- SECTION:FINAL_SUMMARY:END -->
