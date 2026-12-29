# Blood MCP adapter

This optional build runs the CodeCallNavigator MCP protocol over standard input and output.
It requires a separately installed CodeCallNavigator CLI. The adapter has no analyzer,
desktop, database or project dependencies. The release installer continues to use Rust.

## Build and install

Use Blood 0.0.26, Python 3.13 and the system C toolchain. From a source checkout,
fetch the locked dependencies and build the standalone adapter into a new directory.

```sh
(cd blood && blood pkg fetch && blood pkg fetch --frozen)
python3 tools/package_blood_mcp.py --output dist/BloodMcp
python3 dist/BloodMcp/install.py --prefix "$HOME/.local/ccn-blood"
```

With a prebuilt package, run its `install.py` directly. Choose a separate prefix
to keep the Rust adapter and your current agent settings intact. Supply the executable
paths explicitly in your MCP client. For example, start the server with

```sh
"$HOME/.local/ccn-blood/bin/codecallnavigator-mcp" --engine /absolute/path/to/ccnavigator
```

The same command accepts `--engine ccnavigator` if the intended CLI is first on
the client's PATH. Each tool call must supply its own absolute `project`.
The server negotiates capabilities at startup. Restart it after changing the CLI.
Use `--help` or `--version` without an engine to check the adapter installation.
See [the MCP tool contract](mcp.md) or the bundled `PROTOCOL.md` for tool arguments.

## Upgrade and remove

Stop the server and run the new package's installer with the same prefix to update.
To roll back, point the client at its previous adapter and CLI paths and restart it.
Remove the optional adapter with

```sh
python3 dist/BloodMcp/install.py --prefix "$HOME/.local/ccn-blood" --remove
```

The adapter installer leaves the CLI, saved graphs and agent registrations alone.
