# CodeCallNavigator for Codex

Install the plugin, standalone engine, MCP adapter and desktop app together with
`./install.sh --agent codex` from the CodeCallNavigator repository. The installer
selects the latest stable release and registers this plugin in a user-level
local marketplace. Its generated MCP manifest points to the installed runtime,
so one plugin serves all projects. Codex desktop support requires a native
acceptance run.

Open a new local Codex session in a project and invoke `$graph-context` for
graph exploration or `$graph-change-impact` for snapshot comparisons and impact
analysis. An example prompt is “Use graph-context to explain possible callers
of leaf.” For a project outside the active workspace, give its absolute path.
Keep the usual host approvals. The skill asks for a build selection when you
request analysis, and it can use engine defaults if you ask for them explicitly.

Bundled MCP calls obey the [Codex tool timeout](https://learn.chatgpt.com/docs/extend/mcp?surface=cli).
If a refresh times out, complete the analysis in the CodeCallNavigator desktop
app and then retry graph status in Codex.

Disable or remove the plugin through the host's plugin controls, or run
`codex plugin remove codecallnavigator@codecallnavigator-local`. Removing the
plugin also removes its plugin-provided MCP tools from new sessions.

For maintainers, `python3.13 tools/package_agent_integrations.py --host codex
--check` checks the generated skills and the MCP manifest template. The release
installer fills the manifest with the installed runtime paths before registration.
