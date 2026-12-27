---
id: TASK-211
title: Sign off the packaged Blood client against the complete Rust reference
status: To Do
assignee: []
created_date: '2026-12-27T19:06:38Z'
updated_date: '2026-12-27T19:23:29Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-210
  - TASK-209
references:
  - docs/reference.md
  - docs/standalone-engine.md
  - docs/mcp.md
  - docs/public-releases.md
ordinal: 231000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Finish with an installed native product review and an explicit parity and rollback decision.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reconcile the initial inventory and approved Rust deltas against packaged Blood-only journeys for every analyzer, CLI, MCP, saved data, refresh, graph, source, flow and comparison surface. Confirm no prototype limitations or Rust application fallback remain.
- [ ] #2 Repeat critical visual, input, failure recovery and performance checks on the distributable. Resolve missing evidence, unsupported cases and regressions or obtain explicit acceptance of each exception.
- [ ] #3 Publish the internal parity report through Backlog and complete external build, installation, migration and rollback guidance. Inventory remaining native code, standard replacement triggers and release risks. Keep the existing default in place pending a separate decision.
- [ ] #4 Audit the five delivered packages against the dependency rules. Attach headless replay, incremental preparation and renderer substitution results to the parity report.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->
