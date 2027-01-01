# Blood MCP adapter

This optional build runs the CodeCallNavigator MCP protocol over standard input and output.
It requires a separately installed CodeCallNavigator CLI. The adapter has no analyzer,
desktop, database or project dependencies. The release installer continues to use Rust.

## Build and install

Use Blood 0.0.30, Python 3.13 and the system C toolchain. From a source checkout,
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

## Try Blood with an existing library

Keep the Rust installation and the original graph library in place. Stop all
writers, including desktop clients, watchers and agent servers. Copy the entire
library to a fresh directory outside the original. Include the catalog,
sidecars, objects and snapshots. Avoid hard links and keep the project checkout
at the same path. On macOS, for example, with the default library location,

```sh
trial=$(mktemp -d) &&
cp -R "$HOME/Library/Application Support/CodeCallNavigator/graphs/v1" "$trial/graphs" &&
export CODECALLNAVIGATOR_GRAPH_LIBRARY="$trial/graphs"
```

Check that the copy succeeded. Set that same absolute library path in the
agent server's environment and select the Blood adapter and CLI explicitly.
Call `graph_status` before refreshing. Use the returned generation to query
saved symbols and source. After a successful refresh, restart the server and
check the new generation and any saved comparisons. A failed refresh should
leave the last good generation readable. Check freshness separately because
the files on disk may have changed.

To roll back, stop the trial processes, restore the original library setting
(unset it if using the default), and restart with the previous Rust paths.
Changes made to the trial library stay there. Switching libraries does not
undo edits in the project checkout.

## Distribution

These are development packages. Keep their licenses and notices with them.
For redistribution, supply the matching project source, build scripts, patches
and dependency sources required by the licenses. The frozen Blood lock and
JSON-RPC notice identify the adapter inputs. The CLI carries its analyzer and
native dependency notices separately. Neither package alone supplies the
complete corresponding source.
