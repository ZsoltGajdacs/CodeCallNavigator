---
id: TASK-144
title: Ship CodeCallNavigator plugins and bundled installers
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-02T15:03:55Z'
updated_date: '2026-12-29T18:27:15Z'
labels: []
dependencies: []
type: feature
ordinal: 165000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ship user-level Codex and Claude Code plugins and install the matching desktop app, engine, and MCP from one stable release. Add a separate temporary-workspace developer runtime installer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 MCP requires project scope per request and delegates to the public engine CLI.
- [ ] #2 Both hosts share graph skills with interactive discovery and explicit analysis.
- [x] #3 Release installs and upgrades the app, shared runtime, and selected plugins. Developer install builds only release-profile runtime components and cleans owned artifacts.
- [ ] #4 Repository and native-host verification proves the installed flow and component boundaries.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Cut MCP over to request-local project routing with CLI-owned resolution and migrate all consumers.
2. Package both shared skills and native MCP registrations.
3. Ship release and developer installers and integrate verified assets into release publishing.
4. Run the selector and isolated native host acceptance.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented request-scoped project and linked roots with the existing CLI-only boundary, two canonical agent skills, and the isolated developer and tagged-release installers. The installer uses a package-local Codex launcher to forward the installed executable paths and defers catchable interruptions across publication.

The deterministic development rerun passed. Independent MCP packaging and real stdio smoke passed. An isolated Codex CLI app-server exercised two project scopes; Claude Code connected to the installed MCP in two workspaces. Isolated host installs, reruns, upgrades and removals passed. Interrupting the actual developer release build removed its owned workspace and preserved the install prefix. Final verification and authenticated host/Codex desktop acceptance remain separate checks.

Verified complete release-profile developer installation into a temporary prefix with spaces. Verified the release installer exercised with local release assets and both real host CLIs, including a clean install, upgrade, executable checks and the installed app signature. GitHub publishing was outside this implementation run.

The first full selector run passed 67 stages, including unit, integration, packaging and independent MCP installation. The real MCP acceptance test exposed retained progress notifications from the earlier refresh in the new shared session. Updated the helper to consume the notifications already asserted. CodeScene scored both corrected test files 10.0. Started the complete selector again after the correction.

The complete selector rerun passed the corrected real stdio MCP journey, all unit and integration stages, release app and independent MCP packaging, plugin archive checks, and earlier desktop acceptance. It ended with 72 stages passed, one failed, and 16 skipped. The light-theme native Worktree comparison app waited 180 seconds without exiting. TASK-141 records the same timeout class in an earlier run. Cleanup passed. Evidence is under target/verification/changes-ywszbhzb/. Direct CodeScene safeguard passed across 24 eligible files after the test correction. The Codex binary shipped in ChatGPT.app also passed the isolated two-project app-server MCP probe. Authenticated agent skill journeys and Codex desktop UI acceptance remain open.

TASK-182 exercised generated Codex and Claude Code launchers and skills in isolated installations. Authenticated host sessions and Codex desktop acceptance remain separate here.
<!-- SECTION:NOTES:END -->
