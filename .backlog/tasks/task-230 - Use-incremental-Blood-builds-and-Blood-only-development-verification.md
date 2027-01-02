---
id: TASK-230
title: Use incremental Blood builds and Blood-only development verification
status: Done
assignee:
  - '@codex'
created_date: '2027-01-02T06:37:35Z'
updated_date: '2027-01-02T10:04:09Z'
labels:
  - blood
  - tooling
dependencies: []
ordinal: 249000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make Blood the everyday development target while preserving one Rust reference launcher.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Development scripts build and launch Blood with one explicit Rust reference launcher.
- [x] #2 Selector reports and executes only applicable Blood tests without Rust application checks.
- [x] #3 Retain Blood compiler artifacts across runs and document the workflow.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Trace launcher, selection and artifact ownership and capture baseline failures. 2. Switch development launchers to Blood and preserve a single Rust reference entry. 3. Restrict selection and native retries to Blood and retain incremental outputs. 4. Update guidance and verify actual plans, builds and reuse.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Baseline dev launchers cleaned Cargo and the desktop retry selected Rust gates. Replaced launchers and retained rust-reference.sh for comparison. Audited 161 declared reference cases and corrected 29 overbroad labels. Selector now runs 60 independent Blood cases and the native controls gate for broad changes. Preserved parity registrations outside the selector. Retained compiler databases, native archives and Blood build outputs. Temporary fixtures and child processes still have owned teardown. Installed pinned verification dependencies in ignored directories. Both Blood profiles built, repeated builds reused caches, and the dev launcher created workspace and presentation tables in an isolated database after correcting the filename. A first full run passed 18 unit and 42 integration cases but repeat font bootstrap hit Git abbreviation drift. Confirmed byte-identical patch at the recorded eight-digit width, corrected bootstrap and reran development checks. CodeScene passed after refactoring. No project Sonar configuration.

Final selector changes-6hw58yvt matched all 60 planned case IDs to execution and had no Rust runner, replay, worker or reference builds. All 18 unit and 42 integration registrations passed. First integration compilation stage fell from 141.099 s to 8.206 s on repeat with compiler and native cache changes. The previous run retained its Blood outputs. Verified dev startup with the local CLI and both SQLite workspace tables. Eight offscreen header checks passed. The Mac was locked before the five live modes, so the selector returned incomplete (44/45 stages), with 23.288 s compilation, 5.414 s setup, 92.871 s testing, 2.321 s teardown and 1.261 s other. Retry via ./verify-changes.sh --desktop-only --run after unlocking. Rust launcher syntax checked only because Cargo is unavailable. Separate developer prefix installation untested.

Per user direction, CodeScene Code Health and safeguards are optional and run only on explicit request. This project rule overrides the shared task-loop requirement. Verified the selector has no CodeScene prerequisites or stages. Earlier results are historical only.

The user requested completing the unlocked Mac retry. The current headless-first workflow supersedes the earlier five-mode retry. Commit 94b897f routes dev.sh to tools/dev_blood.py and keeps rust-reference.sh as the sole Rust launch script. The default Blood run passed 19 stages and the matching desktop-only run changes-mo00i5ic passed access, shell and lookup-access with cleanup and no deferrals. The Rust launcher remains a manual reference. Cargo was unavailable for a Rust launch.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Switched everyday development to incremental Blood builds and selected Blood checks. Retained a manual Rust reference launcher and documented the locked-Mac workflow. Verified the Blood launch, compiler cache reuse and full headless and desktop gates. Rust launcher validation covered shell syntax only.
<!-- SECTION:FINAL_SUMMARY:END -->
