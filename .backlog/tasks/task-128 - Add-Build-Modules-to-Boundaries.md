---
id: TASK-128
title: Add Build Modules to Boundaries
status: Done
assignee:
  - '@codex'
created_date: '2026-11-27T08:52:00Z'
updated_date: '2026-11-27T10:57:00Z'
labels: []
dependencies:
  - TASK-127
type: feature
ordinal: 150000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Show recorded build ownership as a Boundaries style and make the core style definitions independently extensible.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Build Modules groups visible classes by recorded build and project while preserving class relationships, depth, listing, focus, and workspace persistence.
- [x] #2 Auto includes Build Modules and prefers clear inferred architecture, then uses Build Modules for eligible graphs with at least two production modules.
- [x] #3 Style definitions own placement and assessment rules, with shared evaluation and principally unit coverage.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Compose existing style rules and implement Build Modules grouping and Auto fallback.
2. Wire optional display visibility and capability through CLI, cache, and desktop.
3. Extend unit and CLI-backed desktop coverage and run required gates.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented style-specific placement and judgment rules, the Build Modules Auto fallback, the generation-bound CLI and desktop controls, and focused unit coverage. The first compiler-backed UI run exposed the new choice below the menu fold. Moved Build Modules beside Call boundaries so the option is visible immediately. Reviewing and rerunning the repository-selected checks.

Feature checks passed. The real CLI-backed desktop journey validated selection, class edges, Listing, focus, All depth, and workspace serialization. The packaged native check restored Build Modules and rendered two C# modules with a recorded crossing call. The generation-bound CLI also selected Build Modules in Auto for that fixture. Native capture evidence is under target/verification/build-modules-native.KlioqL/. Per-file CodeScene reviews passed. The final selector run changes-f74u3075 passed 69 stages and stopped at native Flow Comparison, which timed out waiting for second-hop source. Its later acceptance, performance, and automated CodeScene stages did not run. Keeping the task In Progress pending full verification.

On 2026-11-27 the user reviewed the implementation and explicitly requested closure and commit after the final verification limitation was reported. This acceptance applies to TASK-128 closure. The native Compare timeout and the later stages it blocked remain recorded in changes-f74u3075.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Build Modules to Boundaries and Auto, with recorded module ownership, existing relationship display and Depth, and independently composed architecture rules. Unit checks, CLI-backed desktop integration, per-file CodeScene review, and a two-module packaged native check passed. The user accepted closure after the final selector passed 69 stages and stopped at the native Compare second-hop source timeout. Later acceptance, performance, and the selector CodeScene stage did not run.
<!-- SECTION:FINAL_SUMMARY:END -->
