---
id: TASK-180
title: Rebuild the independent Blood MCP wire adapter
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:04:54Z'
updated_date: '2026-12-30T12:39:29Z'
labels:
  - blood
  - 03-mcp
milestone: m-1
dependencies:
  - TASK-179
references:
  - crates/codecallnavigator-mcp/src/arguments
  - crates/codecallnavigator-mcp/src/wire
  - crates/codecallnavigator-mcp/src/tools.rs
  - docs/mcp.md
ordinal: 200000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Preserve the installed CLI as the sole source of graph data. Keep wire validation local to this package.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Compare stdio negotiation, discovery, tool schemas, defaults, aliases, metadata, structured results and typed errors across every documented tool. Fail unsupported capabilities explicitly.
- [x] #2 Verify argument, project/root, path, pagination and payload limits including request and reply size boundaries. Compare the pinned Blood MCP package to the tested protocol surface before writing transport code.
- [x] #3 Inspect manifests and test dependencies for graph, engine or desktop imports. No database access, graph cache, source lookup or semantic algorithms enter MCP.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Review Blood 0.0.26 mcp, stdio and jsonrpc against the installed Rust client. Freeze the public discovery contract from the Rust adapter. Implement strict argument normalization, capability negotiation and CLI envelope/result validation in ccn_mcp with no application imports. Exercise pure boundaries through the selector and compare protocol discovery against the installed Rust reference. TASK-181 owns subprocess lifetime and TASK-182 installed tool journeys.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Try mcp, mcp.stdio and jsonrpc for the public protocol before implementing custom framing. Verify initialization, capabilities, IDs, invalid payloads, limits and byte-compatible responses against installed clients. Preserve CLI-only graph access.

Implemented the independent wire layer and pinned first-party jsonrpc. All 32 native wire tests passed, including every tool request and the Rust discovery snapshot. See doc-37 for the SDK decision. Installed stdio verification remains open through TASK-181/182 and the cumulative final selector from 5fb1c8d.

The executable adapter passed 14 Rust stdio client cases with the Rust CLI in TASK-181. Installed package checks continue in TASK-182.

Final verification from 5fb1c8d passed all 92 stages on macOS ARM64, including native C# desktop, flow comparison and flow expansion acceptance, packaging, performance and cleanup. Linux ARM64 cloud verification passed all 16 stages. See doc-37 and TASK-183.

Blood 0.0.28 substitution review (TASK-223)

Try mcp.client and mcp.testing as independent conformance clients. Server Version still omits 2024-11-05 and 2025-03-26. Require all five handshakes, the 4 MiB request cap and 16 MiB transport boundary before changing the adapter.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Rebuilt the independent MCP wire adapter with 22 Rust-compatible tools, frozen JSON-RPC, legacy negotiation and typed validation. The adapter owns no graph data. See doc-37 for the contract and SDK limitations.
<!-- SECTION:FINAL_SUMMARY:END -->
