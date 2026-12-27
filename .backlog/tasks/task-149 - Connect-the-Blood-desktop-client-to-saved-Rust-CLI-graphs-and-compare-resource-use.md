---
id: TASK-149
title: >-
  Connect the Blood desktop client to saved Rust CLI graphs and compare resource
  use
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T18:42:45Z'
updated_date: '2026-12-27T18:53:25Z'
labels: []
dependencies: []
ordinal: 169000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use real saved analysis to evaluate navigation, pan performance and memory on the same project as the packaged Rune client.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Open saved projects, find methods and traverse real relationships via the installed CLI.
- [x] #2 Exercise a real generation and compare measured frame and memory data with Rune, documenting scope.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Isolate the client, use CLI generation-bound queries, verify interactive graph traversal, and profile native windows on copied data with comparable camera motion.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built a separate local BloodGraph client. Blood owns UI and geometry, Objective-C handles native integration, Rust CLI queries and Graphviz layout. Verified saved project overview, method search, one and three hop navigation and back from the final launcher. Blood release build, check, lint and geometry test passed. Compared native frame starts over three ten-second sweeps on a matching stale saved generation, 85 nodes and 121 relationships at 1717 by 1341. Rune and Blood both showed 8.33 ms median intervals, p95 9.18 vs 9.67–10.15 ms. Median desktop RSS was 421 versus 120 MiB. Blood helper processes increased sampled combined RSS to 575 MiB during navigation. Scene complexity, cache scope and camera drivers differ. Rune reporter required excluding one incomplete trailing post-drag log line. No application source changes in the Rust workspace.
<!-- SECTION:FINAL_SUMMARY:END -->
