# CodeCallNavigator reference

Detailed usage, build, analyzer and validation notes. For a quick start, see the
[README](../README.md). Commands below run from the repository root.


## Build selection

Click **Find builds** to rescan the repository and open the scrollable build picker
beside the button. Checkboxes update the selection immediately; close the picker
with its close button, Escape or a click outside. Hover over **Find builds** to see
the selected builds. Rescanning preserves choices for existing targets and uses
the usual defaults for newly discovered builds.

Build labels show the last folder and the project name or configuration filename.
Declared names are read directly from Maven, Gradle and C# project metadata;
computed or unavailable names fall back to the folder or project file stem.
Discovery does not execute build tools to resolve names.

## Project Explorer

The left sidebar shows an expandable file tree below the repository and build
controls. It includes hidden, ignored and non-source files. Folders load when
expanded; symbolic links are listed without following linked directories. Use
**Refresh files** to reload listings after filesystem changes. Directory errors
include a retry action.

Click a file once to select its row. Double-click it to reveal and frame its
existing class nodes in the graph, including classes from multiple analyzed
builds. Current filters still apply; files without visible analyzed classes show
an explanation without changing graph navigation. Back/Forward retraces file
navigation. This does not open a source preview.

Selecting graph nodes highlights their files, expands their parent folders and
scrolls the tree to the first highlighted file. Graph keyboard focus stays in
the graph, and a closed sidebar stays closed. Files outside the project folder
are not added to the tree. Explorer selection and expansion are local to the
current session; refresh preserves entries that still exist.

## Run the local app

Use Blood 0.0.30 and Python 3.12+ (default `python3.13`, configurable with
`PYTHON`). Run `python3.13 tools/bootstrap.py` to prepare analyzer adapters
and the pinned Inter fonts. The first launch does this automatically when
the fonts or compiled adapters are missing. Rerun bootstrap after adapter or pin changes.
If the pinned SQLite or zstd sources are missing from the Cargo registry
cache, run `cargo fetch --locked` after bootstrap.

Run `./dev.sh` or `./optimized-dev.sh` to start the Blood desktop with the
matching local Blood CLI. Both commands accept `--workspace DIRECTORY` to override
the directory holding `ccn-blood-v1.sqlite3` (by default
`~/Library/Application Support/CodeCallNavigatorBlood`), and `--build-only` to skip bootstrap and
window startup. The binaries are `CodeCallNavigator` and `ccnavigator` under
`target/blood/dev` or `target/blood/release`. The profiles have separate compiler stores
and share native archives keyed by compiler and source inputs. `./prod.sh` is the optimized build-only
shortcut. These are local checkout builds, without distribution packaging.

Rust project analysis in Blood requires a prebuilt language worker at
`target/release/codecallnavigator-rust-analyzer` when building the CLI.
The Blood launchers do not compile that worker.

For Rust visual verification run `./rust-reference.sh --scene fixture`.
The `method-callees` and `method-callers` scenes show a branching fixture
using the production Graphviz layout. Rust scene flags apply only to this
reference launcher. All launchers can be invoked from another directory.

Installed toolchains remain prerequisites: Node 24+ and project-installed TypeScript 5.9.x or 6.0.x for TypeScript analysis, .NET 11 to run CallAtlas, the SDKs and
reference packs needed by your .NET projects, and JDK 25 to run the Java analyzer.
Bootstrap applies the recorded CallAtlas patch targeting both its CLI and core
projects at `net11.0`, then uses the standard build command. Upstream changes are
preserved in the checked-in patch and checksum metadata.
The analyzer and the MediatR fixture target `net11.0` and use the .NET 11 SDK.
Gradle projects need a working wrapper and their configured Java toolchains.
Maven projects need Maven 3.9+ or Maven 4, preferably through their Maven Wrapper.
CodeCallNavigator honors existing project/user settings, profiles and toolchains. Maven
analysis compiles through `test-compile` with standard test execution skipped;
normal plugins bound to earlier phases still run. Kotlin, Scala, Android and
specialized packaging requiring later phases are outside this Java integration.
CodeCallNavigator reports missing toolchains; it does not install SDKs. Analysis can
restore dependencies and compile all configured source sets, including tests,
but does not run applications or test-execution tasks.

Use the graph view selector to switch between Project, Entry Points and Boundaries.
The Open Canvas workspace uses native Rune Kit controls and follows the system's
light or dark appearance. The project picker opens folders, switches between recent
projects and provides build selection and analysis actions. Files stays on the left;
Inspector stays on the right. Matching toolbar and pane-header buttons open or close
each pane independently. Drag a pane's inner edge to resize it, or double-click the
edge to restore its default width. Pane sizes and visibility are restored with the
saved workspace, independently of graph history.

