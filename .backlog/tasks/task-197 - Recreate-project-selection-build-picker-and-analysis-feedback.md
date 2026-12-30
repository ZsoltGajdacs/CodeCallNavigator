---
id: TASK-197
title: Recreate project selection, build picker and analysis feedback
status: To Do
assignee: []
created_date: '2026-12-27T19:06:13Z'
updated_date: '2026-12-30T12:39:31Z'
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
- [ ] #1 Exercise folder chooser and Cmd-O, recent projects, retained build selections, scrollable popovers, linked roots, Cargo options, confirmation, progress, cancel and retry with real builds.
- [ ] #2 Match activity details, counts, legend, stage metrics, diagnostics and cache clearing. Show busy and failed states without displacing the last successful graph.
- [ ] #3 Compare representative startup, picker, running, no-build, failure, cancellation and completion frames at reference sizes in both appearances.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Try ui.desktop file dialogs for project selection. Check cancellation, Unicode paths, focus restoration and error handling. Keep discovery and selection policy in desktop.

Blood 0.0.28 substitution review (TASK-223)

Evaluate native alert sheets for destructive cache confirmation and build failures. Bind the AlertId to the current project request, reject late results and test Escape and keyboard confirmation. Keep ordinary progress feedback in the window.
<!-- SECTION:NOTES:END -->
