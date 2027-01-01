---
id: doc-39
title: Blood cloud development and macOS handoff
type: other
created_date: '2026-12-28T04:53:31Z'
updated_date: '2027-01-01T10:17:12Z'
---
## Start from develop

Clone with Git history and save the starting revision with `git rev-parse HEAD`.
Read AGENTS.md, blood/AGENTS.md and docs 37–38. Run `backlog instructions overview`
and follow the task guides. Follow milestone m-1 in dependency order. The five packages build. See doc-37 for the completed Mac acceptance of
TASK-151, TASK-216 and TASK-164.

## Linux setup

On a disposable Linux checkout, build once with network access from the root.

```sh
docker build -t ccn-blood -f tools/cloud/Dockerfile .
docker run --rm --init -it --network none -v "$PWD:/workspace" ccn-blood bash
git config --global --add safe.directory /workspace
base=$(git rev-parse HEAD)
./verify-changes.sh --phase cloud-unit --run
./verify-changes.sh --phase cloud --base "$base" --run
```

Use --init so the container reaps orphaned compiler descendants during process cleanup checks. The headless bootstrap validates the selected compiler adapters without downloading Rune. The bind mount is writable. Use a disposable clone, without credentials or
private data. The image includes tools, the reference dependency cache and the 18 frozen packages in blood/package.lock. Rebuild images from before TASK-195 to include the UI and SVG dependencies. For a hosted shell without Docker,
use the packages in tools/cloud/Dockerfile, Python 3.13 and a virtual environment.
Run `python -m pip install --require-hashes -r requirements-verification.txt`,
then `bash tools/setup-blood-environment.sh` and apply its printed PATH export.
Before going offline, run `(cd blood && blood pkg fetch && blood pkg fetch --frozen)`.
Check any new native FFI dependencies during online setup. A read-only compiler store alone does not prevent dependency downloads. Verify offline operation with networking disabled.
Keep BLOOD_PKG_CACHE outside the checkout and set it explicitly if using a nondefault package cache.
Rebuild the container after SDK, manifest or lock changes. A compiler database belongs to one workspace. Keep only the package cache shared between independent workspaces.
The installer verifies Linux arm64 or x86_64 Blood 0.0.30 and Backlog 1.55.3
downloads. Linux arm64 requires Clang 18 or newer. Set BLOOD_CC to the compatible binary if clang is older. Keep the SDK and std-store together. Use a fresh BLOOD_INSTALL_DIR
to reinstall. Network is needed for setup and Git synchronization.

## Verification scope

Cloud-unit selects Blood unit components. Cloud adds Blood integration
components including five frozen compiler builds. Both run on a clean tree.
The workflow uses Ubuntu ARM64. Prefer native ARM64. On x86_64 the CPU must support the Blood binary. An emulated x86_64 CPU on Apple Silicon rejected the SDK with a CPU ISA error. Inspect the selected checks with
`./verify-changes.sh --phase cloud --format json`. The image supplies Rust 1.100.0 for the headless references, Node 24 with the TypeScript dependencies and the .NET 11.0.101 SDK. Docker seeds the NuGet cache and a bare mirror of the pinned CallAtlas revision. The selector bootstraps the checkout with the recorded patch and builds the adapter offline. Rebuild the image when the analyzer lock or patch changes.

On a direct host, match the Node modules in tools/cloud/Dockerfile and set CODECALLNAVIGATOR_TS_NODE_MODULES to their directory. Set DOTNET_ROOT to the SDK installation and include it on PATH. Run `python3 tools/bootstrap.py --adapters-only --language csharp` online to prepare that checkout.

For paired Blood worker checks use the primary compiler from `tools/cloud/Dockerfile` (TypeScript 6.0.3 with React 19, Next 16, `@types/react@19.3.4` and `@types/node@24.19.5`). Install the second compiler with `npm install --prefix target/verification/sdks/ts59 --ignore-scripts --no-audit --no-fund --save-exact typescript@5.9.3`. Set `CODECALLNAVIGATOR_TS59_NODE_MODULES` when the secondary node_modules directory is elsewhere.

