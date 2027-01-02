# CodeCallNavigator for Codex and Claude Code

## Install or update

From the repository checkout, run:

```sh
./install.sh
./install.sh --agent both
```

Choose Codex, Claude Code, or both. The selected host must already be installed.
The installer downloads one stable release, verifies its checksums and installs
the CodeCallNavigator app, standalone engine, MCP server and selected plugins for
your macOS user. Use Python 3.12 or newer (set `PYTHON` to choose an interpreter).
The packaged desktop app requires Apple Silicon and macOS 27 or later. See
[release and redistribution](public-releases.md) for signing information.

Rerun the same command to update. Open a new local agent session after installing
or updating. The plugin supplies its own MCP registration and accepts the current
project on each tool call, so you can switch repositories without installing or
registering the plugin again. Normal host approvals apply.

The default app destination is `~/Applications/CodeCallNavigator.app`. The
runtime and local marketplace catalogs live in
`~/.local/share/codecallnavigator-suite/`. Run `./install.sh --help` for custom
destinations. An older release without the full suite will be rejected before
the installer changes any destinations.

## Use the skills

In the open project, ask the agent to use CodeCallNavigator to explain a
function's callers, show its flow, or assess the impact of a change. For explicit
invocation, select **Graph context** or **Graph change impact** in Codex,
or use `/codecallnavigator:graph-context` or
`/codecallnavigator:graph-change-impact` in Claude Code.

To create or refresh a graph, ask the agent to analyze the project. It can
discover supported build targets, mark the engine's defaults and ask you which
targets to use. You can also ask to use the defaults directly. Queries use saved
graphs and report freshness, generation and limits.

See the [shared graph context skill](../integrations/shared/graph-context.md),
the [shared change-impact skill](../integrations/shared/graph-change-impact.md)
and the [MCP tool contract](mcp.md).

## Develop the engine and MCP

Run `./scripts/install-dev.sh` to package and install the Blood CLI and
Blood MCP adapter under `~/.local/codecallnavigator-dev` or a custom
`--prefix`. This requires a prebuilt Rust language analyzer at
`target/release/codecallnavigator-rust-analyzer` or `--worker PATH`.
Packaging also uses offline `cargo metadata` with the worker lockfile and cached
crate sources to collect license notices. The desktop launchers use their own
checkout builds independently.

## Remove

Use each host's plugin management commands to uninstall CodeCallNavigator and
remove its installer-managed local marketplace. This also removes the plugin's
MCP registration. For a default installation, remove
`~/.local/share/codecallnavigator-suite/` after removing both host registrations.
If you also want to remove the app, remove `~/Applications/CodeCallNavigator.app`
and its adjacent `.CodeCallNavigator.suite-install` receipt. Keep project-local
graph directories if you want to retain the analysis.