Graph grouping, depth, direction where applicable, Fit, zoom and paging are available
in the floating graph controls. The separate activity surface shows current work;
expand Details for counts, relationship legend and freshness actions. Filters opens
an anchored popover with independent code visibility, relationship and target
resolution choices. Reset restores the application's defaults.

Search retains its existing keyboard shortcuts. Hover any eligible node to preview
its source without selecting it; groups provide their file listing. The Inspector
provides source and supported function-flow actions for the selected method.
The graph uses production Graphviz layout; native transitions interpolate displayed
geometry and honor system Reduce Motion. Direct pan and zoom interrupt camera follow.

Method opens all entry-point candidates, including uncalled methods, with verified
C# and Java application starts highlighted. C# starts come from the compiler;
Java starts are public static void main(String[]). TypeScript module initializers and
uncalled functions remain candidates; recognized Next.js App Router exports are
labeled framework entries separately from verified executable starts. Framework handlers can appear
as uncalled candidates without application-start highlighting. Cached graphs from
an older method policy require a refresh before they can be opened.

Click an element to center its call tree: callers appear above, callees below,
and unrelated elements are omitted. Depth applies independently to both sides;
click a neighbor to continue walking the tree. A single-click waits for the system
double-click interval before moving the graph, so the second click can land reliably.
Focused connections match the selected element: classes connect to classes,
methods to methods, and namespaces/packages to complete namespaces/packages.
Folders connect at the selected directory depth, using shallower containing folders
where needed. Project and layer selections likewise show their own level. Focus
automatically aligns previously expanded or collapsed branches without changing
the saved overview expansion state.
Double-click a group to drill through its hierarchy to classes. Each class box
lists its filtered methods, with up to 12 rows visible and independent scrolling
for longer lists. Click a method row to enter that method's tree, or double-click
the class header to see its methods as individual nodes with external call context.
Double-clicking a method keeps the call-tree view; use the inspector's explicit
function-flowchart action to inspect its internal execution.

Overview restores the active grouping overview, including entry roots in Method
view. Search covers the entire index with pagination, including currently filtered
symbols. Overview's Callers/Callees controls choose its top-down traversal; focused
trees always show both sides. Arrows retain caller-to-callee direction. Shared
methods appear once with cross-links, and cycles remain visible. A node reachable
on both sides appears on the nearer side, with ties above the focus. Shortest paths
retain execution order. Back/Forward restores exploration context and camera.

Drag to pan, scroll or pinch to zoom, or use Fit and zoom buttons. Scrolling inside
a class method list scrolls that list. Focus changes preserve zoom and center the
selected element; Fit frames the visible graph. Cmd-O opens the folder chooser;
Cmd-F focuses search. The inspector shows signatures, project ownership, locations,
relationship certainty and analyzer provenance. Source previews and function
flowcharts open separately.

Graphs retain source-declared methods and authored functions, callbacks, accessors,
and top-level execution at every visibility level. Constructors, initializer
scaffolding, compiler-created helpers, inherited reference placeholders and Object
method signatures (including explicit overrides) are excluded from the index.
Unrelated overloads remain. Removing a symbol removes its incident relationships;
paths are not reconnected through excluded code. Methods declared in generated
source files remain available through the generated-code filter. A project with
only excluded symbols produces a valid empty graph.

Production code is the default. The canvas filters separate three dimensions:

- **Code:** test code, generated code, and methods without implementation.
- **Relationship type:** calls, function references, framework/lifecycle,
  HTTP/navigation, and other relationships (including structural and bootstrap links).
- **Target resolution:** directly resolved, virtual/interface dispatch, possible
  targets, and other/unspecified analyzer certainty.

Both a relationship's type and its target resolution must be enabled, and both
endpoint methods must pass the code filters. Resolving a target does not prove
execution; passing, storing or registering a function does not establish invocation.
Details show these categories alongside the original analyzer facts and evidence.
New views enable all relationship categories. Upgrading an older saved view keeps
its code filters and resets all relationship choices to enabled once; subsequent
choices persist through reload and navigation history.

Muted solid edges are directly resolved calls. Purple dashed edges are function
references; amber dashed edges are remaining relationships. Amber outlines mark cycles.
Hidden and omitted counts reflect the active filters.
A canvas is capped at 1,500 nodes and 6,000 edges; full search, refocusing and
paged neighborhoods keep the remaining indexed methods reachable.

Graphs, diagnostics, source fingerprints and navigation are stored in SQLite under
`~/Library/Application Support/CodeCallNavigator`. Refresh builds a separate immutable
generation and publishes only on success. Failure/cancellation preserves the last
successful graph. Source/build changes mark it stale; refresh is manual.
`CODECALLNAVIGATOR_DATA_DIR` selects an isolated cache for development or acceptance checks.

