---
id: TASK-224
title: Upgrade the five packages and prototypes to Blood 0.0.30
status: To Do
assignee: []
created_date: '2027-01-01T09:58:44Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-223
references:
  - blood/workspace.blood
  - tools/verification/blood_boundaries.py
  - tools/verification/blood_build.py
  - https://github.com/anomalyco/blood/releases/tag/v0.0.30
ordinal: 243000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The local SDK is ahead of the repository pin. Align the workspace, three experiments, bootstrap, verification and distribution while keeping the five-package boundaries and the working Rust reference. See doc-38 for isolated migration findings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Pin 0.0.30 with verified macOS and Linux archives, enforce compatible Clang versions on ARM64 and refresh first-party locks and notices. Verify all resolved Blood packages, including transitive and test dependencies, come from approved Anomaly sources.
- [ ] #2 Migrate YAML parsing and supported Ffi.links declarations together with the manifest checker, negative dependency tests and packaging helpers. Preserve per-platform grants and symbols.
- [ ] #3 Check all five entry points and prove independent production builds. Retain the desktop command as a separate root where required. Remove redundant workspace staging only with equivalent isolation and verification.
- [ ] #4 Run the final selector from the pre-upgrade revision and the Linux handoff checks. Record package, native and rollback evidence in docs 37 and 38. Leave TASK-220 closed.
<!-- AC:END -->
