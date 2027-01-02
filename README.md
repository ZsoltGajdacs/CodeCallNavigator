# CodeCallNavigator

A native Apple Silicon macOS app for exploring call graphs in C#, Java and
TypeScript repositories.

Select a repository, choose its projects, and generate a graph. Browse by project,
namespace, folder, architectural layer or method; follow callers and callees,
search classes and methods, and inspect source and relationship provenance.
Java and TypeScript methods also support function flowcharts. Initial C# flow
support is available with [documented limits](docs/function-flowcharts.md).

## Requirements

- Apple Silicon Mac; packaged builds require macOS 27.0+.
- For development, install Blood 0.0.30, Xcode command-line tools, Python
  3.12+ and Graphviz 16.1.2 (`dot` on PATH). The native adapters use the
  pinned SQLite and zstd sources from the Cargo registry cache. Rust and Cargo
  are needed to build the legacy reference application.
- For C#: .NET 11 plus the SDKs and reference packs your projects need.
- For Java: JDK 25, plus a working Gradle wrapper or Maven 3.9+/4 and the
  toolchains your projects need.
- For TypeScript: Node 24+ and project-installed TypeScript 5.9.x or 6.0.x.

Analysis can restore dependencies and compile source sets, including tests.
It does not run applications or test-execution tasks. Toolchains must already
be installed. Linux and Intel Macs are not currently supported.

## Install the app and agent plugins

Run `./install.sh` from this checkout and choose Codex, Claude Code, or both.
The installer downloads the latest stable release and installs the desktop app,
shared engine and MCP, and the selected user-level plugins. See
[installation and agent workflows](docs/agent-integrations.md).

## Build and run

The development launchers use the Blood rewrite. The released Rust app remains
available as a reference while the graph views are being ported.

```sh
./dev.sh                    # Build and launch Blood
./dev.sh --build-only       # Build the Blood CLI and desktop without opening a window
./optimized-dev.sh          # Build and launch optimized Blood binaries
./prod.sh                   # Build optimized Blood binaries without launching
./rust-reference.sh         # Build and launch the Rust reference for comparison
```

Blood keeps binaries under `target/blood/{dev,release}`, archives under `target/blood/native`
and reuses compiler stores across runs. These commands do not install a CLI
or create a DMG. See [local setup and launch options](docs/reference.md#run-the-local-app)
for first-run requirements and the dedicated Blood workspace.

## Use the app

1. Open a repository and select its .NET projects, Gradle/Maven builds or
   TypeScript configurations.
2. Generate the graph, then choose a grouping or search for a class or method.
3. Select an element to explore callers and callees. Double-click groups to drill
   down; use Back/Forward to retrace your exploration.

Drag to pan, scroll or pinch to zoom, and use Fit to frame the graph. Filters
control code visibility, relationship types and target resolution. Possible
targets and function references do not prove runtime execution.

Refresh manually after source or build changes. Failed or canceled analysis
preserves the last successful graph. **Clear cache** removes reusable inference
data while keeping that graph and navigation.

## Documentation

- [Install the `ccnavigator` terminal command](docs/cli-installation.md)

- [Detailed reference](docs/reference.md): controls, search, cache, build steps,
  analyzer behavior and toolchain-specific validation.
- [Standalone engine and CLI](docs/standalone-engine.md)
- [CLI-only MCP server and independent installation](docs/mcp.md)
- [Function flowcharts](docs/function-flowcharts.md)
- [Architectural layers](docs/architectural-layers.md)
- [Release and redistribution](docs/public-releases.md)

## Validation

```sh
./verify-changes.sh                             # Preview affected Blood checks
./verify-changes.sh --phase development --run   # Run affected Blood units
./verify-changes.sh --run                       # Run the selected Blood checks headlessly
./verify-changes.sh --desktop-only --run        # AppKit only, on an unlocked Mac
```

Blood compiler databases persist in `~/.cache/codecallnavigator/blood/`, separated
by checkout, SDK version and build purpose. Tests rerun even with a warm compiler.
The selector excludes Rust suites and Blood cases requiring a Rust reference
or analyzer. The latter remain registered for separate compatibility checks.
Blood test binaries stay under each run’s `target/verification/` directory.
For TypeScript worker checks set `CODECALLNAVIGATOR_TS_NODE_MODULES` to the
fixture dependencies and `CODECALLNAVIGATOR_TS59_NODE_MODULES` to the TypeScript
5.9 modules directory. The local fallback paths are
`target/verification/sdks/{ts60,ts59}/node_modules`.

Internal architecture, research, testing policy and maintainer runbooks live in
[Backlog documents](<.backlog/docs/doc-33 - Internal-documentation-index-and-migration-manifest.md>).
See the [verification runbook](<.backlog/docs/testing/doc-21 - Verification-prerequisites-and-operations.md#validation>)
for prerequisites and commands. Run outputs are retained under ignored
`target/verification/`; generated evidence is not checked in.

## License and feedback

Copyright (c) 2026 Zsolt Gajdacs. Licensed under [AGPL-3.0-only](LICENSE);
see [third-party notices](THIRD_PARTY_NOTICES.md) for bundled software.
Analyzing a repository does not change its license or require publication of
its source.

This personal project accepts bug reports and feature requests through the repository's issue forms.
Outside code and documentation submissions are not accepted; support is not
guaranteed. See [contribution policy](CONTRIBUTING.md),
[conduct policy](CODE_OF_CONDUCT.md) and [security reporting](SECURITY.md).
