---
id: DRAFT-2
title: Move native desktop behavior coverage to headless Rune tests
status: Draft
assignee: []
created_date: '2026-11-27T14:02:00Z'
updated_date: '2026-12-01T07:17:18Z'
labels: []
dependencies: []
references:
  - src/ui_tests/flow_expansion.rs
  - src/ui_tests/flow_comparison_fixture.rs
  - src/ui_tests/csharp_flows.rs
  - tools/verification/test-inventory.json
documentation:
  - .backlog/docs/testing/doc-12 - Testing-strategy.md
type: enhancement
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three desktop gates require an unlocked macOS session even though their behavioral cases drive production Rune handlers with synthetic input. Move those cases into display-independent UI integration coverage so they can run with the desktop locked.

Scope includes Flow Expansion, Flow Comparison, and C# Desktop. Reuse the existing real CLI, compiler, Git, and saved-artifact fixtures where applicable. Flow Expansion is the starting point because its headless journey already covers expansion, source ownership, recursion, and restoration. This draft complements DRAFT-1, which addresses selector precision.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Headless Flow Expansion exercises occurrence-owned source, repeated calls, cycle stops, expansion and collapse, and camera, scroll, and Back restoration.
- [ ] #2 Headless Compare exercises revision binding and recovery, depth switching, the exact excerpt from the saved comparison fixture, preview interaction, and independent pane state.
- [ ] #3 Headless C# Desktop covers saved source, flow navigation and restoration, and unavailable or partial flow behavior through the real CLI.
- [ ] #4 Short native smoke coverage verifies the packaged app in an owned window, actual presented frames, and the required minimum-size and theme captures.
- [ ] #5 Map each removed native assertion to a retained check and prove representative regressions still fail. Register the changed coverage in the deterministic inventory and verify that the headless journeys run without an unlocked desktop.
<!-- AC:END -->
