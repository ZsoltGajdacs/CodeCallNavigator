---
id: TASK-225
title: Use Blood titlebar clearances in the native workspace
status: To Do
assignee: []
created_date: '2027-01-01T09:58:56Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-224
  - TASK-196
references:
  - blood/ui/appearance.m
  - blood/ui/shell_window.blood
  - tools/verification/ui_shell_probe.blood
ordinal: 244000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The same AppKit helper measures the traffic lights and installs the drag monitor. Blood 0.0.30 can report clearances. Preserve the independent window behavior while removing duplicate measurement.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare Window.titlebar_insets().left with the Rune header on both scales, minimum and normal sizes, fullscreen entry and restoration. Verify Linux fallback.
- [ ] #2 Remove superseded measurement code and bindings while preserving drag, double-click zoom, window buttons and hit regions. Document any remaining native dependency in doc-38.
- [ ] #3 Pass the shell window journey and retain the visual comparison for TASK-208.
<!-- AC:END -->
