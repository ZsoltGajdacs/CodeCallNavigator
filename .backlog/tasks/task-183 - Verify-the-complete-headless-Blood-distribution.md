---
id: TASK-183
title: Verify the complete headless Blood distribution
status: To Do
assignee: []
created_date: '2026-12-27T19:04:59Z'
updated_date: '2026-12-29T10:03:51Z'
labels:
  - blood
  - 03-mcp
milestone: m-1
dependencies:
  - TASK-182
references:
  - docs/public-releases.md
  - tools/agent_journeys.py
  - tools/agent_mcp_journeys.py
  - tools/mcp_boundary.py
ordinal: 203000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Freeze the nonvisual contracts before depending on them in a desktop client.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Run the Blood-only engine and MCP with no Rust application on PATH. Prove real analysis, restart, query, compare and recovery journeys plus independent package relocation and source licensing.
- [ ] #2 Verify compatibility with installed Rust clients and saved generations, document migration and isolated rollback, and close unexplained headless differences.
- [ ] #3 Record end-to-end cold and warm memory including children. Reassess native transport and process substitutions and preserve documented exceptions.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Recheck the native SQLite, Zstandard and process adapters against doc-38 with the shipping SDK. Record which candidates passed compatibility, recovery and resource budgets, and keep fallback criteria for each retained bridge.
<!-- SECTION:NOTES:END -->
