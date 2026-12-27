---
id: TASK-212
title: Enforce headless desktop and presentation-only UI dependencies
status: To Do
assignee: []
created_date: '2026-12-27T19:22:51Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-152
references:
  - AGENTS.md
  - src/AGENTS.md
  - Cargo.toml
  - tools/verification/change-rules.json
ordinal: 232000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Protect the five package boundaries before domain work begins. Use minimal package entry points until the UI phase.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Build desktop without native UI, window services, AppKit or Metal. Verify ui can consume desktop without importing core, engine or mcp or accessing engine processes and stores.
- [ ] #2 Prove the checks detect a forbidden import, source inclusion, leaked core type, native handle in a public view and indirect toolkit linkage. Allow the intended ui to desktop to core dependency chain.
- [ ] #3 Run the checks through the selector on package, manifest and bindings changes. Keep engine executable access in desktop and the independent MCP client.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