**Clear cache**, beside Generate graph / Refresh, removes the selected project's
reusable inference cache. Wait for “Cache cleared · start analysis to rebuild.”,
then start analysis manually. The last successful graph and navigation remain
available. This does not clean build outputs or dependency caches. Clearing and
analysis cannot run together for the same project.

The same operation is available without opening the desktop:

```sh
codecallnavigator-engine clear-cache --project /path/to/project
```

It removes only the project's `inference.sqlite3` and its SQLite sidecars in
the graph library. An absent cache is already clear. Saved graphs and project
files remain available.
Unsafe cache paths, deletion errors and a project lock held by analysis cause a
reported failure; retry after resolving the error.

## Search classes and methods

Press Shift twice within 400 ms, use Cmd/Ctrl+F, or click Search in the toolbar.
The modal searches names anywhere in the complete loaded graph, including symbols
hidden by visibility filters. All, Classes and Methods narrow the results;
TypeScript file-backed groups are marked File. Classes without indexed methods
are not available.

Use Up/Down to select, Enter to focus the result in the graph, and Escape to close.
Class results select a class-level node; method results select a method-level
node. The selected node is centered. Results selected from a flowchart return to
the graph. Previous/Next reaches further pages. Reopening retains the query and
category for the current session. Source bodies and file paths are not searched.

## Reproduce the build

Prerequisites: Apple Silicon macOS, Rust/Cargo, Xcode command-line tools, Python
3.12+, installed .NET/JDK toolchains above, and Graphviz 16.1.2 (`dot` on PATH).

```sh
python3.13 tools/bootstrap.py
cargo build --locked --bin codecallnavigator
cargo run --locked --bin codecallnavigator
python3.13 tools/package.py
```

A pre-rename JDT cache with only `.codegraph-sha256` is not accepted by the renamed
bootstrap. Use a fresh `vendor/jdtls` cache when bootstrapping an older checkout;
the verified download writes `.codecallnavigator-sha256`.

`analyzers.lock.json`, Cargo.lock and the Java adapter dependency locks pin the source and
dependency versions. Bootstrap verifies the checked-in CallAtlas patch and refuses
to overwrite incompatible dirty checkouts. Packaging verifies the pinned sources,
bundles the analyzer artifacts, relocates Graphviz and its required dylibs, collects
third-party notices, ad hoc signs and verifies the app, and produces the ZIP.
No Homebrew installation is needed to run the packaged Graphviz.

The same production analyzer pipeline is available without opening a window:

```sh
cargo build --locked -p codecallnavigator-engine --bin codecallnavigator-engine
cargo run -p codecallnavigator-engine --bin codecallnavigator-engine -- analyze --project /path/to/project tsconfig.json
cargo run --bin codecallnavigator -- analyze fixtures/dotnet/Fixture.sln fixtures/gradle fixtures/maven/standalone/pom.xml
cargo run --bin codecallnavigator -- analyze /path/to/project/tsconfig.json
```

The standalone engine saves its working graph and verified commit snapshots in
the local graph library. Compare two analyzed revisions
with `codecallnavigator-engine compare --project /path/to/project --base HEAD~1 --head HEAD`
or compare with the current working graph using `--head WORKTREE`. See
[the engine contract](../docs/standalone-engine.md) for packaging, identities and
language extension boundaries.

Collect stage timings and work counters with an optional JSON report:

```sh
cargo run --release --bin codecallnavigator -- analyze --timings /tmp/codecallnavigator-timings.json /path/to/build
```

