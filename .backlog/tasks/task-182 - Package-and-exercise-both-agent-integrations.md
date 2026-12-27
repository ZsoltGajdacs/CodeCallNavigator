---
id: TASK-182
title: Package and exercise both agent integrations
status: To Do
assignee: []
created_date: '2026-12-27T19:04:58Z'
updated_date: '2026-12-27T19:22:46Z'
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
- [ ] #1 Install the Blood adapter and engine in isolated locations. Test explicit project and PATH selection, update, removal, plugin configuration, skills, notices and coexistence without changing global defaults.
- [ ] #2 Compare all supported tool mappings with the Rust reference using installed processes, including saved work, refresh, entry and boundary views, source, expansion, comparisons and freshness.
- [ ] #3 Exercise the supported mixed-version combinations and actionable capability refusal. Capture gaps in TASK-144 separately from shipped behavior.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
