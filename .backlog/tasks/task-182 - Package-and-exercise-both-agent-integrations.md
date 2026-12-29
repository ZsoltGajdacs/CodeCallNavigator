---
id: TASK-182
title: Package and exercise both agent integrations
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:04:58Z'
updated_date: '2026-12-29T20:15:28Z'
labels:
  - blood
  - 03-mcp
milestone: m-1
dependencies:
  - TASK-181
references:
  - tools/package_mcp.py
  - tools/package_agent_integrations.py
  - docs/agent-integrations.md
  - docs/mcp.md
ordinal: 202000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A complete replacement needs independently installable tooling and the existing Codex and Claude Code workflows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Install the Blood adapter and engine in isolated locations. Test explicit project and PATH selection, update, removal, plugin configuration, skills, notices and coexistence without changing global defaults.
- [x] #2 Compare all supported tool mappings with the Rust reference using installed processes, including saved work, refresh, entry and boundary views, source, expansion, comparisons and freshness.
- [x] #3 Exercise the supported mixed-version combinations and actionable capability refusal. Capture gaps in TASK-144 separately from shipped behavior.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Create a standalone frozen Blood MCP distribution with matching install metadata and notices. Qualify its independent install, side-by-side upgrade, project selection and removal in disposable prefixes. Install both agent catalogs in isolation, verify skills and configured launchers, and compare the full protocol surface with the installed Rust reference. Use the existing Rust client matrix plus native TypeScript and Cargo MCP agent journeys, checking all 22 tools and explicit capability refusals. Keep TASK-144 authenticated host and desktop gaps separate.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The focused macOS ARM64 run passed 19 stages including installation, all 22 tool definitions, mixed Rust clients and both installed agent journeys after fixing Cargo capability detection. See doc-37. Cumulative verification and desktop checks follow TASK-183.

Final verification from 5fb1c8d passed all 92 stages on macOS ARM64, including native C# desktop, flow comparison and flow expansion acceptance, packaging, performance and cleanup. Linux ARM64 cloud verification passed all 16 stages. See doc-37 and TASK-183.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Shipped an optional standalone Blood adapter package and isolated installer. Verified both plugin catalogs, project switching, upgrades, removal, the installed pair and mixed versions. Authenticated host acceptance remains tracked in TASK-144.
<!-- SECTION:FINAL_SUMMARY:END -->
