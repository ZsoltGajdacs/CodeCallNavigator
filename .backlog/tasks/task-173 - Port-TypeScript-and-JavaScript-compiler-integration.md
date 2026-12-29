---
id: TASK-173
title: Port TypeScript and JavaScript compiler integration
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-27T19:04:41Z'
updated_date: '2026-12-29T15:23:17Z'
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
- [x] #1 Compare supported project-local compiler versions, tsconfig references, resolution, source ownership, file-backed groups, anonymous callable identities, class facts, module initializers and flow inventory.
- [x] #2 Exercise React callbacks, Next routes, callable values, observers and dependencies. Test worker reuse, version mismatch, changed inputs and crash recovery.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the actual Node compiler worker and retain one configuration at a time across preparation, extraction and final verification. Separate selected input guards from scheduling watches. Validate replies and preserve v2 grouped diagnostics. Exercise project ownership, TS 5.9 and 6.0, JS policy, React, Next, flow and worker failure recovery with real fixtures. Isolate work while Java verifies and commit after TASK-172.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Doc-37 records the Rust reference cases and replacement conditions. Blood 0.0.26 changes on d46288e passed Mac development. Linux verification from 0c1fba1 included preceding changes. Setup 11.129 s, compilation 86.627 s, execution 266.194 s, cleanup 0.439 s. Linux ARM64 passed 13/13 stages including 111 integrations. Mac ARM64 passed 87 of 90 stages from 643232f including 392 Python integrations. C#, flow comparison and flow expansion desktop acceptance remain pending while locked. Mac setup 15.450 s, compilation 703.356 s, execution 1724.152 s, cleanup 52.935 s and other stages 225.468 s.
<!-- SECTION:NOTES:END -->
