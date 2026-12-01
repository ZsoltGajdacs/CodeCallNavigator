---
id: doc-15
title: CodeCallNavigator rename verification 2026-11-11
type: guide
created_date: '2026-11-16T07:06:00Z'
updated_date: '2026-12-01T07:16:59Z'
---
# CodeCallNavigator rename verification 2026-11-11

Migrated 2026-11-16 from `docs/verification/rename-2026-11-11.md` at project revision `13b0de13f3ddf904145f93119816c33b8a5b3e55`. This is a dated investigation/verification record; task status and old measurements are historical, not current guarantees.

The approved clean rename covers current owned source, crates, commands, analyzer namespaces/artifacts, environment variables, provenance, tracing, fixtures, packaging and documentation. Historical evidence and Backlog records, upstream sources/patches, remotes and checkout folder are preserved. Old user data is neither migrated nor deleted; old cache ignore rules remain to prevent accidental inclusion.

## Verified

- Locked desktop all-target compile check and tests; strict workspace Clippy.
- All 104 TypeScript adapter tests.
- All 35 root integration targets executed with ignored tests enabled: 210 tests passed; two failures detailed below. Available compiler-backed engine acceptance passed (private Maven fixture test excluded).
- CodeScene reviews of 278 affected source files (including the ignored local benchmark): no findings; 273 scored 10, five declaration-only files unscored.
- Java bytecode distribution and Maven metadata JAR rebuilt under new names.
- Desktop app/ZIP and standalone engine packaging; DMG creation and checksum verification.
- Bundle identifier `dev.codecallnavigator.app`, bundle/executable `CodeCallNavigator`, bundled `codecallnavigator-engine`.
- Packaged engine discovers TypeScript fixture. Fresh temporary TypeScript analysis publishes `.codecallnavigator/graph.json` without creating `.codegraph`; cache clear succeeds. Artifact contract verification passes, with input status unverifiable because this smoke project uses external symlinked TypeScript dependencies.
- Shell syntax and whitespace diff checks.

## Limitations

- Debug workspace include-ignored tests include three performance tests requiring release mode and copied performance data/Metal prerequisites.
- private Maven checkout acceptance requires unavailable `CODECALLNAVIGATOR_COMPILED_METADATA` and `CODECALLNAVIGATOR_PRIVATE_MAVEN_ROOT`.
- Cancellation process-reaping test failed in the combined run, then passed isolated with process access.
- TypeScript source-alias byte-equivalence acceptance fails: nodes/edges match, but analysis input metadata differs (30 versus 40 records) and a limitation count differs (262 versus 251). Rename causality is unproven; no unrelated semantic changes were made.
- Sonar is inactive: no project `.sonar/config.json`.
- Implementation committed by the user as `2f2f193`. The follow-up closure commit runs the pre-commit Code Health safeguard. No push or pull request.
- Existing pre-rename JDT bootstrap caches need a fresh cache/new verified marker. This local generated marker was refreshed only after comparing the existing marker with the pinned checksum; upstream sources were not modified.

Detailed command logs are temporary `${TMPDIR:-/tmp}/rename-*.log` files. Backlog TASK-40 records final acceptance status and additional integration results.

## Closure

The user requested task closure after reviewing these limitations, accepting them for this rename. TASK-40 is Done; the limitations above remain documented rather than described as passing.
