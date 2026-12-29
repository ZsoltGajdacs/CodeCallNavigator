---
id: TASK-181
title: Own bounded MCP subprocesses and disconnect recovery
status: To Do
assignee: []
created_date: '2026-12-27T19:04:56Z'
updated_date: '2026-12-29T10:03:51Z'
labels:
  - blood
  - 03-mcp
milestone: m-1
dependencies:
  - TASK-180
references:
  - crates/codecallnavigator-mcp/src/process
  - crates/codecallnavigator-mcp/src/backend.rs
  - docs/mcp.md
ordinal: 201000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the different lifetimes of MCP calls and persistent desktop sessions explicit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Exercise one installed CLI process per operation, concurrent pipe draining, deadlines, request cancellation, graceful EOF, forced termination, reaping and unverified descendant cleanup reporting.
- [ ] #2 Compare blocked writes, oversized replies, invalid frames, dropped futures and abrupt exits with the reference. Fault probes cannot stand in for successful CLI journeys.
- [ ] #3 Test a failed refresh through a real MCP client and verify the previous generation remains usable.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Qualify mcp.stdio disconnect behavior and standard process facilities with blocked pipes, oversized frames, cancellation and orphan checks. Retain explicit child ownership where standard transport cannot guarantee cleanup.
<!-- SECTION:NOTES:END -->
