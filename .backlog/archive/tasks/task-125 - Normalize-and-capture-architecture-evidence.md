---
id: TASK-125
title: Normalize and capture architecture evidence
status: Done
assignee:
  - '@codex'
created_date: '2026-11-26T21:31:00Z'
updated_date: '2026-11-27T01:34:00Z'
labels: []
dependencies:
  - TASK-124
type: feature
ordinal: 135000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Stable attributed type facts survive artifact round trips and preserve partial availability.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Normalize structured compiler facts without mixing declared dependencies and invocation edges. Add version-compatible extraction for each supported analyzer.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Compiler evidence committed as 8dd763e. Java, C#, and TypeScript evidence checks passed in changes-13mj9g2h; updated evidence code passed all development stages in changes-djm2n7ex. JPMS export ownership and TypeScript files containing multiple types are reported as evidence gaps.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered compiler evidence in 8dd763e. Compiler-backed Java, TypeScript and C# checks, saved artifact coverage, and the staged Code Health safeguard passed. See changes-e4viyuli.
<!-- SECTION:FINAL_SUMMARY:END -->
