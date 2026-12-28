---
id: TASK-212
title: Enforce headless desktop and presentation-only UI dependencies
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:22:51Z'
updated_date: '2026-12-28T10:19:21Z'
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
documentation:
  - doc-37
ordinal: 232000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Protect the five package boundaries before domain work begins. Use minimal package entry points until the UI phase.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Build desktop without native UI, window services, AppKit or Metal. Verify ui can consume desktop without importing core, engine or mcp or accessing engine processes and stores.
- [x] #2 Prove the checks detect a forbidden import, source inclusion, leaked core type, native handle in a public view and indirect toolkit linkage. Allow the intended ui to desktop to core dependency chain.
- [x] #3 Run the checks through the selector on package, manifest and bindings changes. Keep engine executable access in desktop and the independent MCP client.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Exercise prohibited public types, process and store calls, toolkit linkage and binding changes with negative cases. Check real headless desktop binary dependencies and run the minimal UI consumer in isolation with no host services. Record the parity case and rerun the selector headlessly.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 12e1b6b, negative source cases first failed, then passed. Fixed the failing real TypeScript refresh registration to require the engine CLI and TypeScript. Final macOS headless verification passed all 29 stages including CodeScene and 296 Python integration cases. Setup 10.785s, compile 191.266s, test 506.733s, cleanup 2.138s, other 8.386s. Offline Linux passed 11 stages. See doc-37.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Enforced presentation-only dependencies, minimal headless UI consumption and native library checks. No outstanding checks in this task selection.
<!-- SECTION:FINAL_SUMMARY:END -->
