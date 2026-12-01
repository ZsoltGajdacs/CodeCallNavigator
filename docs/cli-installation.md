# Install the terminal command

Extract the standalone `CodeCallNavigatorEngine` distribution, then run its
installer with Python 3.12+:

```sh
python3.13 /path/to/CodeCallNavigatorEngine/install.py
ccnavigator capabilities
ccnavigator --help
```

For a local build, first run `python3.13 tools/package.py --engine-only`, then
`python3.13 dist/CodeCallNavigatorEngine/install.py`.

The root `dev.sh`, `optimized-dev.sh` and `prod.sh` scripts also package and
install the latest CLI at the default prefix on every successful build. The
development scripts install it before launching the desktop application;
`dev.sh` retains its debug engine for the desktop and installs a release CLI.

The installer copies the complete distribution, including analyzer resources,
to `~/.local/share/CodeCallNavigatorEngine` and links `~/.local/bin/ccnavigator`
to its public executable. You can then delete the extracted download. The
language toolchains required for analysis must still be installed.

If `~/.local/bin` is absent from your PATH, the installer prints the exact
`export PATH=...` command to add to your shell configuration. It does not edit
shell configuration itself. Open a new terminal after updating that configuration.

## Rust analysis

Use a distribution whose `ccnavigator capabilities` output includes
`cargo_analysis`. The distribution includes the matching analysis worker. You
also need Cargo, the project's Rust compiler and standard-library sources, and
the target components and native build dependencies required by the project.
Macro expansion uses the procedural-macro server from the project toolchain
when available.

With rustup, install standard-library sources for the toolchain used by the
project by running this from the project directory:

```sh
rustup component add rust-src
```

For a non-default target, install its Rust standard library if the project
requires it. Check that Cargo picks up the intended toolchain in the project
directory before running [Cargo analysis](standalone-engine.md#rust-and-cargo).

## Custom prefix and updates

```sh
python3.13 /path/to/CodeCallNavigatorEngine/install.py --prefix /path/to/prefix
```

This installs the distribution under `PREFIX/share/CodeCallNavigatorEngine` and
the command under `PREFIX/bin`. Run without `sudo` for a user-owned prefix.

To update, run the new download's installer with the same prefix. It stages and
checks the new executable before replacing an installer-owned distribution.
If publication fails, it restores the previous installation. Unrelated commands
or distribution directories cause installation to stop without overwriting them.
Packages containing symlinks are rejected so the installed files cannot depend
on the extracted download. Official standalone distributions contain regular files.

Package names and the internal `codecallnavigator-engine` executable remain
unchanged. Existing desktop and MCP configurations continue to use that executable.
The terminal command exposes the same arguments, JSON contracts and exit codes.

## Removal

For the default prefix, remove the installer-created link and distribution:

```sh
rm "$HOME/.local/bin/ccnavigator"
rm -r "$HOME/.local/share/CodeCallNavigatorEngine"
```

For a custom prefix, use its corresponding paths. Project graphs, caches and
desktop application data are stored separately and are preserved.
