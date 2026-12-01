---
id: doc-32
title: Upstream patch purposes revisions and application order
type: guide
created_date: '2026-11-16T07:08:00Z'
updated_date: '2026-12-01T07:16:59Z'
---
# CallAtlas assembly-qualified identity patch

`callatlas-assembly-identity.patch` applies only to upstream revision
`916c2419c0cdb91b5b86b84df4842dadb17bb6b4`.

The current SHA-256 is pinned as `callatlas.patch_sha256` in
`analyzers.lock.json` alongside the exact prior-checkpoint hashes.

The pinned analyzer combines every solution compilation in one node dictionary,
while its original symbol IDs omit assembly ownership. Two independent projects
with `Program.Main` or the same qualified type/method can therefore silently merge.
Top-level statements additionally use one global ID and registration flag.

This patch preserves native call binding and adds identity, entry-point and
compiler-owned framework metadata:

- Prefix method, field, property-initializer and delegate identities with the
  Roslyn-owned assembly name: `[AssemblyName]::original-symbol-id`.
- Preserve a single assembly prefix through local-function identity recursion.
- Register top-level entry points per compiler assembly rather than once per solution.
- Keep existing call binding unchanged. Export `declarationFactsVersion: "1"` and
  per-method source-declaration, implicitness, callable-kind and Object-signature
  facts from Roslyn. CodeCallNavigator owns inclusion policy and prunes after validation.
- Preserve those facts when reading and writing CallAtlas snapshots.
- Export architecture file facts directly from the same Roslyn semantic models, including type/method attributes, namespaces, declaration kinds, base types and annotated interfaces. These facts do not change call binding or graph inclusion.
- Export `entryPoints.candidates` using the existing `CodeMapQuery.EntryPoints` query, including uncalled declarations.
- Export `entryPoints.applicationStarts` from `Compilation.GetEntryPoint`, mapping synthesized top-level starts to the existing top-level graph identity. These verified starts are distinct from ordinary entry candidates.
- Export versioned MediatR facts separately from native edges: compiler-bound
  ISender/IPublisher calls, actual concrete request/notification types, scoped
  closed handler implementations, source sites and handler entry catalogs.
  Reading and writing snapshots preserves the capability and facts. CodeCallNavigator's
  language adapter creates possible relationships from them. Task return values
  describe completion contracts and do not prove asynchronous scheduling.
- Retarget `CallAtlas.Cli`, `CallAtlas.Core` and `CallAtlas.Tests` to `net11.0`
  so the installed .NET 11 SDK builds the complete analyzer and test project
  graph consistently.

The application must reject independent projects sharing an evaluated
`AssemblyName` within one selected solution, because this identity format cannot
safely distinguish them. Separate selected builds remain qualified by build path.
Assembly names are opaque identity data; do not resolve calls by parsing names.

Apply after checkout and before the analyzer build:

```sh
git -C vendor/callatlas apply ../../patches/callatlas-assembly-identity.patch
dotnet build vendor/callatlas/src/CallAtlas.Cli/CallAtlas.Cli.csproj -c Release
```

The current combined patch includes the .NET 11 project targets; no command-line
framework override or custom MSBuild import is required. The complete prior
`net10.0` combined patch is preserved in
`callatlas-assembly-identity-pre-sdk.patch`, pinned by `callatlas.pre_sdk_patch`
and its SHA-256 checksum in the lock. This remains an alternative checkpoint,
not an additional patch to stack on the current patch.

Bootstrap verifies the exact revision and patch hash. It accepts only a clean
checkout, the exact current patch, the pre-framework checkpoint in
`callatlas-assembly-identity-pre-framework.patch`, the previous declaration-policy patch in
`callatlas-assembly-identity-policy.patch`, the earlier entry-metadata patch in
`callatlas-assembly-identity-entries.patch`, or the exact identity-only
patch preserved in `callatlas-assembly-identity-legacy.patch` with its pinned hash.
The legacy patch is reversed and replaced automatically; failure restores it.
Unrelated tracked or untracked source edits are refused and preserved. Ignored
build outputs do not affect this check.
Apply the current combined patch once to the pristine pinned revision; do not
stack it on a prior checkpoint. Bootstrap recognizes every checksum-verified
`*_patch` checkpoint recorded in the lock and migrates only an exact byte match.

