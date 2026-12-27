---
id: TASK-150
title: Freeze the Rust working reference and feature inventory
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:15Z'
updated_date: '2026-12-27T19:39:16Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies: []
references:
  - AGENTS.md
  - docs/reference.md
  - src/scenes.rs
documentation:
  - doc-37
ordinal: 170000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The packaged desktop predates work in the checkout. Preserve the exact comparison target while Rust development continues.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Record HEAD, dirty and untracked file hashes, tool versions, patched dependencies and reproducible restore steps. Verify the 36-file overlay against the milestone digest and keep private captures local.
- [x] #2 Map each command, public schema, analyzer, MCP tool, native screen, state and interaction to a Rust owner, a Blood task and an executable case or capture. Separate shipped behavior, TASK-146 candidates and unfinished requests.
- [x] #3 Record fixed fixture, workspace, camera, scale, fonts, theme and input sequences for reference captures, including failure states. Record subsequent Rust changes in a reviewed delta list instead of silently shifting the baseline.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Verify the frozen baseline and committed overlay byte for byte. Index commands, wire formats, analyzers and desktop journeys against Rust owners and executable evidence. Specify capture controls and a reviewed delta log. Audit coverage against source catalogs.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Doc-37 freezes 335988f and its parent. Verified 36 Git blobs, both active patches and the manifest digest. Independent review and documentation checks resolved paths, named tests and 128 surfaces including all commands, queries, MCP tools and scenes. Corrected minimum native capture width. No custom adapter or implementation delta. Runtime comparisons remain assigned to the owning tasks.
<!-- SECTION:FINAL_SUMMARY:END -->
