---
id: TASK-22
title: Extend function flowcharts with C#, comparisons and call inlining
status: Done
assignee:
  - '@codex'
created_date: '2026-11-09T20:07:00Z'
updated_date: '2026-12-02T09:48:01Z'
labels: []
dependencies:
  - TASK-21
references:
  - docs/function-flowcharts.md
documentation:
  - >-
    .backlog/docs/planning/doc-14 -
    Function-flowchart-investigation-and-delivery-history.md
  - >-
    .backlog/docs/doc-33 -
    Internal-documentation-index-and-migration-manifest.md
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Extend source-derived function flowcharts with C# support, revision-bound before and after comparisons, and bounded recursive call inlining.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C# methods can open source-linked flowcharts with validated language-specific control-flow semantics.
- [x] #2 PR comparisons show before/after function flows with explicit revision and source provenance.
- [x] #3 Optional recursive call inlining preserves method identities and uncertainty, detects cycles and enforces visible expansion limits.
- [x] #4 Document and test the supported behavior and limitations of each added capability.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Deliver C# support through TASK-22.1–22.4, revision comparison through TASK-22.5–22.6, and bounded call expansion through TASK-22.7–22.8. Document and verify all three capabilities.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Investigated current core IR, Roslyn body/binding pass and CallAtlas JSON, Rust C# adapter, generation-bound flow/source queries, desktop flow jobs, Git artifact loader/difference, existing trace fixtures and patch/bootstrap contracts. Created TASK-22.1 through TASK-22.11 as unassigned To Do subtasks with 5-6 observable ACs and task-specific verification/quality DoD. C# has no exported flow inventory today; historical flow rendering and provider-backed explanations are not implemented by current comparison/query infrastructure. Findings are a planning snapshot, not runtime verification. Original five acceptance criteria remain unchanged.

Planning handoff complete: all 11 child records read back through the CLI; parent links, exact dependencies, existing references/documentation, 5-6 unchecked ACs and two DoD items per child verified. Independent ready entries are TASK-22.1, TASK-22.5, TASK-22.7 and TASK-22.9. ./verify-light.sh passed in documentation-only mode (target/verification/light-gotf5s9l/results.json); document links/paths and untracked Markdown whitespace checked. Returning the implementation parent to To Do/unassigned because this session was investigation/planning only. No parent delivery AC was checked and no runtime test or implementation completion is claimed.

User approved sequential implementation of all subtasks on a new branch, with per-step testing, maintainability/refactoring review and verified commits. Active branch: feature/task-22-function-flowcharts. Planning baseline committed as 6162d4f. Execute C# 22.1-22.4, comparison 22.5-22.6, expansion 22.7-22.8, then explanation design/generation/UI 22.9-22.11; preserve the explicit provider/data decision checkpoint.

C#firstmilestonecomplete:22.1 exporter a622c62,22.2 CLI/source persistence1e0465b,22.3 cleanup/provenance bff3d27,22.4 desktop/nativeacceptancecomplete afterfull-0tid44xs46/46passed+actualrelocatedlight/dark1050x680ownedwindows. ParentAC1proven/checked;othersremainopen. Evidence docs/function-flowcharts.md andevidence/flowcharts/csharp/{cleanup,desktop}. Root5historicalCLIpreparedinexplicitisolatedcheckoutwhile4frozen; willintegrateonto samefeaturebranch next. Provider/designcheckpoint9stillrequired; noAIproviderselected.

Recorded the completed revision comparison and bounded call expansion criteria. Delivery evidence is in TASK-22.5 through TASK-22.8. Both live desktop gates passed in full verification changes-r2rdldi6.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
C# flowcharts, revision comparisons and bounded call inlining are delivered and documented in docs/function-flowcharts.md. Full verification changes-zi22csnj passed all 86 stages, including live C# desktop, Flow Comparison and Flow Expansion. Optional AI explanations were removed from scope at the owner's request, and the three corresponding subtasks were archived.
<!-- SECTION:FINAL_SUMMARY:END -->