The combined compiler-evidence patch exports the exact syntax trees and assembly
references consumed by Roslyn. It compares decoded on-disk source with the
compiler text and resolved PE metadata with the file whose SHA-256 is recorded.
It follows project compilation references and reports inputs lacking file-based
proof. The C# adapter binds those observations to local content fingerprints.
The prior combined patch is preserved in
`callatlas-assembly-identity-pre-compiler-evidence.patch` with its lockfile checksum.
Apply the current combined patch once after checking out the pinned revision.

Regression fixture: `fixtures/dotnet-collisions/Collisions.sln` contains four
independent applications with duplicate entry/type/member names and two top-level
entry points. The acceptance checker verifies every assembly scope, field/accessor,
initializer, delegate, operator and local-function identity, both top-level roots,
and absence of false relationships between the independent applications.

Verified against the untouched pinned analyzer in an isolated temporary checkout:
it reports 12 nodes and 10 relationships with zero diagnostics for this fixture.
The patched analyzer reports 26 distinct nodes and 20 relationships, preserving
all four assemblies. The external C# application now reports 20,494 nodes and 75,296 relationships
with zero diagnostics/unresolved calls; the original unqualified IDs had collapsed
722 declarations and 3,750 relationships.

The negative fixture at
`fixtures/dotnet-collisions/rejected/RejectedSameAssembly.sln` contains two
independent projects with the same explicit assembly name. The application's
MSBuild boundary must reject it before calling the analyzer.

Upstream limitation preserved by this patch: overloaded-operator declarations are
registered, but the analyzer does not report the binary operator invocation used
by this fixture. The identity check proves that the two operator declarations stay
separate; it does not claim that missing invocation coverage has been repaired.

MediatR fixture: `fixtures/mediatr-dispatch/MediatRDispatch.sln` uses the real
pinned package, response-type and argument-order controls, explicit/inherited
handlers and unrelated AppA/AppB scopes. The upstream test suite retains the same
29 failures as the recorded pre-framework identity patch; four added capability
and snapshot tests pass. The comparison and exact failure names are recorded in
`evidence/engine/stages/mediatr-upstream-tests.json`.

The HTTP extension adds compiler-qualified ASP.NET controller route facts and a
separate capability marker. Unsupported constraints and selector combinations
remain blockers. Snapshot read/write preserves the inventory. The pre-HTTP
MediatR checkpoint is preserved in
`callatlas-assembly-identity-pre-http.patch`; its checksum is pinned in the lock
file so bootstrap can replace that exact prior source state safely.

The review checkpoint is preserved in
`callatlas-assembly-identity-pre-review.patch`, with its checksum in the lock.
The current combined patch additionally recognizes compiler-qualified custom
HTTP-method metadata, endpoint metadata providers (including awaitable results
and parameters), and MVC conventions applied to controllers, actions, parameters
and properties. Unknown runtime route rewrites produce owner-wide blockers;
source analysis never executes these providers. Same-named unrelated types and
unapplied application-model convention attributes remain negative controls.
Apply this combined patch once, in place of any exact recognized checkpoint.


# Current Rune integration

Rune is pinned to upstream `dev` at
`8fa6403ae9c34b502f22cf04946bd803bb18d7da`, checked on 2026-11-25.
Bootstrap applies `patches/rune-integration.patch` once after checkout. Its
SHA-256 is recorded under `rune.patch_sha256` in `analyzers.lock.json`.

The patch preserves pre-dispatch logical-key and pointer activity observation
for Double Shift across native windows, overlays, browser and headless runs.
It carries the observer configuration through the upstream runtime driver.
The wheel event reports whether a newly offered delta can reach a native scroll
viewport. The graph canvas uses this information to leave class method lists
and their scrollbars in charge of wheel scrolling after upstream enabled
bubbling past scroll views. A canvas that already owns a gesture retains it.
The oriented segment quads are implemented in the shared WGSL shader.
The changed shader must reject the old precompiled Metal library and compile
from source. The retained pixel regression compares oriented coverage with the
previous axis-aligned vertex path on both macOS rendering backends.

