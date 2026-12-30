---
id: TASK-183
title: Verify the complete headless Blood distribution
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:04:59Z'
updated_date: '2026-12-30T12:39:29Z'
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
- [x] #1 Run the Blood-only engine and MCP with no Rust application on PATH. Prove real analysis, restart, query, compare and recovery journeys plus independent package relocation and source licensing.
- [x] #2 Verify compatibility with installed Rust clients and saved generations, document migration and isolated rollback, and close unexplained headless differences.
- [x] #3 Record end-to-end cold and warm memory including children. Reassess native transport and process substitutions and preserve documented exceptions.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Exercise a relocated Blood-only pair with a controlled PATH and a copied Rust graph library. Test refresh, restart, comparison, failure preservation, Rust read-back and rollback. Sample cold and warm process trees. Review licenses and SDK replacement criteria, then run Linux and cumulative macOS verification including desktop acceptance.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.26 substitution review (TASK-221)

Recheck the native SQLite, Zstandard and process adapters against doc-38 with the shipping SDK. Record which candidates passed compatibility, recovery and resource budgets, and keep fallback criteria for each retained bridge.

Starting commit 5fb1c8d. Tested 6694cf4 plus the TASK-183 working changes on macOS ARM64 and in an offline Linux ARM64 container with Blood 0.0.26. Linux cloud-unit and all 16 cloud stages passed including 152 integration cases. Setup 11.75 s, compilation 197.16 s, execution 548.68 s and cleanup 0.89 s. The Rust reference now uses the same worker input as the Blood development build. See doc-37 for the migration and three paired macOS memory samples, doc-38 for retained bridges. Final native status pending.

Final verification from 5fb1c8d passed all 92 stages on macOS ARM64, including native C# desktop, flow comparison and flow expansion acceptance, packaging, performance and cleanup. Linux ARM64 cloud verification passed all 16 stages. See doc-37 and TASK-183. Final macOS setup 14.77 s, compilation 657.42 s, tests 1972.55 s, cleanup 53.18 s and other stages 211.11 s. The successful run supersedes an earlier locked session and a preparation retry after relocating Linux reports outside the Mac reclamation scan.

Blood 0.0.28 substitution review (TASK-223)

Assess per-target Ffi.archives for pinned native libraries. Check offline population, target hash, architecture, relocation, notices and a missing-archive failure. Preserve deployment independence from the source checkout.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified the headless distribution with only packaged Blood commands, Git and Node on PATH. Proved migration from a Rust library, source and snapshot queries, restart, comparison, failure preservation, Rust read-back and isolated rollback. Recorded process-tree memory and licensing in doc-37, replacement conditions in doc-38 and user instructions in docs/blood-mcp.md.
<!-- SECTION:FINAL_SUMMARY:END -->
