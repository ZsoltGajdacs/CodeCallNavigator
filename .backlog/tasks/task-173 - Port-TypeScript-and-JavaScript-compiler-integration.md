---
id: TASK-173
title: Port TypeScript and JavaScript compiler integration
status: To Do
assignee: []
created_date: '2026-12-27T19:04:41Z'
updated_date: '2026-12-27T19:22:45Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-169
references:
  - crates/codecallnavigator-engine/src/analyzers/typescript
  - tools/typescript/README.md
  - tools/typescript/worker.js
ordinal: 193000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the real TypeScript compiler worker and rebuild session and normalization policy in Blood.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Compare supported project-local compiler versions, tsconfig references, resolution, source ownership, file-backed groups, anonymous callable identities, class facts, module initializers and flow inventory.
- [ ] #2 Exercise React callbacks, Next routes, callable values, observers and dependencies. Test worker reuse, version mismatch, changed inputs and crash recovery.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
