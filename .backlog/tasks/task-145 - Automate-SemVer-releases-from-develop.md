---
id: TASK-145
title: Automate SemVer releases from develop
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-02T16:31:11Z'
updated_date: '2026-12-02T16:42:03Z'
labels: []
dependencies:
  - TASK-44
type: enhancement
ordinal: 162000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Calculate and publish a versioned macOS release after qualifying commits reach protected main from develop. Keep the release job focused on packaging and publication.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Conventional Commit messages determine the release version after a qualifying merge.
- [ ] #2 Published app, engine, corresponding source and tag agree on version and commit.
- [x] #3 Release workflow performs only minimal packaging and publication checks.
- [x] #4 AGENTS.md and the release runbook explain develop, pull-request-only main and release recovery.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Verify release behavior, applicable Code Health checks and effective GitHub branch settings.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Create develop from origin/main. Implement and test SemVer calculation, exact-commit packaging and draft-first publication. Update guidance, verify changes and open a promotion PR after the required checks pass.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Created develop at the published main commit. Verified active GitHub rules require pull requests and merge commits on main with no bypass actors and protect develop from deletion. Removed regression suites from the release workflow and documented promotion, versioning and draft recovery. Actionlint, file reviews, the CodeScene pre-commit safeguard and 43 selector-listed macOS provisioning, release, packaging and source tests passed. Full verification stopped at prerequisites for a TypeScript dependency tree, a private Maven checkout and a saved benchmark profile. Hosted release and full verification remain pending.
<!-- SECTION:NOTES:END -->
