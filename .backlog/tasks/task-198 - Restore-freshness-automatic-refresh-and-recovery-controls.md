---
id: TASK-198
title: Restore freshness, automatic refresh and recovery controls
status: To Do
assignee: []
created_date: '2026-12-27T19:06:15Z'
updated_date: '2026-12-30T12:39:31Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-197
references:
  - src/view/automatic_refresh.rs
  - src/view/freshness_diagnostics.rs
  - src/view/activity_details.rs
  - docs/graph-freshness.md
ordinal: 218000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the user in control of saved changes and analysis authorization.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match all validity indicators separately from session progress. Exercise details, copy, retry verification, reload saved graph, opt-in before and after generation, cancel attempt and disable.
- [ ] #2 Verify a real saved edit, build failure, recovery, changed target selection and generation replacement. Ensure no automatic analysis without the reference opt-in.
- [ ] #3 Compare banners, details, action availability and text overflow in both themes with long paths and narrow layouts.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Use native confirmation only for explicit refresh decisions. A stale alert completion must never restart work on a different project. Check disabled automatic refresh and recovery after cancellation.
<!-- SECTION:NOTES:END -->
