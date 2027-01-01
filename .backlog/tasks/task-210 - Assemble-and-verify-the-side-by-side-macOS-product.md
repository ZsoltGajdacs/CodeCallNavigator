---
id: TASK-210
title: Assemble and verify the side-by-side macOS product
status: To Do
assignee: []
created_date: '2026-12-27T19:06:36Z'
updated_date: '2027-01-01T09:59:37Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-208
references:
  - tools/package.py
  - tools/ci/release.py
  - .github/workflows/release.yml
  - docs/public-releases.md
  - docs/agent-integrations.md
ordinal: 230000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The complete Blood distribution must coexist with Rust and support independent removal before any cutover.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Build isolated dev, optimized, app, ZIP, DMG, CLI and companion install paths with matching resources, Graphviz libraries, licenses, checksums and signing. Verify clean launch outside the checkout and without developer PATH dependencies.
- [ ] #2 Exercise copied profile import, saved navigation and graph reads, update, independent uninstall and rollback with both products present. Protect user projects, global CLI selection, caches and plugin configurations.
- [ ] #3 Check release workflow and version calculation against develop to main policy using dry runs. Review source, history, fixture archives, native dependencies, notices and redistribution privacy. No publication or default switch.
- [ ] #4 Verify the UI entry point links the headless desktop package and launches the bundled engine through desktop. Confirm the CLI and MCP installations work without either desktop package or native UI resources.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Consider Ffi.archives for redistributable native libraries only after validating per-target hashes, offline packaging, framework linkage, licenses and rollback on a clean host. Keep build-time downloads outside app startup.

Blood 0.0.30 first-party migration (TASK-224)

Verify the 0.0.30 Ffi.links target selection, first-party lock provenance, native notices, offline packaging and rollback on a clean host.
<!-- SECTION:NOTES:END -->
