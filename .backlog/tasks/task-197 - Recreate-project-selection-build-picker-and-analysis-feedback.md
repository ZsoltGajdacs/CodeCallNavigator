---
id: TASK-197
title: Recreate project selection, build picker and analysis feedback
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:13Z'
updated_date: '2026-12-30T21:16:33Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-196
references:
  - src/view/project_picker.rs
  - src/view/build_picker.rs
  - src/view/activity.rs
  - src/view/analysis_failure.rs
ordinal: 217000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make first launch, rescan, analysis and failure recovery match the Rust workflow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exercise folder chooser and Cmd-O, recent projects, retained build selections, scrollable popovers, linked roots, Cargo options, confirmation, progress, cancel and retry with real builds.
- [x] #2 Match activity details, counts, legend, stage metrics, diagnostics and cache clearing. Show busy and failed states without displacing the last successful graph.
- [x] #3 Compare representative startup, picker, running, no-build, failure, cancellation and completion frames at reference sizes in both appearances.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep file chooser effects in UI. Model folder switching, saved open and rediscovery, recents and rescan ownership in desktop. Distinguish a real folder switch from failure on an existing graph.
2. Add editable confirmation draft with stable ordering, linked roots, Cargo validation and reversible cancel. Drive real builds and typed failure recovery from desktop and preserve the published graph through busy states.
3. Recreate Rune project and build popovers, commands, focus, scroll, activity details, stage metrics and actionable failures with prepared data. Evaluate the SDK folder picker and native sheets.
4. Verify startup, success, failure, cancellation, retry, no builds and persistence on real fixtures. Compare paired light and dark captures, document substitutions and verify with the selector on Mac and Linux from the base covering this work.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Try ui.desktop file dialogs for project selection. Check cancellation, Unicode paths, focus restoration and error handling. Keep discovery and selection policy in desktop.

Blood 0.0.28 substitution review (TASK-223)

Evaluate native alert sheets for destructive cache confirmation and build failures. Bind the AlertId to the current project request, reject late results and test Escape and keyboard confirmation. Keep ordinary progress feedback in the window.

Linux arm64 verified snapshot ecc00b25 against bbf8f0e2, the staged renderer tree. Cloud-unit nh4_kagm passed 4/4 (setup 3.35 s, test 26.46 s, cleanup 0.09 s). Cloud rwphc4td passed 16/16 (setup 30.80 s, compilation 410.70 s, tests 736.90 s, cleanup 1.69 s), including 185 integration cases. Real isolated libraries for each engine exercised Unicode aliases and linked roots, restart and saved reopen, cache removal, cancel after compiler progress, nested TypeScript failure, retry with one target and preservation of the prior graph. The SDK package and receipts came from the pinned cache. Native probe edits since that snapshot are Mac-only. Native completion pending.

Mac arm64 from d85525e through snapshot 4327af15 including TASK-199. Focused changes-dp816j9f passed 16 stages (setup 9.66 s, compilation 151.96 s, test 66.40 s, cleanup 3.48 s, other 0.02 s). Paired captures exposed offsets in popup, empty builds and activity. Corrected positions meet half-physical-pixel checks. Both picker entry points opened the real panel and cancellation returned focus. Automated approval timed out. Tested successful dispatch separately with the Unicode path and actual engines. Native cache sheet cancellation and keyboard confirmation passed. Full changes-7271c8g_ passed 76/80 stages including 467 Python integrations (setup 17.87 s, compilation 752.73 s, tests 2133.95 s, cleanup 71.00 s, other 239.12 s). Four desktop gates deferred on lock. See docs 37 and 38 for paired cases and dialog behavior.

The unchanged app passed all four deferred native checks on unlock. Desktop-only changes-jbemeew7 passed 7/7 stages, setup 4.40 s, tests 205.95 s, cleanup 1.37 s. No outstanding selector checks.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Recreated project and build selection, linked roots and Cargo drafts, progress, details and recovery. Both engine journeys, paired light and dark states and all required Mac and Linux checks passed. Cache removal adds native confirmation. Real folder dialog cancellation and successful Unicode folder dispatch were exercised separately. Verify positive chooser handoff in TASK-208. See docs 37 and 38.
<!-- SECTION:FINAL_SUMMARY:END -->
