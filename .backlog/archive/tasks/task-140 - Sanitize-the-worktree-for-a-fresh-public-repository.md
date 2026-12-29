---
id: TASK-140
title: Sanitize the worktree for a fresh public repository
status: Done
assignee:
  - '@codex'
created_date: '2026-12-01T07:07:19Z'
updated_date: '2026-12-01T17:41:36Z'
labels:
  - publication
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Prepare the current CodeCallNavigator files for a fresh public GitHub repository. The owner will remove and reinitialize Git after reviewing the verified cleanup.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Publishable Backlog records preserve useful technical context and contain no known private identifiers, local account paths or links to private evidence.
- [x] #2 AGENTS.md defines publication privacy expectations for source, Backlog records, fixtures and evidence.
- [x] #3 Both C# baselines are portable and their existing verification remains meaningful.
- [x] #4 CallAtlas coverage uses redistributable inputs and no longer embeds private project implementation details.
- [x] #5 Published guidance does not depend on deleted history, and GitHub destinations remain pending as the owner requested.
- [x] #6 Final deterministic verification and publication privacy review are reported for the fresh public repository.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inventory the current publication candidates with a throwaway Git index and the repository ignore rules. Review Backlog tasks, drafts, docs, decisions, archived records and config for local paths, private project identifiers, source snippets, internal endpoints and links to private evidence. Use Backlog CLI edits to preserve IDs and links while replacing those details with generic descriptions. Check references from public docs and AGENTS.md as part of the same sweep.
2. Add a publication privacy section to AGENTS.md. Keep credentials, private source and graph data, personal paths, and raw evidence out of committed files and Backlog records. Use synthetic or public fixtures, keep raw evidence in ignored directories, and inspect prospective staged files including compressed graph artifacts.
3. Replace machine-specific roots in pre-ingestion.json and ingestion-checkpoint.json with portable fixture-relative paths or stable placeholders. Review baseline generators and consumers so the paths stay sanitized and existing assertions remain intact.
4. Replace the private-workload branch of tools/check_callatlas.py with equivalent assertions on a redistributable fixture. Preserve lifecycle, linked-source and direct cross-project call coverage. Inspect invocations and remaining source or documentation references to private project internals.
5. Repair old GitHub links in Cargo manifests, docs, community files and issue templates. Use relative links for in-tree targets, replace the historical probe link with a current reproducible reference, and leave destination-specific links pending until the new GitHub repository is set.
6. Run the deterministic verification selected for the final changes and applicable CodeScene review. Repeat the prospective fresh-stage audit using a temporary Git directory, scan the resulting file set for credential patterns and known private markers, validate links, and report any remaining exceptions. The owner handles removal of the existing Git metadata and initialization of the new repository.

7. Replace both private Maven checks with an original three-module inventory fixture using MapStruct, Lombok, Jakarta REST, Reactor method-reference flows and SQLite.
8. Verify module-owned generated declarations, route/flow bindings, deferred direct and virtual reference resolution, and a database-free StepVerifier test.
9. Remove the private inputs and run the complete computed verification and publication audit on the fresh repository.

10. Make the Maven Central verification configuration repository-owned and independent of workstation Maven settings, then rerun the full selector.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Promoted DRAFT-3 and began work. The owner confirmed that GitHub destinations should stay pending. Removed deleted destination links outside Backlog and used repository-relative links where the target travels with the document.

Sanitized 45 existing Backlog records through the CLI, preserving task identity, status, and checklist state. Made the compiler baselines portable, replaced private analyzer inputs with redistributable fixtures or local expectations, and removed private names from optional cached scenes and capture tools. The fresh-stage audit covered 1,562 candidates, 14 Zstandard payloads, and 35 JAR members and found no credential patterns or known private identifiers. Development verification passed twice. Real analyzer evidence passed for the C# and Java helpers, and CodeScene reviews of all 28 modified source files scored 10.0. The full selector stopped at the unavailable private Maven prerequisite. Detailed logs are retained in the ignored verification directory.

Owner approved replacing the private Maven prerequisite with a public reactive inventory fixture. The remaining verification and publication audit apply to the fresh repository.

Implemented the three-module public Maven fixture, MapStruct and generated-source ownership checks, a database-free Reactor StepVerifier check, and navigable direct/virtual deferred method references. Removed private Maven inputs from active verification. Full preflight, syntax/whitespace, analyzer bootstrap and per-file CodeScene review passed. The changed publication candidates were scanned and contain no checked-in generated binaries or databases. Development and final runs stopped during Rust compilation with no space left on device before Maven acceptance or StepVerifier could execute. The failed run workspace was cleaned with its logs preserved. Full verification and final acceptance remain open.

Replaced machine-specific Maven settings for repository verification with a checked-in Central-only launcher, isolated toolchains and a repository-local cache. Both public Maven acceptance tests, the StepVerifier check, the conflicting-settings regression, and Git snapshot preparation passed. Adjusted the pinned patch tests to use the upstream Git object format and the CodeScene adapter to recognize Java declarations that have no authored bodies. The staged publication review covered all 55 changed text files and found no credential patterns, known private markers or checked-in build outputs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Completed public-worktree sanitization and replaced private Maven verification inputs with the public reactive inventory reactor. Repository verification uses Maven Central with an isolated settings and dependency cache. Final deterministic run changes-gvkddeky passed all 84 stages with no deferred gates, including the native desktop journeys, performance, CodeScene and cleanup. Stage durations were 12.825 s setup, 531.545 s compilation, 1276.251 s test execution, 60.753 s cleanup and 224.576 s other verification.
<!-- SECTION:FINAL_SUMMARY:END -->
