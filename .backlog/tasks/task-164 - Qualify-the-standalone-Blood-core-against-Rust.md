---
id: TASK-164
title: Qualify the standalone Blood core against Rust
status: To Do
assignee: []
created_date: '2026-12-27T19:02:32Z'
updated_date: '2026-12-28T04:54:10Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-155
  - TASK-157
  - TASK-159
  - TASK-162
  - TASK-163
  - TASK-151
  - TASK-216
references:
  - crates/codecallnavigator-core/src/lib.rs
  - docs/graph-contract.md
  - tools/check_graph_contract.py
documentation:
  - doc-39
ordinal: 184000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The outer components need stable semantics before they can replace Rust consumers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Run the parity inventory in both directions on redistributable fixtures, old generations and deliberate corruption. Report every mismatch with a regression case and resolve unexplained differences.
- [ ] #2 Demonstrate the core builds without UI, MCP or analyzer runtimes and semantic decisions have a single owner. Publish portable verification notes through Backlog.
- [ ] #3 Compare memory, codec cost and query time on identical data. Recheck standard package substitutions and document each retained exception before engine work.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
