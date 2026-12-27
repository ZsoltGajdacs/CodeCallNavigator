---
id: TASK-158
title: Port the control-flow model and checked chart construction
status: To Do
assignee: []
created_date: '2026-12-27T19:02:25Z'
updated_date: '2026-12-27T19:22:43Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
references:
  - crates/codecallnavigator-core/src/flow
  - crates/codecallnavigator-core/src/artifact/flow
  - docs/function-flowcharts.md
ordinal: 178000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep compiler-derived flow semantics separate from geometry and widget state.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Match inventory, availability, ordered branches, loops, exceptions, cleanup, returns, source offsets, metadata and unsupported constructs. Preserve all supported language-specific paths.
- [ ] #2 Verify checked construction, pruning and stable target lookup against frozen charts and malformed inventories. Shared symbol mapping resolves every owned reference.
- [ ] #3 Report absent bodies, missing locations and ambiguous targets explicitly while retaining source and certainty.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
