---
id: TASK-152
title: Integrate Blood differential verification with the selector
status: To Do
assignee: []
created_date: '2026-12-27T19:02:18Z'
updated_date: '2026-12-28T04:54:10Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-217
references:
  - tools/verification/change-rules.json
  - tools/verification/test-inventory.json
  - verify-changes.sh
documentation:
  - doc-39
ordinal: 172000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Protect semantic equivalence continuously while allowing a faster isolated development loop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Map Blood paths and inventory to component, category and requirements. Verify development unit selection, final consumer selection, full fallback, generated plan equivalence, cleanup and cancellation.
- [ ] #2 Compare real Rust and Blood outputs on synthetic fixtures, normalizing only documented volatility. Demonstrate detection of changed certainty, dropped links, ordering and failure behavior with deliberate mutations.
- [ ] #3 Report setup, compilation, tests and cleanup separately. Keep logs, screenshots and private runs ignored. Establish comparable cold and warm timings and verify unsupported CodeScene coverage is reported.
- [ ] #4 Select desktop logic tests without a window or GPU. Propagate core changes to engine, desktop and affected UI checks. Verify UI-only edits select presentation coverage and package boundary checks.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Continue from the five packages at bf1f5b8. Extend the Linux image for real Rust reference comparisons and register portable checks. Native acceptance remains a qualification dependency on TASK-164.
<!-- SECTION:NOTES:END -->
