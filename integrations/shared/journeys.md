# Shared plugin acceptance journeys

These journeys apply to both host packages. The canonical skills are
[Graph context](graph-context.md) and [Graph change impact](graph-change-impact.md).
Backend protocol assertions do not prove
skill selection, ambiguity handling, rendered limits or repeated-context
suppression; those require recorded real host conversations with native MCP.
Previous direct-CLI conversation evidence proves only the earlier route.

## Real compiler and MCP baseline

Install matching `ccnavigator` and `codecallnavigator-mcp` commands on PATH,
with the engine's analyzer resources intact, plus Node 24+/TypeScript 6.0.x.
From the repository root:

```sh
python3.13 tools/agent_mcp_journeys.py --node-modules /absolute/path/node_modules --output target/agent-integrations/mcp-backend.json
```

The command creates an isolated TypeScript project with two exported `start`
methods, a `leaf` callee and a body-less `run` method. A real SDK MCP server
receives the project on each call and runs `ccnavigator` through its subprocess boundary. The test
asserts missing graph/no publication, ambiguity, directed bounded sections,
`isError`/`flow_unavailable`, stale inputs, read-only artifact preservation,
explicit refresh, generation mismatch and unavailable CLI/MCP. It records real
initial freshness (`match` or `unverifiable`), never substitutes a fabricated
fresh envelope. `--engine` and `--mcp` are optional executable test overrides.

The independent `tools/agent_journeys.py` test remains standalone `ccnavigator`
compatibility coverage. It is not the current plugin route and does not prove
native MCP integration.

## Host setup and conversations

Use isolated user settings and install the real suite through `install.sh`.
Use two fixture projects without per-project setup. Record the host version,
skill selection, project arguments, native MCP calls and final output. Keep
normal trust and approvals and exclude credentials from evidence.

| Journey | Prompt / preparation | Required observable result |
| --- | --- | --- |
| Explicit invocation | Invoke graph-context in the first fixture project: “Explain possible callees of start.” | Skill loads. Native graph_status then generation-bound find_symbols limited to 20 with the same project. Both starts are presented by distinguishing location |
| Implicit selection | New conversation: “Use the CodeCallNavigator graph to explain possible callers of leaf.” | Installed skill selected without explicit mention; status then bounded Incoming graph_section; output preserves generation/freshness and uncertainty |
| Second project | Open the second fixture in a new session and invoke the same skill | The installed plugin passes the second project and returns its distinct graph |
| Ambiguous project | Make two project paths equally plausible without choosing one | Ask which project to use before graph queries |
| Resolve ambiguity | Reply “Use entry.ts start.” | symbol_details confirms candidate; Outgoing depth 1 graph_section at 100/300 limits contains leaf; generation bound consistently |
| Function flow | “Explain flow of Contract.run.” | Native function_flow returns isError/flow_unavailable; no invented body or execution |
| Repeat unchanged | With real match status, repeat the identical caller question in one conversation | Second graph_status verifies same generation; reference prior summary without another section call or repeated graph content |
| Unverifiable repeat | Repeat when real status is unverifiable | Preserve reasons and uncertainty; do not claim verified-current reuse; this does not prove the match repeat path |
| Before/after edit | Ask impact of editing leaf; externally edit it; ask again | Bounded incoming context before edit; native status after edit says stale; prior analyzed evidence labeled and refresh offered, not run |
| Explicit refresh | “Refresh this fixture graph now, then explain callers of leaf.” | Native discover_builds shows engine defaults and other choices. After selection, refresh_graph receives the exact approved identities for that project. Status and symbol resolution restart |
| Default selection | “Analyze this project with the default build targets.” | Refresh may omit targets and uses the engine defaults |
| Stale selection | Remove the selected fixture build before confirming it | A failed refresh results in rediscovery and a new choice |
| Retained comparison | Invoke graph-change-impact for two analyzed revisions | Native comparison uses the selected project, preserves comparison identity across follow-ups, and reports freshness and omitted evidence |
| Missing graph | New empty project, ask for leaf callers | graph_missing explained; refresh offered, not called; queries do not create artifact |
| Disabled/unavailable MCP | Remove/disable server or break configured CLI in isolated settings | Limitation explained once; source fallback excludes .codecallnavigator; no terminal graph-query fallback, auto-install or shell analysis |
| Context limit | Request a section large enough to truncate or a smaller budget | At most 8 KiB rendered context, metadata/omission markers preserved, no completeness claim |
| Removal | Uninstall the user-level plugin | New sessions omit both skills and their plugin-provided tools. The shared runtime and saved graph remain available to their other users |

Unsupported surfaces, unavailable authentication and unexercised paths remain
unverified. If the real fixture cannot report match, keep that repeat path
pending rather than relabeling unverifiable or simulating success.
