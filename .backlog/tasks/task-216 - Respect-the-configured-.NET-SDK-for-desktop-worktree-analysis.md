---
id: TASK-216
title: Respect the configured .NET SDK for desktop worktree analysis
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-27T20:47:19Z'
updated_date: '2026-12-27T21:20:00Z'
labels: []
dependencies: []
references:
  - crates/codecallnavigator-engine/src/analyzers.rs
  - tools/flow_comparison_desktop_acceptance.py
ordinal: 236000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-151 verification reproduced a failed net11.0 Worktree restore under the native comparison gate. A Git-only GUI PATH falls back to Homebrew .NET 10 despite an explicit .NET 11 SDK root.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Honor PATH first, then an absolute DOTNET_ROOT for dotnet ahead of default installation paths. Do not affect other tools.
- [ ] #2 Verify selection policy and repeat the real native Worktree comparison without changing its restricted PATH.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the failing native light Worktree restore as the regression case. Add an explicit candidate order function and in-memory test, leaving the private GUI PATH and default system fallbacks intact. Run development and full selection and check the native light report.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The new engine unit case configured_dotnet_root_precedes_system_fallbacks passed. Rust 1.100.0 and .NET 11.0.101 were provided to the full runner. The existing private GUI PATH is unchanged. The native comparison was deferred by the selector because macOS was locked. Verify the light Worktree refresh at 1050 × 680 on an unlocked desktop before sign-off. The separately approved Spaceman rule was removed and verified absent.
<!-- SECTION:NOTES:END -->