Upstream now owns the former Rune warning fixes or has removed the code that
triggered them. The active patch retains the Parley no-std font-metrics fix and
tiny-skia warning fixes, together with their regenerated nested crate patches.
The workspace also selects Rune's new Naga, Wayland decoration and AT-SPI
overrides alongside the existing downstream overrides.

Exact patches for `631e8a67cb3c40225efa3f6c4f57b80e7b18f190` are recorded in
`rune.previous_revision` for bootstrap migration. Bootstrap verifies the
checkout against one of those SHA-256-pinned patches, fetches the new commit
when necessary, and replaces the old patch with the current patch. If applying
the current patch fails, bootstrap restores the previous checkout and patch.
Staged, hidden and unrecognized source edits prevent the revision switch.
The Rune sections below record the 2026-11-16 integration and earlier work.

# Rune platform warnings patch

`rune-platform-warnings.patch` applies to Rune revision
`631e8a67cb3c40225efa3f6c4f57b80e7b18f190` (SHA-256
`0df6767a7045df76dc4b06a837254ea95178e368ebbdd68eb257bea854d5773d`).
It scopes platform-specific dead-code allowances to avoid warnings on macOS
while preserving the shared state machines. The old Windows-only focus method
was removed upstream, so its obsolete gating hunk is no longer carried. Bootstrap
applies it after checkout; no other Rune patches precede it. Bootstrap refuses
unrelated Rune source changes rather than overwriting them.

# Rune oriented segment quads

`rune-oriented-segments.patch` replaces the warnings-only patch on Rune revision
`631e8a67cb3c40225efa3f6c4f57b80e7b18f190`. Its SHA-256 is pinned in
`analyzers.lock.json`. It contains the existing platform-warning fixes followed
by tightly oriented vertex quads for line segments and a GPU pixel regression.
Apply the combined patch once to the pristine pinned revision. Do not stack the
warnings-only patch with it. Bootstrap recognizes the exact previous
warnings-only diff, reverses it, then applies this replacement; unrelated source
changes are rejected and preserved.

The segment endpoints, instance ABI, CPU axis-aligned bounds, antialias coverage,
round/butt caps, and fragment distance function are unchanged. Only rasterized
vertex bounds become a thin strip; the padding includes the same two device
pixels of conservative fringe as the original renderer. Zero-length round
segments retain a finite quad and their original circular coverage.

The pinned precompiled uber/Windfoil libraries intentionally retain their original
source fingerprints. Their hash guards reject the changed shader and compile
the patched WGSL at runtime; the native built-in table also keys on shader source.
Do not update fingerprint constants to match stale bytecode. The focused pixel
test verifies rejection of the stale uber library and compares the new renderer
with the original AABB vertex path at 1x and 2x, including clipping, fades,
transparency, isolated-layer projection, caps, reversed slopes and degenerate
segments. The upstream precompiled-library freshness tests require regeneration
of those libraries and are not claimed to pass for this runtime-compiled patch.

Patch migration tests: `python3 -m unittest discover -s tools -p test_dependency_patches.py`.

# Complete patch verification

Bootstrap and packaging compare the entire checkout diff with the verified patch
bytes. A patch may add source files: `git apply` leaves those files untracked,
so verification uses a disposable Git index to include them in the comparison.
The upstream checkout's real index is preserved. Verification clears hidden-path
index flags only in its disposable copy and disables external diff and textconv
commands, so those Git settings cannot conceal source edits. Extra untracked files or other
unrecorded changes make the diff differ and are rejected; no stash is used.

Added-file installation, repeat verification, previous-patch migration and
unrelated-file rejection tests:
`python3 -m unittest discover -s tools -p 'test_dependency*.py'`.

# Rune input activity observers

`rune-input-observers.patch` replaces the oriented-segments combined patch on Rune
revision `631e8a67cb3c40225efa3f6c4f57b80e7b18f190`; its SHA-256 is pinned in
`analyzers.lock.json`. It preserves the platform-warning and oriented-segment
changes and adds non-consuming pointer and logical-key observers. CodeCallNavigator uses
these to cancel a pending standalone Double Shift sequence even when a focused
editor consumes typing or a pointer action hits blank space or a modal backdrop.
Observers run before regular dispatch and cannot consume events. `Tx::live_only()`
avoids invalidating presentation for changes to transient shortcut state.

