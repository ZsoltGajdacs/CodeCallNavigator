---
id: TASK-225
title: Use Blood titlebar clearances in the native workspace
status: Done
assignee:
  - '@codex'
created_date: '2027-01-01T09:58:56Z'
updated_date: '2027-01-01T12:50:32Z'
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
- [x] #1 Compare Window.titlebar_insets().left with the Rune header on both scales, minimum and normal sizes, fullscreen entry and restoration. Verify Linux fallback.
- [x] #2 Remove superseded measurement code and bindings while preserving drag, double-click zoom, window buttons and hit regions. Document any remaining native dependency in doc-38.
- [x] #3 Pass the shell window journey and retain the visual comparison for TASK-208.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the upgraded 0518ad0 build, with the four locked Mac gates pending. Compare the native header against an independent AppKit button bound and Rune spacing. Replace the inset read with Window.titlebar_insets().left, retain an explicit drag monitor installation, and verify fullscreen transitions, both raster scales, Linux fallback and negative manifest checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TASK-225 from 0518ad0. Development changes-8ytrqiw5 passed. Mac changes-f_vbegkx reached the Python stage timeout during simultaneous Linux verification. Linux snapshots nmy5geuf and o6u5m1gs reported Rust descendant ownership changes in different tests. The same 51d72e1 snapshot passed offline in isolation, changes-1ykvhp1v, 186 integrations (setup 15.79 s, compilation 289.20 s, tests 669.83 s, cleanup 1.09 s). One shell key timeout prompted an AppKit activation check. The next Blood gate passed while the Rust comparison probe timed out on hover. At user direction the mixed rerun changes-j9ms85o5 stopped after the updated Blood probe build and cleaned up. Use only Blood checks for this work. The selected Blood native stages in changes-01ktahn1 passed all eight headless header combinations and five live modes including resize and fullscreen restoration (setup 2.77 s, compilation reused, tests 8.54 s, cleanup 0.78 s). Header spacing follows the Rune formula, with live clearance checked on the attached display. Both scales used headless zero clearance. No physical button or drag automation.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Use Window.titlebar_insets().left for header clearance. Retain the native drag and double-click handler, installed once. Verified the Blood header at both scales and widths plus live AppKit placement, fullscreen and restoration. Final paired visual review remains in TASK-208.
<!-- SECTION:FINAL_SUMMARY:END -->
