---
id: TASK-231
title: Run Blood UI journeys headlessly and isolate AppKit acceptance
status: Done
assignee:
  - '@codex'
created_date: '2027-01-02T08:10:19Z'
updated_date: '2027-01-02T08:19:17Z'
labels:
  - blood
  - verification
dependencies: []
ordinal: 250000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Run project, lookup, entries and shell behavior on headless surfaces by default on locked macOS.
- [x] #2 Reserve native platform checks for desktop-only and document headless-first test ownership.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Separate native host assertions from reusable Blood window event journeys. 2. Run offscreen captures and journeys in default verification and reserve AppKit for desktop-only. 3. Update testing guidance and prove both plans and locked desktop behavior.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Replayed mounted controls via the Blood 0.0.30 headless host queue. Split search and inspection AX publication from the input journey. Kept native transitions and platform dialogs separately. Review restored the post-transition canvas geometry assertion. The locked Mac ran 47 stages with zero deferred in changes-83m4551d. Compilation 16.353 s, setup 4.863 s, tests 82.837 s, cleanup 2.066 s, other 1.376 s. The separate desktop-only plan selected just AppKit and reported locked status 3 in changes-axdat_pq. Interactive AppKit runtime remains unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Default verification passes on a locked Mac with 60 cases, 12 offscreen capture configurations and four input journeys. Window ownership, appearance, menus, accessibility bridges, resize, full screen and dialogs are opt-in. Updated root, Blood, UI and tooling guidance.
<!-- SECTION:FINAL_SUMMARY:END -->
