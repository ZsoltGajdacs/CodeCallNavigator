# Standalone graph engine

The public terminal command is `ccnavigator`, available on `PATH`. It exposes
the same command and JSON contracts as `codecallnavigator-engine`; the latter
remains the internal executable used by desktop and MCP clients. The standalone
engine package includes both binaries beside the same analyzer resources.
The agent skills use the independent [MCP adapter](mcp.md), configured for an
explicit project and invoking `ccnavigator` from PATH without a binary path.

Run the standalone package's `install.py` to expose the command in your terminal.
See [installation, updates and removal](cli-installation.md) for default and
custom-prefix instructions.

See the [external consumer contract](graph-contract.md) and its
[JSON Schema](graph.schema.json) for compatibility and input verification.
The [public CLI query interface](cli-queries.md) provides bounded graph queries,
source/flow data and generation-bound snapshots without running analysis.
Its optional `flow_comparison` operation reads selected before/after charts and
captured source from the local graph library, retaining exact endpoint
digests and explicit per-side availability. It uses the same comparison binding
as `compare`, with exact stable-ID correspondence and an explicit manual
counterpart option; see the [saved-revision contract](cli-queries.md#saved-revision-function-flows).

## Project artifact and Git history

```sh
ccnavigator discover /checkout
ccnavigator analyze --project /checkout backend/pom.xml frontend/tsconfig.json
ccnavigator graph-path --project /checkout
ccnavigator watch --project /checkout backend/pom.xml frontend/tsconfig.json
ccnavigator clear-cache --project /checkout
ccnavigator compare --project /checkout --base HEAD~1 --head WORKTREE
```

With no explicit targets, analysis selects the same default builds as discovery.
Each successful analysis saves a version-2 bundle in the local graph library.
The `graph.json` manifest references immutable Zstandard-compressed structure and
function-flow objects in the library's shared `objects/` directory. Publication
atomically updates the working-graph reference. Failed or cancelled analysis
preserves the current generation. Each checkout and project keeps its current
and previous generations. Active readers keep captured object handles.
Use `graph-path` to locate a project's current manifest without running analysis.

Structure contains nodes, relationships, entry points, diagnostics, architecture,
analyzed source snapshots and analysis provenance. Flows contain function bodies
and control-flow inventories. Both preserve stable symbol references, certainty,
provenance and ordered control flow. Compression is deterministic Zstandard level
9. The manifest's exact-byte BLAKE3 digest identifies the complete generation.
Treat both objects as project source information when sharing them.

Ordinary navigation loads only structure. Flow queries load the flow inventory on
demand within a CLI session; it can be explicitly released and loaded again. The
desktop releases hidden flow inventory and presentation caches after 60 seconds
without a visible flow view. The CLI owns no idle timer.

Populate the library by running analysis again after upgrading from repo-local
storage. Compare resolves Git refs locally and opens the corresponding verified
library graphs. Full comparison includes flows and uses saved bundles without
checking out, fetching, or compiling a revision.
Exit status is 0 for equality, 1 for changes and 2 for operational/schema errors.

### Rust and Cargo

Discovery lists standalone Cargo packages and workspaces by their `Cargo.toml`
paths. A workspace is the default build when Cargo reports its members. Pass a
member's manifest explicitly to analyze that package. Cargo is the supported
Rust build system.

```sh
ccnavigator discover /checkout
ccnavigator analyze --project /checkout --cargo-feature web Cargo.toml
ccnavigator watch --project /checkout --cargo-no-default-features --cargo-feature web Cargo.toml
ccnavigator prepare-snapshot --project /checkout --revision main --target Cargo.toml --cargo-target aarch64-apple-darwin
```

Repeat `--cargo-feature NAME` for multiple features. With no Cargo options, the
engine uses Cargo defaults and the project's configured target. Options apply
to the selected Cargo builds, including when discovery chooses the builds
automatically. The desktop analysis confirmation and MCP accept the same
settings. Analysis saves the selection so automatic refresh can reuse it.

Rust graph queries use the same Project, Entry Points, Boundaries, flow, and
Compare operations as other languages. Cargo binary starts and supported
statically resolved Axum and Actix Web routes supply entry points. Runtime
routing and indirect or FFI calls can have unresolved targets.

Working analysis uses Cargo's normal lockfile behavior. A verified Rust revision
snapshot requires a committed `Cargo.lock` and locked dependency resolution.
When build-script or procedural-macro inputs cannot be fully attributed, the
working graph can still be available with a verification limitation. Use
`snapshot-status` to list verified variants and pass their IDs to Compare.
See [Rust installation requirements](cli-installation.md#rust-analysis).

### Build evidence for language adapters

An adapter supplies one evidence record per selected target at the engine's
preparation and extraction boundary. The adapter owns toolchain evaluation,
source and project membership, alias and dependency resolution, and proof that
analyzed generated products belong to the current build. Record exact consumed
paths and their fingerprints, including explicit absence probes. Report the
path and reason for a consumed input whose origin cannot be established.
Record broad directory watches for refresh scheduling separately.

The engine validates shared input consistency, checks tracked inputs against
Git, and incorporates resolved dependency and generated-product fingerprints
into the variant identity. If any selected target has an attribution gap,
ordinary analysis can publish a working graph with a diagnostic. Preparing
a verified snapshot requires evidence from every selected target.

Implement the evidence contract in the new language adapter and wire it into
the engine's explicit dispatch. If an external analyzer supplies the evidence,
version that capability and package the matching resource with the engine.

### Local snapshots across worktrees

When a successful analysis verifies its inputs against the Git commit, the
library registers the same bundle as a commit snapshot. Linked worktrees of the
same clone share these snapshots. Analysis with edited or unverifiable inputs
saves a working graph and reports why commit attribution failed. Select
`WORKTREE` in Compare to use the current working graph.

```sh
ccnavigator snapshot-status --project /checkout --revision main
ccnavigator prepare-snapshot --project /checkout --revision main --target backend/pom.xml
ccnavigator compare --project /checkout --base main --head WORKTREE
ccnavigator impact-preview --project /checkout --base main
```

The [changed-symbol impact preview](cli-queries.md#changed-symbol-impact-preview)
uses one retained baseline to map changed lines and follow recorded callers
before a head graph has been analyzed.

The library defaults to `~/Library/Application Support/CodeCallNavigator/graphs/v1/`
on macOS and `$XDG_DATA_HOME/CodeCallNavigator/graphs/v1/` on Linux, with
`~/.local/share` as the default XDG data directory. Set
`CODECALLNAVIGATOR_GRAPH_LIBRARY` to an absolute path to use another library.
Snapshot status shows the clone's directory and available variants. Verified
manifests live under
`repos/<clone-key>/commits/<full-sha>/<project-key>/<variant-id>/graph.json`.
The library deduplicates compressed objects and limits evictable history to
2 GiB. Current and previous working graphs are protected from eviction.

Preparation is explicit. It analyzes the requested commit in a temporary
detached worktree, using the local analyzer and build tools. Omit
`--target` to use the revision's default build selection. Targets are paths
within the selected project at that revision. TypeScript preparation can reuse
installed `node_modules` from the calling worktree. The effective build targets,
analyzers, and observed dependencies contribute to the snapshot identity. Pass
`--base-snapshot` or `--head-snapshot` to select a specific variant.

Paths use `@repo/` relative to the output-owning project. Add repeated
`--root NAME=PATH` mappings for project-owned sources outside that root; use the
same logical names in every checkout. Absolute checkout paths, temporary paths,
fingerprint observation times and performance metrics are excluded from the
artifact. Toolchain versions and input observations are runtime report data.
Reproducibility assumes equal sources, dependencies, selections and toolchains;
generator output changes remain observable rather than being silently masked.

Named exported identities use logical ownership and compiler signatures.
TypeScript adds enclosing declaration and callable role; anonymous functions use
token fingerprints that ignore trivia and deterministic sibling disambiguation.
Java lambdas use source fingerprints where source-to-bytecode attribution is
unique. Ambiguous same-line or overlapping lambdas, local/anonymous type owners
and missing debug locations retain native IDs with a stability diagnostic; exact
correlation is tracked by TASK-32. Editing anonymous bodies may change their
identity. Native analyzer bindings
remain intact internally. All flow and entry references use the same exported
mapping. Collisions and unmapped owned paths reject publication.

Generated graph, lock and temporary publication files are not analysis inputs.
`.codecallnavigator/layers.yml` remains configuration; changing it is still detected.
The desktop SQLite store is a derived cache for navigation and recovery, not the
canonical graph history.

## Executables and process protocol

Build just the engine with `cargo build --locked -p codecallnavigator-engine --bin
codecallnavigator-engine`; it does not compile Rune or WGPU and does not need Graphviz.
`python3.13 tools/package.py --engine-only` creates a relocatable
`dist/CodeCallNavigatorEngine` with matching analyzer resources. Normal app packaging
includes that engine beside the desktop executable. The analysis toolchains and
project dependencies documented in the main README are still required.

Development can select `CODECALLNAVIGATOR_ENGINE` explicitly. `CODECALLNAVIGATOR_RESOURCES`
selects an analyzer resource root when validating a frozen distribution.
Executable and adapters must come from the same revision.

The desktop uses the version-2 `serve-once` newline-delimited JSON protocol.
Runtime observations and metrics travel separately from the artifact. The client
verifies the protocol version and artifact digest before caching the result.
Cancellation or a disconnected client stops analysis and its owned subprocesses.

Analysis requests may negotiate `"failure_version":1` to receive a typed `code`
on `failed`: `busy`, `inputs_changed`, `generation_changed`, `cancelled` or
`failed`. Requests omitting this field retain the existing message-only failure
envelope. Unknown failure versions are rejected before analysis. Optional
`expected_generation` binds an analysis request to the current canonical digest;
the engine checks it while holding the analysis lock, before build preparation.
A mismatch reports `generation_changed` without replacing the artifact. Manual
analysis omits this precondition.

`analyze` and `prepare_snapshot` accept an optional `cargo` object with
`features` (an array of names), `no_default_features` (a boolean), and
`target_triple` (a string). Omitted fields use Cargo defaults. For clients that
already have an exact selection, the same object may be attached to an
individual Cargo target. An invocation-wide `cargo` object supplies the settings
for all selected Cargo builds.

A typed `failed` event may also include `target` when the engine can attribute
the failure to a single selected build. It contains the build identity
(`target.path` and `target.kind`), its failing `phase` (`preparation`,
`compilation`, `extraction`, or `validation`), and an optional `logs` directory.
The same optional object appears on failed continuous activity. A failure
leaves the last published graph available, if one exists.

The CLI advertises `analysis_failure_version` in `capabilities`. An analysis
request using failure version 2 may receive an additional `details` object.
Automatic refresh can include the same object on failed activity. The origin is
`project_typescript` for a compiler rejection and `analysis_engine` for an
identified analyzer fault. TypeScript details include the compiler version,
counts for project files, dependencies and diagnostics without a file, and up to
three examples per group. Locations use one-based line and column when available.
The full compiler output is available in the target's log directory.

`ccnavigator watch` starts continuous analysis for the chosen builds, including
in a checkout without a saved graph. The engine waits for edits to settle,
keeps validated compiler preparation, and follows new saved inputs. It publishes
only a complete, consistent graph. Stop the session with Ctrl-C.
Within a TypeScript worker, edits to the same project use the installed
compiler’s affected-file diagnostics in memory. Configuration and project
reference changes update the compiler inputs. Analysis emits no build files.

Watch prints analysis stages to stderr and includes them in its running JSON
activity. Machine clients can open the same session with `ccnavigator analysis-session`.
Keep stdin open and send one newline-delimited request. Capabilities advertises
the command and its version under `analysis_session`.

```json
{"version":1,"project":"/checkout","roots":[],"targets":[{"path":"/checkout/backend","kind":"maven","language":"java","label":"Backend"}],"infer_linked_roots":false,"expected_generation":null}
```

A null `expected_generation` requests initial analysis. A digest follows the
matching saved selection. Stdout carries versioned activity frames with
monotonic sequence numbers. Running frames can carry the latest engine stage
in the optional `progress_message` field. Publication reports a digest and leaves the
session open. Send `{"command":"cancel_refresh","version":1}` to cancel the
current attempt. Close stdin to stop the session and its owned processes.
`observe --auto-refresh` forwards activity from this same engine session.
For initial analysis, send `{"version":1,"session":{...}}` with an unpinned
session request. Capabilities advertises this envelope as
`automatic_refresh.initial_session_version`. The stream can deliver activity
before the first graph. A publication carries the generation and the effective
root mappings, including compiler-inferred linked roots. The first freshness
observation follows publication.

Protocol version 2 also accepts
`{"command":"clear_cache","version":2,"project":"/checkout"}`.
The engine responds with its usual `hello`, followed by
`{"event":"cache_cleared","removed_files":1}` on success, or `failed` on an
operational error. `removed_files` counts the cache database and any sidecars
actually deleted; an already empty cache succeeds with zero. Older engines that
lack this additive command reject it as an invalid request.

### Entry point and invocation boundary overviews

The `entry_points` and `invocation_boundaries` queries accept
`"selection":{"kind":"overview"}` with `expected_generation`. The entry
point result contains `metadata_available`, the recognized entry descriptors in
`entries`, and `snapshot_nodes` and `snapshot_edges` for every relationship
reachable under the supplied filter, including isolated entry methods. The
boundary result contains all qualifying `regions`, each with its `gateway`
and `members`, and `snapshot_edges` for visible relationships with an endpoint
inside a region. All boundary selections accept an optional version-2 `filter`
with the same fields as the Entry Points filter. It controls visible relationships
without changing region discovery or depth. Omitting it preserves the original
production-call display. Class identities remain qualified by build and project.
Snapshot indices refer to the arrays returned by `snapshot` for the same
generation and preserve the underlying relationship classification and evidence.
Omit `depth` to return the whole graph. An optional integer `depth` from 1 to 64
limits each overview to that many outgoing relationship hops from an entry
method or production-call hops from a boundary gateway class. Boundary results
keep outside callers and callees connected directly to visible members. Catalog
or focus paging limits do not apply.

Boundary overviews also return a `standalone` object with `classes` and
`snapshot_edges`. It includes classes outside every detected region with at
least one method accepted by the code filter, including isolated classes. Its
edge indices cover filtered relationships whose endpoints are both outside
regions. Boundary depth continues to apply only to region membership.
Older engines omit `standalone`; an empty object payload lists empty arrays.

### Architecture boundaries

`architecture_boundaries` is a version-1 capability of the version-2 query
protocol. It requires `expected_generation` and uses the build selection that
produced that generation. This `query` object evaluates Modular Monolith.

```json
{
  "kind": "architecture_boundaries",
  "mode": {"kind": "explicit", "style": "modular_monolith"},
  "selection": {"kind": "overview"}
}
```

Style identifiers are `hexagonal`, `clean_onion`, `layered`, `vertical_slice`,
`bounded_context`, `modular_monolith`, `build_modules`, and
`functional_core_imperative_shell`. The capability
advertises the supported identifiers in `styles`. Omitting `mode` selects `auto`.

Auto evaluates the analyzed production graph when one complete selected build
source produced the generation. `auto_available` reports eligibility. An
inferred style needs a complete signature, no confirmed contradictions, and
confirmed paths from at least half of the recognized production entry classes.
With no recognized entries, each qualifying pattern starts at a
compiler-attributed public operation or declared module API. Auto falls back
when more than one style qualifies or a rival satisfies every requirement
except entry coverage. When at least two production build modules are recorded,
Auto uses Build Modules as the fallback. A null `selected` result indicates that
the caller can use `invocation_boundaries`.
An explicit style works even when Auto is unavailable. Mode
`{"kind":"calls"}` reports Auto eligibility without evaluating styles.

Build Modules groups graph classes by recorded build and project identity. Its
candidate uses a neutral score of zero. Its `distinguishing_evidence` flag
indicates whether two or more production modules were recorded. The optional
`filter` controls test, generated, and unavailable code visibility when Build
Modules is selected. It uses the version 2 graph filter format and requires
`relationship_kinds` and `target_resolutions`. The architecture query uses
only the three code visibility flags, and Auto selection uses the full
production scope. Reuse the same filter for all related requests.

The overview provides candidates and scores, inferred groups with IDs, members,
roles and entry classes, evidence gaps, and up to 50 classified connections.
Candidate scores remain available for explicit inspection in signed basis
points, so `5000` means 50%. Auto uses the optional candidate
`auto_assessment` fields for signature completion and entry coverage, confirmed
violations, missing requirements, observations, and any structural-match
qualification. DDD Bounded Context leaves domain intent unverified. Modular
Monolith leaves a shared deployment unverified. Older saved graphs can be read
and can leave a requirement unresolved until a refresh supplies new evidence.
`total_evidence` gives the full connection count. To page through
the full evidence use `{"kind":"evidence","offset":0,"limit":50}`. For a
specific group use
`{"kind":"detail","group":"<id from overview>","offset":0,"limit":50}`.
Detail pages include member roles, all known entries, and connections touching
the group. The offset applies independently to the members and the evidence.
Both selections accept limits from 1 to 200 and return `more` with totals.
Reuse the overview's generation and mode for all related queries.

Evidence distinguishes declared source relationships and recorded calls from
observed execution. A partial match may contain unresolved classes or an
unverified deployment assumption. TypeScript graph containers are file scoped.
When one file declares several types, the matcher leaves class-level type
attribution unresolved. Java captures compiled Spring Modulith package markers.
JPMS exports do not establish module API ownership in this capability.

### Functional Core / Imperative Shell

Select `functional_core_imperative_shell` explicitly to inspect saved role
declarations. Add `.codecallnavigator/functional-core.yml` at the analyzed
repository root and refresh analysis to capture it with the generation.

```yaml
version: 1
core:
  - src/Decisions
shell:
  - src/Host
```

Entries are repository-relative directory prefixes matched on path-component
boundaries. Ambiguous and unmatched classes stay outside the declared groups.
Resolved shell-to-core calls support the pattern. Resolved dependencies from
core to shell appear as conflicts. The report labels declared roles
**purity unverified**. Each retained generation uses its own declarations.

For a complete single-source C# analysis, Auto can infer a match without
declarations. It requires recognized entries to reach shell code that feeds
a deterministic project call's result to a known effect sink. Supported
transfers include a direct argument and a local assigned once. Unknown
dispatch, uninspected operations, and missing facts prevent a qualifying
path. The usual entry coverage and competing-style rules apply. Refresh
older C# generations to collect effect facts.

## Relationship evidence

Inferred relationships include versioned rule evidence: the source construct,
registration location when known, supporting callable identities, channel and
execution semantics. These fields survive Git comparison, workspace caching and
the selected-relationship inspector. Evidence sites are source constructs, not
observations of runtime execution. References, deferred callbacks and possible
invocations remain distinct. Old graphs without evidence remain readable.
Optional `qualifiers` retain rule-specific restrictions as opaque string values;
symbol and path references use supporting identities and source sites instead.

## Observer collections

TypeScript observer inference connects a real callback invocation in a `for...of`
loop with compiler-bound registrations into the same callback `Set`. Edges carry
`possible` certainty, `codecallnavigator.observer.v1` provenance and source evidence for the
invocation and registrations. Multiple registrations of the same callback retain
all evidence without multiplying the invocation count. Registration alone does
not establish invocation, and flowchart targets use the same resolver as graph edges.

The initial subset covers module-local constant collections, module/namespace
private static readonly fields and private readonly fields on closed singleton
classes. A singleton needs a nonexported top-level module class with no inheritance
and one construction initializing a top-level constant. Registrar and dispatcher receivers must
trace to that constant, immutable aliases or same-class method `this`. Static
storage must use the lexical class or an immutable exact-class alias, rather than
dynamic static `this`. Multiple
instances, factories, exported or escaping constructors, untyped instance escapes
and mutable collection access remain unresolved with diagnostics. Contextual
type-changing aliases, parameters, containers and returns defer inference because
method writes can bind to different source declarations. Extracted or rebound
dispatcher methods are also deferred. Method callbacks
require a stable static or const object-literal receiver. Decorated storage and
method implementations, and known writes to built-in Set storage operations,
disable inference because compiler symbols alone cannot establish their behavior.

Ordinary noncallback Sets are unaffected. `Set.forEach` and nested deferred
functions are not reconstructed. Channel names are explanatory labels; internal
matching uses exact compiler declarations, so identically named fields in
unrelated classes or namespaces do not join.

## Callable values

TypeScript callable inference follows immutable `??`/`||` aliases, direct
callable parameters and simple returned functions. It adds `possible` invocation
edges with `codecallnavigator.callable.v1` provenance only at actual calls; argument and
return references do not become invocations. Graphs and flowcharts share targets
and diagnostics. Return environments are specific to each call.

Mutable/property paths, spread/rest forwarding, captured factories, optional
factories and explicit possibly-nullish default arguments remain unresolved.
See `tools/typescript/README.md` for the supported subset and
[internal adaptation rationale](<../.backlog/docs/architecture/doc-17 - Resolution-adaptation-rationale-and-attribution.md>) for upstream solution references.

## Spring event dispatch

Java analysis connects compiler-resolved `ApplicationEventPublisher.publishEvent`
sites to supported `EventListener`, `TransactionalEventListener` and
`ApplicationListener` methods in the same compiled source context. Relationships
use kind `spring-event`, possible certainty and `codecallnavigator.spring.event.v1`
provenance. Flow targets share their exact source call spans. Evidence preserves
conditions, transaction phase/fallback settings and async annotations; these do
not prove bean registration or runtime execution.

Recognized listeners remain framework entries without a publisher. Catalog
membership alone creates no invocation edge. Raw or erased generic payloads,
directly parameterized payload classes whose type arguments disappear at runtime,
lambda publishers, custom composed annotations and cross-context wiring remain
unresolved. A concrete nongeneric subclass can retain generic superclass metadata.
Runtime analysis requires the matching Java source adapter with source inventory
generation 11, including HTTP inventory and attributed type and package declarations.

## C# evaluated build inputs

Freshness records observed source/import membership and content. Changes during
analysis reject publication and preserve the previous graph. Build outputs are
excluded from directory scans, while evaluated imports remain explicit inputs.

The pinned native Roslyn/CallAtlas integration has a separate limitation in the retained
delimiter/percent solution-path probe: a SolutionDir-expanded Import produces only the
unconditional method, while a relative design-time Import produces the expected
conditional method as well. The preflight inventory observes both imports.
The CLI preserves the literal property value. The separate native import-expansion
limitation remains. The [C# input acceptance tests](../crates/codecallnavigator-engine/tests/csharp_inputs.rs)
exercise ordinary SolutionDir-expanded imports against the real compiler.

The JSON version report in `analysis.engine_versions` records `csharp_input_policy` as
`msbuild-preprocess.v2`. The contexts follow the pinned [Roslyn BuildHost
source](https://github.com/dotnet/roslyn/blob/35d9211b841e7613c1d2f8f5af6d628ace696c4c/src/Workspaces/MSBuild/BuildHost/Build/ProjectBuildManager.cs#L25-L52).
The .NET design-time host uses the NonExistentFile sentinel and does not set
BuildingInsideVisualStudio. A version-2 bundle whose C# provenance lacks the current
policy remains readable, but verification reports `legacy_csharp_input_policy`
and `unverifiable` until explicitly refreshed. Old saved formats require reanalysis. Known
changed inputs still take precedence as `stale`. This policy check applies to C# nodes
or C# build targets, including valid empty graphs; Java/TypeScript artifacts are
unaffected.

Freshness verifies observed inputs only. SDK/external inputs outside declared logical
roots produce `unmapped_input` and `unverifiable`; use explicit `--root` mappings when
those inputs must be verifiable. Imports skipped by a false condition and absent
conditional-resolution candidates are not recorded probes. The repeated evaluation
detects membership changes during analysis, including normal/design imports swapping
while their union stays unchanged. Creating an unobserved conditional input after
publication is outside this guarantee. An empty external Compile glob returns no source
item from which to derive a directory scope; its first later file is likewise unobserved
unless a known project/import or recorded source scope covers it. This differs from an
empty referenced project, whose directory is explicitly observed. No arbitrary MSBuild
expression/glob parser is used to claim otherwise.

## MediatR dispatch

C# analysis recognizes compiler-bound `ISender`/`IPublisher` contracts, including
inherited `IMediator` calls. Actual argument types determine request/notification
types; response type arguments and source argument order do not select handlers.
Closed handler interfaces and their real `Handle` implementations must be visible
in the caller's compilation scope. Requests require one matching handler;
notifications may have several. Existing native relationships remain intact.

Added calls have possible certainty and `codecallnavigator.mediatr.v1` provenance.
Evidence records the operation, concrete types, source site and Task completion
contract. `mediatr.direct_await` means directly awaited with only parentheses;
`mediatr.conditional_context` reports surrounding conditional syntax, not a proven
path guard. Neither a Task return nor these flags prove asynchronous scheduling.
Recognized closed handlers remain framework entries without dispatch calls.

Object/interface-erased payloads, open types, anonymous callables, ambiguous
requests and handlers outside compiler-visible scope remain unresolved. Concrete
`Mediator` method declarations and custom wrappers are outside the initial
contract-only subset. The matching
CallAtlas adapter must provide framework-facts capability v1, including snapshot
round trips; stale/incomplete facts fail explicitly.

### C# source flows

Fresh C# analysis additionally requires `flowFactsVersion: "2"`, a version-1
`flowInventory`, and `sourceFactsVersion: "2"`. Compiler source facts include a
nullable `sourceCodePage` and per-type declared dependencies. Existing node identities and evaluated compile owners
bind functions and targets; exact UTF-8 originals bind source spans. Explicit
non-UTF-8 contexts remain graph/source-only. Missing, incompatible or corrupt
required facts reject publication and preserve the prior artifact generation.
Historical graphs remain readable and explain when a refresh is needed for flows.
See [function flowcharts](function-flowcharts.md) for the supported subset and
current semantic limits.

## Navigation and HTTP

Compiler-bound Next App Router navigation and builtin TypeScript `fetch` create
possible `navigation` or `http` boundary relationships. They do not imply a
synchronous call or a proven deployment. Routes come from Next App Router exports,
qualified Spring Web annotations and ASP.NET MVC controller metadata. Known
unsupported conditions, catchalls and route orders remain ambiguity blockers.
Compiler-qualified custom ASP.NET metadata providers and MVC conventions that
can rewrite routes also block affected application owners, including awaitable
handler results and parameter/property hooks. Analysis never executes those hooks.

Java Entry Points also recognizes `javax.ws.rs` and `jakarta.ws.rs` resource
methods, including compiler-bound interface declarations and custom
`@HttpMethod` verbs. Route labels use declared resource paths. When a class
has no `@Path` and its handler implements an unambiguous resource interface,
the label uses the interface's declared path. The entry opens the concrete
implementation. Deployment prefixes, runtime registration and dynamic
subresource locators are outside this catalog. The HTTP request resolver
excludes JAX-RS declarations from caller-to-handler matching. Refresh an
existing graph with the matching engine and Java adapter to discover these entries.

Cross-language HTTP requires the owning project's `.codecallnavigator/boundaries.yml`.
Build selection alone does not establish a shared origin. Configuration examples,
application ownership and the deliberately bounded matching rules are documented
in [the boundary contract](../crates/codecallnavigator-core/src/boundary/README.md).
Facts and explicit flow target kinds survive canonical export and the derived
desktop cache. Next Link JSX adds a graph boundary without inventing a flow call.

The matcher joins root-relative literal URLs with supported literal methods.
For Rust `reqwest` calls, it also joins literal absolute HTTP(S) URLs when the
server mapping declares the exact `origin`, including any explicit port.
Shadowed/replaced APIs, mutable or escaped routers, dynamic URL/options and
unmodeled deployment/route behavior stay unresolved. Next configuration or
middleware/proxy presence conservatively blocks its route candidates; the
analyzer does not execute project configuration.

## Inference cache

Analysis still extracts and validates fresh compiler facts. The disposable
`inference.sqlite3` cache in the library's project state reuses selected inference
decisions. Missing or malformed cache data falls back to full inference with a
warning. Failed or cancelled analysis preserves the current graph and cache.

Use `codecallnavigator-engine clear-cache --project /checkout` or the desktop's
**Clear cache** button beside analysis to discard the inference database and its
exact `-wal`, `-shm` and `-journal` sidecars. Clearing holds the same project
analysis lock and fails while another analysis owns it. Nonregular or hard-linked
cache paths and symlinked state directories are rejected before deletion.
Corrupt regular cache files can be removed so the next analysis recomputes all
inference decisions. Clearing preserves the saved graphs, navigation, authored
configuration and build outputs. Start analysis separately
after it completes.

Set `CODECALLNAVIGATOR_DISABLE_INFERENCE_CACHE=1` to run the full reference path without
reading or writing the cache. Canonical graph bytes are identical in both modes.
Cache hit/miss/rejection counters and warnings use progress/performance reporting,
not canonical graph content.