Apply this combined patch once to the pristine pinned revision. Do not stack it
with either earlier Rune patch. Bootstrap recognizes the checksum-verified prior
combined and warnings-only diffs, reverses the matching checkpoint and installs
this replacement. Unknown edits remain rejected and preserved. Native window,
multiwindow, web and headless app setup all retain the callbacks.

Public-API regression checks: `cargo test --locked -p codecallnavigator --test rune_input_observers`.
Patch verification and migration: `python3 -m unittest discover -s tools -p 'test_dependency*.py'`.

# Rune latest-source refresh and commit meters

All Rune patches above are rebased onto `631e8a67cb3c40225efa3f6c4f57b80e7b18f190`
(upstream `dev`, refreshed 2026-11-16). Observer wiring follows the new browser
`start_app` operation, preserving CPU-first startup and GPU handover. App
initialization retains upstream `on_rest`; key and pointer observers still run
before the new direction-chord and autoscroll early-return paths. The virtual
desktop window stays at `tooling/virtual_desktop/window.rs`.

The current combined `rune-input-observers.patch` also compiles
`CommitMeter::handler` and `CommitMeter::frame_ends` only in debug builds, matching
their debug-only callers. Release builds no longer compile unused no-op methods;
`poll` keeps its unconditional call path. The pre-meter observer checkpoint is
`rune-input-observers-pre-meter.patch`. Platform-only and oriented-segment
checkpoints were refreshed against the same new base, and every checksum is
pinned in `analyzers.lock.json`.

Apply exactly one combined patch to the pinned pristine revision. Bootstrap can
upgrade the exact rebased pre-meter, oriented-segment or platform-only checkpoint.
Old-base checkouts must first verify and reverse their old recorded patch before
moving revisions; bootstrap deliberately refuses to switch dirty revisions.
CallAtlas (`916c2419c0cdb91b5b86b84df4842dadb17bb6b4`, `main`) and java-callgraph2
(`77f566d0878958bab929b4cdeafcc2c762ff555e`, `main`) were fetched on 2026-11-11
and rechecked on 2026-11-13; they still matched their upstream default-branch tips.
Downloaded investigation binaries are separately pinned and are outside this
source refresh.

The combined patch also narrows `Launches::commit`, `Launches::take_off`, and
`press_repeat::step` to private helpers: all their callers belong to their own
module or its test child. Their private state types therefore stay private and
the latest upstream's three `private_interfaces` warnings disappear without
expanding the runtime API.

The focused segment pixel test uses the current `try_uber_metallib` interface.
The upstream build-time shader hash guard still rejects stale precompiled
bytecode; no shader fingerprint constant or precompiled library is rewritten.
Each alternative includes one integration changelog entry, as required by the
current upstream guide; they are replacements, never a patch stack.

# CallAtlas source-flow facts

The combined `callatlas-assembly-identity.patch` adds a version-1 source-flow
capability on the same pinned CallAtlas base listed above. Apply this combined
patch once to that pristine revision. The immediately preceding exact combined
patch is retained in `callatlas-assembly-identity-pre-flow.patch`, with
`callatlas.pre_flow_patch` and its checksum in `analyzers.lock.json`; bootstrap
can migrate that checkpoint using the existing verified reverse-and-replace
operation. It remains an alternative checkpoint, never a second patch to stack.

`flowFactsVersion: "1"` and `flowInventory` extend `callatlas.ir.v3` additively.
The detached statement/expression vocabulary matches the consumer's version-1
flow IR. Existing body sites and worker-local compiler resolutions supply
callable and call-site identities, declared/possible targets and diagnostic
reasons. Source spans address exact original UTF-8 bytes, including a BOM.
Snapshots without this capability retain its absence through JSON round trips;
malformed or incompatible advertised facts fail explicitly.

Fresh C# ingestion also requires `sourceFactsVersion: "1"`. Architecture-file
facts carry a nullable `sourceCodePage` from Roslyn's analyzed source text;
unknown encodings omit the field. The consumer binds UTF-8 flows to the exact
original bytes and keeps explicitly non-UTF-8 contexts available for graph/source
queries without claiming byte-accurate flow spans. Historical saved artifacts do
not acquire a new capability requirement.

