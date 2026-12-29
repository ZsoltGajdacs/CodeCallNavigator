---
id: TASK-180
title: Rebuild the independent Blood MCP wire adapter
status: To Do
assignee: []
created_date: '2026-12-27T19:04:54Z'
updated_date: '2026-12-29T10:03:51Z'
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
- [ ] #1 Compare stdio negotiation, discovery, tool schemas, defaults, aliases, metadata, structured results and typed errors across every documented tool. Fail unsupported capabilities explicitly.
- [ ] #2 Verify argument, project/root, path, pagination and payload limits including request and reply size boundaries. Compare the pinned Blood MCP package to the tested protocol surface before writing transport code.
- [ ] #3 Inspect manifests and test dependencies for graph, engine or desktop imports. No database access, graph cache, source lookup or semantic algorithms enter MCP.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Try mcp, mcp.stdio and jsonrpc for the public protocol before implementing custom framing. Verify initialization, capabilities, IDs, invalid payloads, limits and byte-compatible responses against installed clients. Preserve CLI-only graph access.
<!-- SECTION:NOTES:END -->
