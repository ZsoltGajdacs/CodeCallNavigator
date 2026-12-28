---
id: TASK-164
title: Qualify the standalone Blood core against Rust
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:32Z'
updated_date: '2026-12-28T15:14:04Z'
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
  - doc-37
  - doc-38
ordinal: 184000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The outer components need stable semantics before they can replace Rust consumers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Run the parity inventory in both directions on redistributable fixtures, old generations and deliberate corruption. Report every mismatch with a regression case and resolve unexplained differences.
- [x] #2 Demonstrate the core builds without UI, MCP or analyzer runtimes and semantic decisions have a single owner. Publish portable verification notes through Backlog.
- [x] #3 Compare memory, codec cost and query time on identical data. Recheck standard package substitutions and document each retained exception before engine work.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Prepare the independent headless qualification while live acceptance remains open on TASK-151 and TASK-216. Compare release-mode Rust and native Blood on the same sparse and dense traversal fixtures and the same graph manifest inputs. Record per-process peak RSS, index, walk, encode and read timing separately from builds. Check the dependency boundaries and review adapter substitutions in doc-38. Use the original phase base for a full headless run, leaving all window-bound sign-off and phase advancement open.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Headless qualification complete from 649bb7d, identical tested tree aa523761ad9f4621b2a339db63dc593721a0cc2f0ae51112224f7919ea7fc809. See doc-37 for paired release Rust and native Blood results and doc-38 for adapter review. Mac development passed. Final Mac 92 passed, 3 window checks deferred, setup 8.4s, compilation 563.2s, tests 816.4s, cleanup 49.2s, other 464.5s. Linux snapshot 91fbf4f passed 11/11 offline with setup 5.7s, compilation 58.4s, tests 44.8s and cleanup 0.3s. Both Mac builds linked without deployment-target mismatch warnings. Blocked on native completion of TASK-151 and TASK-216. Repeat ./verify-changes.sh --base 649bb7d --run on an accessible Mac before closing the phase.

Native sign-off completed at 69f10d2. The selector from 335988f covered all commands selected from 649bb7d plus the original SDK and workspace changes. All 106 stages passed with no deferred gates. See doc-37 for platform, parity, timings and desktop evidence.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Qualified the standalone Blood core against Rust. The paired checks, native reference journeys and dependency prerequisites all passed. Adapter decisions and benchmark results are recorded in docs 37 and 38.
<!-- SECTION:FINAL_SUMMARY:END -->
