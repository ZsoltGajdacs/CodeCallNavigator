---
id: doc-23
title: Release maintenance and publication runbook
type: guide
created_date: '2026-11-16T07:06:00Z'
updated_date: '2026-12-02T16:36:20Z'
---
# Release maintenance and publication runbook

Migrated 2026-11-16 from `docs/public-releases.md` at project revision `13b0de13f3ddf904145f93119816c33b8a5b3e55`. This is the canonical internal documentation; public user and wire contracts remain under `docs/`.

## Automatic GitHub releases

Develop on the permanent `develop` branch. Open a `develop` → `main` pull
request and use GitHub's merge-commit option to preserve the original commit
messages and shared ancestry. Direct pushes to `main` are prohibited.

The [macOS release workflow](<../../../.github/workflows/release.yml>) runs when
the merge reaches `main`. It reads non-merge commit messages since the highest
published stable `vMAJOR.MINOR.PATCH` tag on main's first-parent history. With
no previous release, it starts from the Cargo version, currently `0.1.0`.

| Commit message | Version change |
| --- | --- |
| `fix: retain the selected target` | Patch |
| `feat(cli): add version reporting` | Minor |
| `feat!: change the CLI contract` or a `BREAKING CHANGE:` footer on a Conventional Commit | Major |
| `docs:`, `chore:`, `ci:`, other maintenance prefixes, or unprefixed messages | None unless marked breaking |

The largest change wins and a maintenance-only merge skips packaging. Breaking
changes bump major even before `1.0.0`. Do not push tags to schedule a release.
The workflow packages the event commit and queues release runs so they do not
write the same version concurrently. A later successful build includes changes
from a failed build since the previous published release.

The release job installs the pinned build prerequisites and runs the packager's
built-in checks, then publishes only after confirming the archives and their
checksums. Run repository verification before merging release workflow changes.
A maintainer can optionally dispatch `gh workflow run release.yml --ref main`
to package the Cargo baseline version and retain artifacts for seven days.

A successful release publishes the app ZIP, engine ZIP, complete matching source
archive, and `SHA256SUMS`. The app and engine report the version in the GitHub
tag, and the source archive records it in `RELEASE_VERSION` for rebuilds.

The separate publishing job owns the write token. It checks all archives,
uploads them to a commit-bound draft, creates the version tag at the packaged
commit, and publishes the draft. If upload or finalization fails, rerun the
failed workflow for that same commit to resume its draft. A different commit
cannot reuse that draft or tag. If an earlier release blocks a later one, rerun
the earlier release first, then rerun the entire later workflow to recalculate
its version. Already published releases are left intact.

## Prepare a release

Normal `python3.13 tools/package.py` creates a **local build**, not a complete
public release. For public downloads, use a committed checkout and:

1. Run the prerequisites and bootstrap commands in the README. Obtain the exact
   source archives listed in `tools/release-sources.lock.json` and place them in
   `vendor/release-sources/` with their recorded filenames. The release packager
   checks SHA256s; it never treats an upstream URL alone as a source offer.
2. Run `python3.13 tools/package.py --release`. It verifies pinned upstream
   checkouts/patches, builds the app and engine, collects notices, signs the app,
   and produces `dist/CodeCallNavigator.zip`, `CodeCallNavigatorEngine.zip`,
   `CodeCallNavigator-source.tar.gz`, and `SHA256SUMS`. Use `--engine-only
   --release` for an engine-only release. Cargo dependencies must be cached:
   source capture uses `cargo vendor --locked --offline`.
3. Inspect the source archive and extract/rebuild it as described below. Inspect
   `Contents/Resources/Licenses` in the app and `Resources/Licenses` in the engine.
   Check `codesign --verify --deep --strict dist/CodeCallNavigator.app`.
4. Publish the binary ZIPs, matching source archive and `SHA256SUMS` together in
   the same GitHub release. Keep the source available without charge for as long
   as the download is offered. Link the source archive explicitly in the release
   notes; GitHub's automatic source ZIP is insufficient because it omits vendor
   dependencies. Do not publish an older DMG beside a newer source archive.

`SOURCE_IDENTITY.json` inside the app identifies its project inputs. The external
`CodeCallNavigator.app.build.json` and engine `BUILD_SOURCE.json` bind the source
identity to packaged file hashes. The source archive preserves those build
manifests. `SHA256SUMS` binds the downloadable ZIPs and source archive together.
The app's manifest is external so creating it does not invalidate code signing.

The release gate rejects dirty/hidden source changes, mismatched build manifests,
missing or corrupt required dependency sources, unreviewed native dependencies,
and native source versions outside the source lock. Review source/license changes
when updating dependencies; do not update checksums just to bypass a failure.
