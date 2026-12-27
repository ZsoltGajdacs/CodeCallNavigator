---
id: TASK-151
title: Establish isolated Blood packages and enforce dependency direction
status: To Do
assignee: []
created_date: '2026-12-27T19:02:16Z'
updated_date: '2026-12-27T19:23:26Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-150
references:
  - AGENTS.md
  - Cargo.toml
  - docs/standalone-engine.md
ordinal: 171000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the working application and its installed commands usable throughout the rebuild.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A pinned compiler, standard library and locked packages build an isolated core without desktop or analyzer imports. Record build, upgrade and rollback commands for Apple Silicon.
- [ ] #2 Automated negative cases reject core to consumer imports, desktop to engine library links, and MCP to any application package including test and source inclusion. Verify no Rust binary, PATH entry, live data or signing identity is overwritten.
- [ ] #3 Define how package upgrades compare native Blood facilities with custom adapters. Seed the exception register for storage, compression, process control, MCP, UI and Metal, with a named owning task and removal test.
- [ ] #4 Build five separate packages under blood/. Only engine and desktop import core. Only ui imports desktop. Keep mcp independent, including in tests. Use minimal build targets for later phases.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
