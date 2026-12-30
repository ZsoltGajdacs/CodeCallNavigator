---
id: TASK-160
title: Model discovery, fingerprints and saved analysis inputs
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:27Z'
updated_date: '2026-12-30T12:39:28Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
references:
  - crates/codecallnavigator-core/src/discovery
  - crates/codecallnavigator-core/src/fingerprint
  - crates/codecallnavigator-core/src/freshness.rs
  - docs/graph-freshness.md
documentation:
  - doc-37
ordinal: 180000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep discovery metadata and verification decisions reusable across language adapters.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match solution, project, Maven, Gradle, TypeScript and Cargo targets, exclusions, ordering, defaults and linked-root mappings without executing builds during discovery.
- [x] #2 Compare source, dependency, generated input, configuration and observed build fingerprints. Exclude graph outputs and volatile observations and preserve unresolved attribution.
- [x] #3 Verify changes, deleted inputs, stale and unverifiable reasons, scan exclusions, symlinks, path escape and relocation cases on isolated fixtures.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Independent dependency TASK-153 is complete. Prepare in an isolated copy during earlier selector runs. Model a read-only indexed snapshot of lexical files, kinds, link bindings and input bytes. Keep native reads and canonicalization at the engine boundary. Port discovery and default selection, capture and reobservation, saved input paths and verification. Exercise Rust and Blood side by side over portable isolated filesystem fixtures, including exclusions, relocation and stale or unreadable inputs. Integrate and verify separately in task order.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 697944d. Replaced an interrupted run after review found two missing fingerprint cases. All interrupted-run cleanup passed. Final development passed, Mac full headless setup 8.7s, compilation 579.8s, tests 826.4s, cleanup 49.7s, other 484.9s. Offline Linux setup 6.3s, compilation 31.7s, tests 73.4s and cleanup 0.4s. Pending live checks belong to TASK-151 and TASK-216.

Blood 0.0.26 substitution review (TASK-221)

Compare pkg/walk with the discovery snapshot on nested ignores, explicit targets, symlinks, non-UTF-8 names and denied directories. Preserve lexical bindings and visible failures. Use the walker only at the engine filesystem boundary.

Blood 0.0.28 substitution review (TASK-223)

Review std.path.anchor_in only for same-drive lexical anchoring. Preserve symlink confinement, linked-root identity and invalid-path rejection. Test stricter XML parsing against build descriptors with a BOM or malformed declarations.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added snapshot-based target discovery, selection, fingerprints, provenance and freshness. Regression coverage includes unreadable selected files and repeated directory link bindings.
<!-- SECTION:FINAL_SUMMARY:END -->
