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
- To build the app: Rust/Cargo, Xcode command-line tools, Python 3.12+ and
  Graphviz 16.1.2 (`dot` on PATH).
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

```sh
./dev.sh             # Bootstrap, build and launch
./optimized-dev.sh   # Launch with release optimization
./prod.sh            # Package the app, ZIP and DMG in dist/
```

The scripts default to Python 3.13; set `PYTHON=python3.12` to use another
installed Python 3.12+ interpreter. Each script cleans Cargo artifacts before
building, so every run performs a full Rust rebuild. Local packages are ad hoc
signed and are not notarized.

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
./verify-light.sh   # Small changes with minimal production-code effect
./verify-full.sh    # Complete runtime/analyzer/benchmark/package verification
```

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