For the paired Rust analyzer checks, install `rust-src` for the active Rust 1.100 toolchain. Preload `cargo fetch --locked --manifest-path tools/rust-analyzer/Cargo.toml` and `cargo fetch --locked --manifest-path fixtures/rust-routes/Cargo.toml` before going offline. The selector builds the locked analyzer and stages a private copy for Blood.

Before offline dispatch verification, run `dotnet restore fixtures/mediatr-dispatch/MediatRDispatch.sln --locked-mode -p:NuGetAudit=false` with the pinned SDK to preload the MediatR packages.

The selector builds an isolated standalone Blood CLI in the integration workspace. Both installed command names resolve their packaged analyzers relative to the executable. The distribution includes the frozen Blood package lock, analyzer lock and runtime notices. With the verified adapters and locked release analyzer already built, use `python3 tools/package_blood.py --output target/verification/blood-cli` to create a fresh local distribution. Choose an unused destination. Run `bin/ccnavigator capabilities` there to check the contract.

On macOS the integration plan replays the registered Rust desktop and MCP consumer tests with the packaged engine and resource paths. It verifies the executable digest before launching the consumers. Run the normal selector for this check. Cloud covers the standalone package and compiler checks only. The native application still ships the Rust engine.
Java builds use JDK 25, Maven 3.9 or 4 and the Gradle wrapper in fixtures/gradle. Set JAVA_HOME to the full JDK and add its bin directory to PATH. The image seeds Gradle dependencies and a mirror of java-callgraph2. CODECALLNAVIGATOR_MAVEN_SEED points to the fixture repository that the Maven launcher copies into a fresh verification cache. For a direct host, run `python3 tools/bootstrap.py --adapters-only --language java` while online, then `tools/verification/maven-bin/mvn -f fixtures/maven/reactor/pom.xml test-compile`. Rebuild the image when the Java adapter locks, wrapper or fixture dependencies change.

Warm the remaining Java compiler fixtures on a direct host before disconnecting. Run `for project in java-duplicates reactive-inventory spring-events jax-rs; do tools/verification/maven-bin/mvn -f "fixtures/$project/pom.xml" test-compile || exit 1; done` from the repository root. The image does this when it prepares the Maven cache.

On a direct host, install the same Rust toolchain and prime Cargo while online.
From the root use a temporary standalone copy of the core and engine manifests with the
workspace lock. The selector checks that the pruned package versions, sources
and checksums match the workspace before building offline.

```sh
(
  set -eu
  scratch=$(mktemp -d)
  trap 'rm -rf "$scratch"' EXIT
  for crate in codecallnavigator-core codecallnavigator-engine; do
    mkdir -p "$scratch/$crate/src"
    cp "crates/$crate/Cargo.toml" "$scratch/$crate/"
  done
  cp Cargo.lock "$scratch/codecallnavigator-engine/"
  cd "$scratch/codecallnavigator-engine"
  touch ../codecallnavigator-core/src/lib.rs src/lib.rs src/ccnavigator.rs
  cargo fetch
)
```

Use redistributable fixtures. Never upload local stores, raw evidence, SDK
caches, signing keys or private source. See experiments/blood/README.md for
the three independent macOS prototypes.

Record base and head, results and remaining checks. On an unlocked Mac with
doc-21 prerequisites run `./verify-changes.sh --base "$base" --run` against
the original base. Record any deferred C# desktop, saved flow comparison or
expansion checks on the owning task until they pass on a Mac. Run Metal, visual and performance
acceptance on comparable hardware. A Linux pass cannot establish native parity.

## TASK-195 control verification

The Linux phases exercise the UI scene and editor tests headlessly. The staged desktop consumer and CLI use the non-graphical subset of the lock. The Linux appearance fallback is fixed to light. Only the Mac final selector checks Rune and Blood Metal output and the AppKit accessibility tree. For a locked desktop, keep the current controls probe under target/verification/blood-controls with the packaged application for the desktop-only retry. Pass the original --base to include the Blood gate when retrying full or UI changes. The retry checks the probe fingerprint and never rebuilds it.