The native app uses the same measurements through its initial layout. Stage times
can nest and must not be summed; the CLI report covers its headless pipeline.
See [analysis performance evidence](<../.backlog/docs/history/doc-9 - Performance-methods-and-historical-measurements.md#source-evidence-performance-analysis-md>) for the
release benchmark protocol, complete graph comparisons and measured results.

## Function flowcharts

Select a Java or TypeScript method and choose **Open flowchart** to explore its
source-derived branches beside the analyzed source snapshot. Follow known project
calls, inspect uncertain targets, and return to the unchanged call graph. Recognized
Mono/Flux stages distinguish assembly from deferred callbacks. Refresh older caches
to collect flow metadata. See [function flowcharts](../docs/function-flowcharts.md) for
supported semantics and limitations.

## Graph views

**Project** is the default. Open a build module to explore its classes, then focus a
class or method to see callers and callees in the vertical canvas.

**Entry Points** shows recognized application starts, framework handlers and HTTP
routes. Each row previews the classes directly called by that entry method.
Open the entry to follow its outgoing calls from left to right. Double Shift opens
search. In the Entry Points tab, enter a route, handler or class name. A class match
shows which recognized entries can reach it and identifies possible paths.

**Boundaries** shows groups of production classes whose recorded inbound calls
enter through one gateway class. Each box shows its members and calls across its
border. Select the gateway to open the region and page through large groups.
Boundary discovery uses recorded calls across build modules.

**Overview** returns to the overview of the current view. Back and Forward move
through graph navigation history.

For command-line architecture classification using configurable rules, see
[Architectural layers](architectural-layers.md).

## Reading source on the graph

Rest the pointer over a method for 400 ms to open its current source file at the
recorded line. Hover a class card to list the source files represented by its
methods under the current filters. Click a file to read it and use Back to
return to the list.

Move into the popup to keep it open, or Pin it while exploring the graph. Drag its
bottom-right corner to resize it, scroll in either direction, and select source
text to copy it. Close or Escape dismisses it. Popup size lasts for the session;
changing the graph view clears the preview. Files are read from disk rather than
saved with the graph, with a 16 MiB limit and an explanation for unavailable files
or recorded lines. Refresh a stale graph to update its method locations.

## Engines and accuracy

C# uses compiler-backed CallAtlas. A small checked-in patch qualifies its serialized
symbol identities by compiler assembly identity and exports entry candidates plus
compiler-verified application starts; it changes no call binding.
Java uses existing java-callgraph2 4.1.0 with BCEL 6.14.0 over real Gradle or Maven compilation
output. The planned JDT LS integration failed a Java project acceptance check and
was replaced before UI implementation. No heuristic call resolver was substituted.

Java build adapters provide evaluated module/source ownership to the shared bytecode
pipeline. Maven reactors retain cross-module calls and production/test/generated
classification. Parent-only aggregators contribute module ownership and build
inputs. Nested POMs remain selectable, with outermost projects selected by default;
when both build tools share a directory, Gradle is selected initially. Overlapping
selected modules are rejected before compilation. The CLI accepts POM files and
repository folders. Profile/property controls are not added to the app.

Java lambdas use their assigned field or local variable name when source attribution
is unambiguous, for example `COST_TYPE_VALIDATION`. Anonymous callbacks show their
enclosing context and source location. Overlapping lambdas, same-line ambiguity,
and builds without debug lines use readable contextual fallbacks. Original bytecode
signatures remain available in the inspector and search. Refresh existing workspaces
to rebuild cached graphs with these labels.

TypeScript uses the selected project's installed TypeScript 5.9.x or 6.0.x compiler with
Node 24+. The bundled bridge uses public compiler APIs, configured source ownership
and source redirects for project references; no JavaScript is emitted. Install
project dependencies beforehand. CodeCallNavigator does not run npm scripts, compiler
plugins, Next.js configuration or dependency installation. Missing dependencies,
configuration/resolution/type errors and unsupported compiler versions reject the
refresh and retain the last successful graph.

The UI and CLI discover `tsconfig.json` and `tsconfig.*.json`; the standard config
is selected by default in each directory, with variants still selectable. Identical
referenced configurations share graph identities; different configurations owning
the same source are rejected. `.ts`, `.tsx`, `.mts` and `.cts` callables, anonymous
callbacks and module initializers are indexed. JavaScript/allowJs projects are deferred.

React rules recognize resolved imports, component rendering, memo/forwardRef,
static event/prop callbacks and supported hook callbacks/cleanup. Framework edges
carry explicit kinds and provenance; possible execution and references do not
establish runtime order or frequency. `useCallback` caches a function binding and
does not itself invoke that function. Next.js rules recognize standard App Router
exports under `app` or `src/app`. Pages Router, custom routing configuration,
mutable callback maps/refs and arbitrary higher-order wrappers are deferred;
dynamic delegation such as `withStableCallbacks` remains explicitly unresolved.

Only project-owned symbols are indexed. Framework-invoked declarations remain
visible even without project callers. Possible targets and callback references
retain engine provenance; they do not establish runtime execution. DI, reflection
and framework wiring are supported only where reported by the engine. C# source
generator output and some operators/dispatch candidates have upstream gaps. Java
retains compiler bridge/lambda declarations and explicit inherited/reference
placeholders with unavailable bodies; bytecode supplies lines but no columns.
Build/import errors, incomplete output, concurrent source changes and analyzer
limits reject the refresh. See [analyzer acceptance](<../.backlog/docs/history/doc-4 - Analyzer-behavior-and-regression-acceptance.md#source-evidence-analyzers-acceptance-md>)
and [pipeline evidence](<../.backlog/docs/history/doc-4 - Analyzer-behavior-and-regression-acceptance.md#source-evidence-analyzers-native-pipeline-md>).

## Validation

Source builders can inspect available repository checks with `./verify-changes.sh --help`
and `./verify-changes.sh`. These checks are separate from application use.
Maintainer prerequisites, test ownership and verification operations are documented
in [the internal verification runbook](<../.backlog/docs/testing/doc-21 - Verification-prerequisites-and-operations.md>).
