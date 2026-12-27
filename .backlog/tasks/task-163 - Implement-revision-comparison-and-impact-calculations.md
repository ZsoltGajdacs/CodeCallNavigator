---
id: TASK-163
title: Implement revision comparison and impact calculations
status: To Do
assignee: []
created_date: '2026-12-27T19:02:31Z'
updated_date: '2026-12-27T19:22:43Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-161
  - TASK-154
references:
  - crates/codecallnavigator-core/src/artifact/compare.rs
  - crates/codecallnavigator-core/src/artifact/comparison_changes
  - crates/codecallnavigator-core/src/artifact/impact.rs
  - docs/cli-queries.md
ordinal: 183000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Provide one comparison model for machine consumers and paired views.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare exact changes in methods, relationships, classes, files, source and flows with verified revision and snapshot identities. Preserve absent sides, ambiguous attribution, rename and manual counterpart behavior.
- [ ] #2 Verify caller impact, changed-source attribution, diff ordering, limits, paging and unchanged results against real saved revisions. Keep Git edits distinct from saved semantic differences.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
