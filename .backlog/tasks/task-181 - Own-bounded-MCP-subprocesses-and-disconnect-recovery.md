---
id: TASK-181
title: Own bounded MCP subprocesses and disconnect recovery
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:04:56Z'
updated_date: '2026-12-30T12:39:29Z'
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
- [x] #1 Exercise one installed CLI process per operation, concurrent pipe draining, deadlines, request cancellation, graceful EOF, forced termination, reaping and unverified descendant cleanup reporting.
- [x] #2 Compare blocked writes, oversized replies, invalid frames, dropped futures and abrupt exits with the reference. Fault probes cannot stand in for successful CLI journeys.
- [x] #3 Test a failed refresh through a real MCP client and verify the previous generation remains usable.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Connect TASK-180 to the installed CLI. Move the OS process bridge into a neutral native directory, pin each consumer separately, and keep all MCP policy in Blood. Poll stdin, stdout, stderr, child exit and cancellation with per-operation deadlines. Validate hello before writing, drain bounded progress and suppress cancelled replies. Reuse real stdio client tests and add pipe failure probes. Verify through the selector and keep windowed checks for the end.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Qualify mcp.stdio disconnect behavior and standard process facilities with blocked pipes, oversized frames, cancellation and orphan checks. Retain explicit child ownership where standard transport cannot guarantee cleanup.

Doc-37 records the 16-stage macOS ARM64 adapter run including 14 Rust stdio clients, all eight fault cases and prior-generation preservation. Native child ownership is isolated in the neutral process bridge. Awaiting cumulative verification including the shared engine build from 5fb1c8d.

Final verification from 5fb1c8d passed all 92 stages on macOS ARM64, including native C# desktop, flow comparison and flow expansion acceptance, packaging, performance and cleanup. Linux ARM64 cloud verification passed all 16 stages. See doc-37 and TASK-183.

Blood 0.0.28 substitution review (TASK-223)

Evaluate mcp.process as a test client. Require blocked-pipe cancellation, disconnect recovery, bounded output and proof of child shutdown before changing production stdio ownership.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added bounded CLI supervision, cancellation and disconnect recovery. All 14 mixed Rust client cases and eight process fault probes passed. See doc-37 for limits and replacement criteria.
<!-- SECTION:FINAL_SUMMARY:END -->