The exact combined patch before this encoding metadata was added is preserved in
`callatlas-assembly-identity-pre-source-encoding.patch`, pinned by
`callatlas.pre_source_encoding_patch` and its checksum. Like the other checkpoints,
it is replaced by the current combined patch, never stacked with it.

The exporter covers a bounded synchronous structured subset. Unsupported
evaluation, suspension and transfer semantics have explicit opaque
boundaries, rather than fabricated eager calls. Labels and per-callable
construction are bounded. Rust ingestion preserves exact analyzed sources and
existing identities; native desktop workflow acceptance remains a separate
TASK-22 milestone.

The combined patch also lowers proven synchronous C# cleanup through the existing
version-1 flow primitives: ordered resource acquisition, reverse disposal,
lexically scoped using declarations, supported foreach and modern Monitor locks.
Filtered dispatch keeps explicit opaque completion outcomes. Implicit operations
are targetless source-owned call facts; native graph binding stays unchanged.
See the [support matrix](<../../../docs/function-flowcharts.md#c-support>) for limits.
The exact preceding ingestion patch is retained in
`callatlas-assembly-identity-pre-cleanup.patch`, pinned by
`callatlas.pre_cleanup_patch` and its checksum. Bootstrap replaces this checkpoint
with the current combined patch; it must never be stacked on it.

Compiler-only `nameof` expressions remain atomic values. Ordinary methods named
`nameof` retain argument evaluation; when the native analyzer omits their binding,
flow facts carry an explicit targetless diagnostic instead of guessing a target.

`FlowFactsTests` in the recorded upstream patch exercise capability/validation,
compiler attribution, control structure, source bytes and bounded opaque cases.
The project-owned `tools/csharp_flow_acceptance.py` exercises the built CLI,
whole existing-graph parity, real assembly-collision ownership and source/limit
probes. Dependency tests cover clean/repeated installation and every recorded
checkpoint migration. Baseline and current verification evidence are tracked in
[`evidence/flowcharts/csharp`](<../history/doc-7 - Function-flow-semantics-and-delivery-history.md#source-evidence-flowcharts-csharp-readme-md>).

# CallAtlas compiler execution facts

The combined patch now advertises `flowFactsVersion: "2"`; the persisted
`flowInventory.version` remains 1. Apply the combined patch once to pinned base
`916c2419c0cdb91b5b86b84df4842dadb17bb6b4`. The exact preceding cleanup exporter is
retained as `callatlas-assembly-identity-pre-execution.patch`, recorded by
`callatlas.pre_execution_patch` and its checksum in `analyzers.lock.json`.
Bootstrap recognizes that exact checkpoint and replaces it through its verified
reverse-and-apply migration. Checkpoints are alternatives, never patches to stack.

Optional `execution` and call-site `invocation` facts use compiler symbols and
operations, with unknown defaults omitted. Whole-body execution and invocation
activation are independent: a non-async method returning Task can be synchronous,
a non-async iterator is deferred, and activating an async or iterator method can
be synchronous. Nested local/lambda suspension does not classify its enclosing
body. Async and mixed suspension remain unknown.

Only an explicit ordinary/local invocation's final Value after receiver and
arguments receives synchronous, isolated ordered proof. Dispatch is classified
before target pruning from compiler virtual/interface facts; external calls may
retain proof with no native target. Delegate, extension, by-reference, implicit,
constructor, accessor, reference and synthetic paths receive no such proof.
No target identities, native graph edges or relationship certainty are changed.
The strict reader rejects malformed facts and structural proof claims. Fresh
analysis requires capability 2 and tells older resources to bootstrap and refresh;
old canonical inventories remain readable with unknown facts in shared core.

# Rune warning cleanup and vendor audit — 2026-11-16

Rune is pinned to upstream dev `631e8a67cb3c40225efa3f6c4f57b80e7b18f190`.
All four replacement alternatives were rebased and checksum-pinned. None of the
existing observer, oriented segment, privacy, meter or platform-warning changes
has landed upstream, so those hunks remain necessary. Alternatives are never stacked.

The active patch removes a redundant minimize pattern and unused binding, and
removes an unnecessary macOS unsafe block. Windows-only accessibility/GPU helpers,
test-only state inspectors and the non-macOS natural collation fallback now compile
only with their callers. The borrowed render-pass helper remains available on both
Windows and wasm32, matching the damaged-render module.

The consuming workspace selects Rune's newly vendored `accesskit_macos` override;
Cargo.lock records the path dependency. This carries upstream's accessibility fixes.
CallAtlas main remains `916c2419c0cdb91b5b86b84df4842dadb17bb6b4`; java-callgraph2
main remains `77f566d0878958bab929b4cdeafcc2c762ff555e`. Existing CallAtlas capability,
identity and flow patches remain absent from upstream and are retained unchanged.

Verification is scoped to UI per the user's instruction in TASK-67. Dependency
installation, exact diff, repeat installation and all checkpoint migration tests
passed (13 tests). Run evidence belongs under `target/verification/task-67-*`.

The refresh additionally retains the macOS accessibility display-options observer
through a named ownership field, gates the backdrop precompiled flag with its
Windows callers, and corrects the std/no_std Parley metrics fallback. Explicit
tiny-skia iterator lifetimes, conic documentation and a Debug derive eliminate
new upstream warnings. Both nested vendor patch files carry these changes and
were independently applied to published crate archives with byte-exact results.
The patch migration fixture disables autocrlf so mixed upstream line endings
remain exact regardless of the developer's global Git configuration.

Precompiled DX12/Metal shader mismatch build notices are expected: the oriented
segment shader changes the source, so stale bytecode must continue to be rejected.
No stale binary fingerprint is relabeled as valid.

TASK-67 final UI verification passed: 191 unit tests, 251 integration tests and
all ten packaged acceptance stages, including native C# flow display, revision
comparison and call expansion. Application debug/release builds contain no Rust
source warnings. The focused oriented-segment GPU pixel comparison passed; its
standalone upstream test harness retains two unrelated test-only dead-code
warnings and a manifest warning. UI suites and GPU build cleanup passed.
Evidence: `target/verification/task-67-ui-final`,
`target/verification/task-67-ui-acceptance`, and
`target/verification/task-67-rune-gpu`. Broader suites were excluded at the user's
explicit direction. CodeScene source reviews and the root safeguard completed;
reported upstream complexity predates these warning fixes.

# CallAtlas architecture type declarations

`callatlas-assembly-identity.patch` now includes Roslyn-attributed direct
implementation and named type dependency facts grouped by source declaration.
The upstream base remains `916c2419c0cdb91b5b86b84df4842dadb17bb6b4`. Apply the
current combined patch once. Bootstrap recognizes the exact previous patch as
`callatlas-assembly-identity-pre-type-evidence.patch`; it is an alternative
checkpoint for reverse-and-replace, with its checksum in `analyzers.lock.json`.
The adapter advertises source facts version 2. Saved graphs can retain version-1
file facts without type assertions.

# CallAtlas operation-owned architecture evidence

The combined `callatlas-assembly-identity.patch` captures Roslyn-resolved declaration kind and accessibility, parameter and return types, and declared call targets per operation. The adapter advertises declaration facts version 3. Method targets describe compiler bindings before runtime dispatch.

The upstream base remains `916c2419c0cdb91b5b86b84df4842dadb17bb6b4`. Apply the current combined patch once. Bootstrap recognizes the prior combined patch as `callatlas-assembly-identity-pre-operation-evidence.patch` and verifies its checksum before reverse-and-replace. Existing version-1 saved architecture inventories remain readable and can omit the additive operation evidence.

## Functional core and imperative shell operation evidence

The combined CallAtlas patch exports bounded Roslyn operation effects for the
C# Functional Core / Imperative Shell style. The collector records known
framework effects, unresolved operations, source-owned calls, and direct or
singly assigned results passed to known effect sinks. The shared graph
evaluator owns transitive effect propagation and architecture decisions.
CallAtlas advertises declaration facts version 4. Existing CodeGraph
architecture inventories remain readable with absent effect facts.

Apply the current combined patch once to upstream
`916c2419c0cdb91b5b86b84df4842dadb17bb6b4`. Bootstrap recognizes the preceding
combined patch as `callatlas-assembly-identity-pre-effect-evidence.patch` and
verifies the locked checksum before reverse-and-replace.
