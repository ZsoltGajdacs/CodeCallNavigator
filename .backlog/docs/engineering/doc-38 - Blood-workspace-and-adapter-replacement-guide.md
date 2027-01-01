---
id: doc-38
title: Blood workspace and adapter replacement guide
type: other
created_date: '2026-12-27T19:42:49Z'
updated_date: '2027-01-01T12:58:42Z'
---
## TASK-151 workspace

Use the Rust reference in doc-37 and the planning commit on develop. Keep the two trees in one checkout. Run all Blood package commands from blood/. Commands produce disposable entry points until the owning implementation tasks deliver the products. They do not install commands, touch Rust binaries, select an active profile or sign an app.

### Apple Silicon build

Use the official arm64 Blood 0.0.30 distribution with bundled standard store 0a10e4f8 and Apple Clang 17+ or upstream Clang 18+. The reference compiler SHA-256 is f2e9986967b3ada0822e812c0e2bb3642258170ad10f06b35ed996df7ad625c8 and the bundled std-store/sysroot.k2 SHA-256 is f6250ef9c25e46c1221606630ed0f0c5c03d533a6382a7964f4c800807f5e457. The workspace pins the compiler. Core uses the first-party regex, yaml and xml packages from the v0.0.30 release with no capabilities or FFI. The lock pins the source commit and hashes. While online run `(cd blood && blood pkg fetch && blood pkg fetch --frozen)` to populate and verify the external cache. Set BLOOD_PKG_CACHE before fetching if using a nondefault cache. The selector defaults to $HOME/.cache/blood/v1/pkgs and isolates compiler stores per run. Use the existing compiler launcher. Keep Blood out of PATH changes made by installers.

For a manual development build use a new directory per run. For the desktop command use the separate root staged by the selector. The example uses core. The selector performs independent frozen builds in owned category scratch directories.

```sh
cd blood
member=core
out=$(mktemp -d)
export BLOOD_PKG_CACHE="${BLOOD_PKG_CACHE:-$HOME/.cache/blood/v1/pkgs}"
export XDG_CACHE_HOME="$out/cache" BLOOD_DB="$out/store"
unset BLOOD_TOOLCHAIN BLOOD_STD_STORE
blood --version
blood build "ccn_$member.main" --frozen -o "$out/ccn_$member"
```

For automated verification use doc-21 and ./verify-changes.sh from the repository root. Run the development phase while iterating and the complete selected plan after the last edit. Manifest and lock changes require full verification. Treat the compiler, negative architecture cases, native tests and paired differential evidence as distinct signals.

### Product dependency policy

Keep the compiler's capability set empty until an owning task needs a specific grant. The initial checker compares complete manifest tokens, including field order, and reserves product namespace names even inside comments and strings. Unknown dependency forms require review. Keep core independent, engine and desktop on core, ui on desktop and mcp independent even in tests. Use the public CLI process contract for access to engine services. The five entry points exist solely to check compilation and linkage during bring-up.

### First-party migration for Blood 0.0.30

Follow the root and Blood agent guides for all future upgrades. Use the standard library and Anomaly-maintained packages only. Check lockfile origins, versions and grants including tests and transitive dependencies. Existing native adapters remain until the equivalent first-party behavior is demonstrated. Do not repeat TASK-220. TASK-209 measures application responsiveness and memory separately.

TASK-224 pins the workspace and three experiments to 0.0.30. The macOS arm64 archive SHA-256 is 302e8fa1c7cdf15822870f8c4577eb7fd1f4796f06beedba6f545f2ac55007ed. For rollback use revision 635feba in a separate worktree, put the retained 0.0.28 SDK first on PATH and use fresh compiler stores. Review both lock shapes including all grants before updating the integrity pins in blood_boundaries.py. The [0.0.29 release](https://github.com/anomalyco/blood/releases/tag/v0.0.29) introduces package-scoped operations and public UI APIs. The [0.0.30 release](https://github.com/anomalyco/blood/releases/tag/v0.0.30) fixes compiler and linker behavior. Non-Windows ARM64 requires Apple Clang 17+ or upstream Clang 18+.

In an isolated copy of 7cf0bb6 the 0.0.30 pin and package update refreshed 18 dependencies to c28f09053cb2fdabfd3bd6ee6aa8222ad3614309. The bundled rewrite changed yaml.parse_with to yaml.Doc.parse. Explicit core, engine, MCP and UI entry checks passed. The desktop command passed as a separate root with core. The combined check still rejected desktop/main.blood service wiring. These were compiler diagnostics only. Keep the separate command workspace and isolated stores until real builds and consumer checks demonstrate equivalent behavior.

| Owner | Candidate | Evidence required before removing code |
| --- | --- | --- |
| TASK-224 | Ffi.links and package-scoped compiler operations | Exact grants and symbols, negative boundary tests, frozen builds and independent command roots |
| TASK-225 | Window.titlebar_insets().left | Fullscreen and restoration, both scales, unchanged drag and double-click zoom. The current measurement function also installs the event monitor. |
| TASK-226 | Scene.set_host_scroll, Scene.has_pointer_capture and View.cursor | Keyboard reveal, momentum, independent offsets, virtualization, cancellation and native pointer replay. Keep the variable-height index unless the SDK provides it. |
| TASK-203, TASK-206, TASK-207 | View.editor, EditorSpec and SharedDocument | Read-only selection, highlighting, copy, large sources, independent panes and exact byte ranges. Retain project-specific source semantics. |

Keep the following adapters through this migration. Reconsider them only when the corresponding first-party capability changes.

- Core graph traversal requires deterministic edge order, parallel edges, provenance and witness parity. A shortest-path change alone does not establish these properties.
- Storage requires Rust interoperability with FTS5 unicode61 prefix indexes 2, 3 and 4 and identical Zstandard frames. Process and watch adapters require cancellation, child cleanup and observation recovery.
- MCP must preserve negotiation for 2024-11-05 and 2025-03-26. Desktop highlighting needs first-party Java and C# coverage.
- Retain Graphviz, Metal compositing and native magnification until the existing geometry, rendering and input checks pass on a supported alternative.

### Upgrade and rollback

1. Record the current Git revision and compiler/store hashes. Use a disposable checkout. Install the candidate compiler alongside the current one and record its actual standard facilities and behavior.
2. Update the workspace pin, version assertions and policy examples together. Recreate package.lock using blood pkg lock, review the dependency graph and capabilities and check in any required upstream patches under patches/ per doc-32.
3. Compare both revisions using identical doc-37 inputs, order, errors, lifecycle, time and memory measurements. Evaluate the following candidates at each phase exit. Remove the custom implementation when the replacement passes the same tests and approved budgets. Record the evidence and decision here.
4. To roll back, create a detached worktree at the recorded previous revision and use its workspace pin, package.lock and matching installed SDK. Re-run the selector against isolated copies. Never downgrade a live store or replace the active Rust CLI as part of this procedure.

### TASK-223 compiler transition

The [0.0.28 release](https://github.com/anomalyco/blood/releases/tag/v0.0.28) pins first-party sources to c3b7430d145ebedb7248e0b92a86780d14c8c211. The official macOS arm64 archive SHA-256 is 67037f4b13d6e8eacfd9f320dac2a02f9f6fe393263bed06d02ba281db2d9ee1. Start a fresh BLOOD_DB per workspace and SDK as the cache version moved from 43 to 47. For rollback use the 5a53714 workspace, locks, 0.0.26 compiler and matching store in a separate checkout.

Keep the five package boundaries. Review standard operations against the owning task fixtures before removing an adapter. In particular check bsqlite support for FTS5 unicode61 prefix indexes 2, 3 and 4, exact Zstandard frame bytes and legacy MCP handshakes. For TASK-195 evaluate ui.kit and native text editing first. Verify alert completion through EV_ALERT before relying on show_alert. Keep the Metal post-pass until visual and interaction checks and the 300-card, 6,000-edge comparison support a switch. TASK-220 records build storage and timing separately from renderer performance.

### TASK-221 compiler transition

The 0.0.26 SDK uses store vintage 33f2e756. The official macOS arm64 archive SHA-256 is d057a989731a975d68da322a5cee546b72dff5a0553ae9a7df0bf3cdbe2bf028. First-party dependencies resolve to 5e39bf1df33b6f948a10ad29dc8060682bf0233d. Use a fresh BLOOD_DB per workspace and preserve it only for repeated builds of that workspace. The daemon was removed. Use `blood pkg update` when deliberately moving the pin, then verify the lock with `blood pkg fetch --frozen` in blood/, experiments/blood/canvas-desktop/ and experiments/blood/graph-client/. The standalone canvas has no package dependencies. Blood 0.0.26 requires an entry point with services to be a root. Build the engine CLI in its own verification workspace from the same staged core, engine and native archives used by the differential probe. The probe imports the engine and cannot share its executable root.

For rollback, revision 3a495ad460443870eca6ba3ef8ee0b76b82045c662d0ab0edb2fe85083e16768 is the last committed 0.0.25 workspace before this upgrade. It excludes the in-progress TASK-169 changes. Use its own checkout and stores with the retained SDK, vintage e480e909. Do not overwrite in-progress work.

### Adapter decisions to revisit

These are candidates for evaluation. No adapter is authorized solely by appearing here.

| Owner | Boundary and reason | Standard replacement test |
|---|---|---|
| TASK-161 | Streaming codec for compressed canonical objects | Read Rust fixtures and round-trip Blood output in Rust with identical digests, bounds and corrupt-stream rejection |
| TASK-162 | SQLite transactions and file publication for crash recovery | Compare recovery after interruption, lock contention, cache isolation, migration and reader consistency |
| TASK-165 | Process ownership for compilers and sessions | Exercise cancellation, backpressure, orphan prevention and cleanup with real descendants |
| TASK-176 | pkg/watch for native notifications | Recover from missed events and overflow using authoritative fingerprint checks |
| TASK-177 and TASK-178 | pkg/git and pkg/diff for local reads and comparisons | Compare packed and dirty worktrees, staged changes and exact source spans against Rust |
| TASK-180 and TASK-181 | MCP framing and validation for independently installed clients | Repeat stdio contract, malformed input, disconnect and child cleanup cases without application imports |
| TASK-190 | Graphviz layout and text measurement for shared geometry | Compare routes, anchors, clipping and hit results across scales with timeouts and stale jobs |
| TASK-195 | Native UI controls and text shaping for Rune parity | Compare both themes, glyph metrics, keyboard focus, accessibility and reduced motion |
| TASK-199 and TASK-215 | Metal drawing only if standard drawing misses fidelity or frame budgets | Replay identical 300-card, 6000-edge scenes at both scales plus saved projects. Compare primitive counts, paired captures, frame times and memory before substitution |

### TASK-160 Discovery snapshots

The engine collects absolute UTF-8 POSIX paths, file bytes and raw link targets. Failed enumeration or unknown file types must stop collection. Unreadable file contents are reported when the path is selected. Core follows physical targets while separately retaining lexical bindings for fingerprints. It uses first-party XML and reads static Gradle declarations without running project builds. Replace the literal reader only after InputParity and the malformed, missing, scoped and relocated input cases pass. Unbound XML namespaces and dynamic Gradle expressions need special attention during adapter work.

### TASK-161 Canonical object encoding

For engine and MCP builds, use the selector to stage native archives separately for each package. The simple manual build above applies to packages without native libraries. The verification builder copies the engine into a temporary workspace and compiles the encoder there. Populate the locked Cargo cache before going offline. The builder checks the zstd-sys 2.1.3+zstd.1.5.7 archive checksum against the pinned value and builds only compression and common sources. Zstandard is copyright Meta Platforms, Inc. and affiliates. Include the BSD terms from zstd/LICENSE inside that archive in any redistribution of the linked library.

The engine exposes two Zstandard symbols. Core owns the canonical split, BLAKE3, manifest validation, standard Zstandard decompression and round-trip checks. Blood 0.0.28 does not expose the required compression level and streaming frame settings through the standard encoder. Remove the adapter, build step and manifest exceptions together when ArtifactParity reproduces Rust level 9 bytes, both readers agree on manifests and payloads, and corrupted inputs fail at the same boundaries.

### TASK-162 Persistent stores

The engine owns native SQLite, descriptor-relative file operations and locks. The isolated build extracts the checksum-pinned SQLite amalgamation from libsqlite3-sys 0.39.1 and embeds the three public schema companions. No application database is opened by the tests. SQLite is public domain. The product manifest lists each allowed symbol and links the math library required by FTS5. Extension loading stays disabled.

Keep schema, ownership, retention and recovery decisions in Blood. Update the version in engine/cache.blood when changing matching, evidence or routing semantics. A mismatched implementation must recompute decisions. Replace the SQLite and filesystem adapters when StorageParity passes with the same Rust libraries, including FTS, typed binds, read-only generations, lazy capture, cancellation, stale handles, sidecars, link rejection and process death during publication. Confirm that shared readers still see a consistent generation across eviction. The filesystem adapter targets macOS and Linux.

### TASK-164 Headless substitution review

Core builds with the frozen first-party XML, regex and YAML packages and the standard JSON, compression reader and BLAKE3 facilities. No UI, database, analyzer, MCP or process capability is required by core. Keep the glob translator, static discovery adapters and source diff until direct replacements pass layer rules, InputParity and ComparisonParity, including repeated-line alignment. The pure diff keeps native link permissions out of core. Keep the flow decoder loops and typed occurrence paths until the regression cases in doc-37 can use compiler-supported replacements.

For this pin, the native verification builder targets macOS 15.0 to match the arm64 Blood linker. This does not certify execution on an older OS. The pinned encoder, SQLite and file adapters above still require byte identity, actual crash recovery and descriptor lifetime evidence before substitution. Process, Graphviz, Metal and UI decisions remain with their corresponding later milestones.

## TASK-183 Headless replacement review

Blood 0.0.26 SDK inspection for the paired distribution found no drop-in replacements for these remaining operations. This is a compatibility review. No rejected candidate was performance-qualified.

- SQLite. The shipping bsqlite README excludes the FTS5 prefix option used by store_publish.blood (2, 3 and 4). Keep pinned SQLite and descriptor locks until StorageParity proves index and sidecar compatibility, interrupted publication, reader protection, eviction and link rejection.
- Zstandard. The standard streaming reader is in use. The encoder signature lacks level selection. Keep the pinned level-9 writer without a pledged size until ArtifactParity reproduces canonical bytes, corruption handling and bounded memory.
- Process ownership. spawn_io supports groups, timed reads and abort. It lacks detached descendant identity tracking before reaping the leader. Keep blood/native/process.c until the engine and MCP fault suites pass with blocked pipes, cancellation, dropped clients and TERM-resistant descendants.
- Transport. Keep the frozen jsonrpc codec. The SDK MCP package upgrades the two legacy handshakes and its stdio runner uses blocking frame I/O. Require legacy echo, partial writes, cancellation, size limits and all installed Rust and Blood combinations before replacing the local session code.

For each replacement run the same isolated library upgrade, failure recovery and cold and warm process-tree measurements as the shipping pair. Compare like platforms and workload sizes before removing the current implementation.

## TASK-194 Headless desktop handoff

The composition root provides ccn_desktop.DesktopHost once and calls with_desktop with an engine path, independent workspace database path and event loop. Keep one Desktop per scope. The pump drains completed work and queues requests. It never waits for a worker. Open and Retry issue their own ticket. Restore and ImportCopy are explicit actions. Dispatch against the painted revision, republish using a reader from the same owner, and release every retained view with release_view. A successful Save needs a subsequent publication with saving false and no storage error. Let work settle before leaving the scope when changes must persist. Shutdown stops the observer, query sessions and writer and joins their tasks.

The UI package has the scheduler ceiling required for composition. Its only product import is desktop. Direct process, filesystem and storage access remain forbidden. The standalone verification consumer replaces only the staged presentation entry. Its public actions, two real analyzed projects and observed child lifetimes guard against hidden reliance on package-private fixtures.

- Keep process ownership and SQL in the two existing bridges. Use the same removal gates as TASK-183 plus workspace import, stale completion and process-tree cleanup checks. Keep query definitions and graph semantics in the CLI and core. Desktop owns worker identity, derived scores, layout, navigation, presentation data and hit results.
- Use SDK motion and syntax where their output matches. Replace TSX masking and Java/C# scanning only after byte ranges and UTF-8/UTF-16 selections agree. Keep fuzzy in test dependencies until ties, containment and Unicode match the lookup and explorer fixtures.
- Retain Graphviz and the map router until a candidate matches edge identity, layout units, trace anchors, clipping and route hits. Test dense expanded maps separately for contact refinement and TASK-146 design approval. Keep the current PATH lookup until distribution supplies a tested packaged resolver.
- Keep shared section readers and explicit stamps until a replacement passes clean view comparisons, full-containment translation, clipped paint, generation swaps and last-reader retention. Include both per-thread allocation counters and process memory in comparisons.

## TASK-195 Presentation adapters

ccn_ui uses the pinned ui and svg packages for presentation. Only ui gets the live relayout callback. The sole application bridge reads effective AppKit appearance. Remove it when Window follows system appearance and the light to dark to light desktop probe passes without polling. The probe changes only its own application appearance. Linux headless tests supply both palettes directly.

Keep the styled View controls until ui.kit reproduces the Rune spacing, state colors, font sizes, icon paths and focus order. Use the existing MenuState and TextField editing paths. Use LengthLimit only where a reference field imposes a length limit. A new cap would change accepted paths or source text. Compare measured Inter and system monospace text with the Metal control sheet before changing shaping. Return only desktop TextMetrics across the boundary. Keep accessibility names on actionable nodes. Replace selectable buttons with radio semantics once the native bridge preserves names and selection.

## TASK-196 Native workspace shell

ccn_ui.main opens the Blood standard window. For a development build pass the CLI executable, an absolute independent Blood workspace database path and the Rune assets directory in that order. From the repository root the defaults are ccnavigator on PATH, a dedicated hidden SQLite database under HOME, and vendor/rune/crates/rune/assets. Desktop resolves launch arguments. Presentation passes only measurements, logical dimensions and typed actions back to the desktop owner. Use the same caller thread for the desktop callback and the window. Blood 0.0.28 needs @inline on with_desktop to distinguish the synchronous callback from its explicitly forked worker lanes. Recheck that annotation on compiler updates.

Retain the standard SDK menus, input and clipboard routing, scrollers, full screen and live resize. Recheck the AppKit bridge when the window API exposes reduced motion, titlebar safe area and a draggable identity strip. The small Linux fallback exists for headless builds. Replacement requires the same AppKit and paired layout cases, including no inset during full screen and a restored inset afterward. The UI owns drag capture. Desktop owns widths, history isolation, visibility and constraints. The 48 pt allowance belongs only to the width budget. The reference has no extra vertical strip.

Wire each subsequent feature into its own view and route. TASK-197 owns folder choice, project and analysis popovers. TASK-200 owns the rendered scene and graph controls. TASK-202 fills Files, Inspector and symbol search. TASK-207 owns the comparison workspace. Empty containers are shell coverage only.

## TASK-199 · Graph drawing adapter

Use graph_renderer.blood for presentation. Open a renderer once per window and dispose it before the window closes. The standard path remains available when the native host cannot attach. Keep the two standard consumers for qualification. The custom Metal pass exists because dense standard drawing and a single batched triangle mesh both exceeded the frame budget at each scale in doc-37.

Keep graph ancestors transparent behind the SDK cards and controls. The native pass clips to the graph viewport and places round line segments and arrowheads behind the existing alpha using reverse paint order, then supplies the opaque canvas background. Apply the prepared paint offset once and keep the viewport origin distinct. Upload only on a changed scene or paint transform. The adapter owns GPU resources and drawing. The desktop retains scene, routes, navigation, labels and hit testing.

Remove this path when a standard consumer passes TASK-215 for counts, ordering, caps, clip, text bounds, hit targets, resource lifetime and memory with both fixtures. Require matched visual quality and GPU-complete dense median and p95 within 16.67 ms at both 1× and 2×. Rerun the same release selector after an SDK upgrade. A successful build or an improved saved-scene average alone is insufficient.

## TASK-197 · Native dialogs

Blood 0.0.28 ui.desktop owns folder selection and the alert sheet for destructive cache removal. The alert is an additional confirmation step. Escape cancels and Space activates the focused confirmation button. Check both the current project request and alert identity before applying the result. Retain ordinary failure diagnostics inline for review and retry. Desktop owns project switching, build choices, progress and completed graph publication.

The Mac acceptance helper observes creation of the real open panel and restores the original method before returning it. This hook is test-only. Replace it when the SDK offers direct panel automation. Recheck Unicode paths, approval, dismissal and focus return from both entry points. Keep the unautomated positive chooser handoff in TASK-208 visual review.

## TASK-215 · Graph renderer lifetime and replacement evidence

Run the native substitution check on every candidate. Test zero-drop traces per window, glyph emission and resolved clips, not just declaration totals. A successful Metal detach means the post-pass was unregistered under the SDK lock and its weak owner reference cleared. The host can then be reused. GPU resources retained by in-flight commands may finish later. Retained RSS alone does not demonstrate a leaked pass. Check independent per-process RSS before frames, after frames and at peak alongside the visual and latency criteria above. Keep the two standard consumers and the grouped boundary scene. Review doc-37 and repeat these comparisons on SDK upgrades.

## TASK-198 · Session authorization and diagnostic text

Use direct opt-in from Analysis details as in Rune. Dispatch against the painted desktop revision and reject consent following another queued command that could retarget it. Keep authorization in the current session. A target or project change revokes it. Attempt cancellation leaves the observer active. Manual work waits for monitor retirement and can be cancelled separately. Never authorize analysis from a retry of passive verification.

Blood 0.0.28 text boxes wrap the diagnostic paths. The current row selection and Cmd-C shortcut copy whole entries. Replace this behavior with selectable read-only wrapped text when the SDK supports range selection without editing, preserving keyboard copy and the independent full-report action. Exercise Unicode paths, quote escaping, nested scrolling, omissions and refresh while selected. Generic non-capability transport errors use the fallback label because the observer has no separate error-origin field.

## TASK-200 · Canvas input and compositing

Blood 0.0.28 masked input handles capture, cancellation and nested scrolling. Host wheel flags distinguish momentum, notch and page events. AppKit supplies magnification and the native double-click interval. Remove these bridges when the SDK exposes equivalent window-scoped events and timing. Require the same anchor, click deadline, held second press, nested scroll, overlay exclusion, blur and drag cancellation tests before switching. Linux has no native pinch support.

The Metal pass needs transparent ancestors only over its canvas. Paint the side panes explicitly and give method and badge buttons clear surfaces. An initial capture exposed transparent side panes and unreadable dark-on-dark method rows in light mode. Regression samples in canvas_gpu_performance.rs now check those pane and method surfaces plus grey, purple and amber links. Mac changes-fiscandz passed at both scales. The dense graph-only Metal median/p95 was 4.76/5.29 ms at 1× and 5.02/8.33 ms at 2× over 30 measured frames. These are offscreen GPU completion times. The five assembled workspace frames are correctness captures outside timing. Repeat under a live window in TASK-209.

## TASK-201 · Project navigation

Desktop owns group membership, endpoints, history and camera restoration. UI displays prepared labels, sends actions and coalesces navigation saves after 400 ms of inactivity. Rust imports retain hierarchy by default. Only an explicit Blood project_grouping selects another presentation. Use compact UTF-8 group identifiers and build, project and file together for architecture assignments.

Retain the per-class scroll offsets until an SDK list can preserve independent positions and accessibility under graph zoom and camera motion. Require the two-list scene probe and live pointer replay before replacement. Verify pending, empty and failed layouts with the inspector closed, including Retry after a previous nonempty scene.

## TASK-202 · Explorer and search lists

Files uses a native scroll container, fixed 32 pt rows and spacers outside the mounted range. Keep SDK momentum and the focused graph when a file is selected. Search uses the measured row rectangles with Scene.scroll_range_of because wrapped results vary in height. Consider shift_list when the standard list handles both native momentum and the required row heights. Recheck offscreen reveal, category change, keyboard travel and resize without a selection jump.

Use the SDK text field for editing and undo. The current host reports aggregate modifier changes. Retire the Shift sequence when a standard shortcut supports two standalone press and release pairs within 400 ms, including overlap, chord and focus loss tests. Replace whole-value copying of wrapped signatures, provenance and evidence when a read-only multiline control permits selecting substrings without losing wrapping or keyboard access. Review SF Symbols against Rune file-type glyphs during native acceptance.

## TASK-204 · Entry listings

The desktop query worker retains one completed entry catalog keyed by pinned descriptor and filter. Only the requested range gets preview geometry. Offset changes inside the mounted range must preserve in-flight work. The overview camera and listing scale and offsets remain independent. Listing zoom defaults to 1 for Rust imports. Search return uses a temporary symbol anchor until the first visible range is reported.

Keep a cumulative row-height index and native vertical scroll container until the SDK supports variable-height virtualization and horizontal scroll with momentum in one control. The replacement must pass the 78-row headless test, witness return, zoom, filter and native trackpad tests. Listing previews use the existing graph paint functions and the desktop stroke clipper. Verify omission text, possible-call dashes and clipping before a renderer change.

## TASK-225 titlebar clearance

Window.titlebar_insets().left replaces the AppKit measurement. The remaining ccn_install_titlebar_drag monitor handles dragging the 42 pt band, excludes system buttons and fullscreen, and handles double-click zoom. Remove it only when the SDK provides those behaviors on the same hit regions. Retest the shell probe and include the window controls in TASK-208.

## TASK-226 scrolling and pointer feedback

Blood 0.0.30 owns scroll writes and repaint through Scene.set_host_scroll with .Settled. Files and Entry Points still invalidate when the mounted rows change. Search uses measured row bounds. A Search or menu reveal on open or key travel must settle even if the row is already visible. Otherwise the earlier wheel target can move the newly focused row out of view. Leave wheel motion alone between these actions.

Keep the displayed offset read through scene.eph.scroll_at until Scene exposes the current interpolated position. In the long menu test a notched wheel changes Scene.scroll_of immediately while option 61 is still on screen. Using the target for row geometry at that point would move the viewport too soon. Retest the wheel followed by Up, variable-height Search rows, Files overscan and Entry Points restoration before removing the read.

Both pane dividers declare View.cursor. The custom loop forwards Scene.cursor to Window.set_cursor, which caches the applied shape. Scene.has_pointer_capture confirms capture and release in the tests. It returns true for either a divider drag or graph input capture. That flag alone cannot determine which width to restore on cancellation or where a graph drag started after crossing the canvas edge. Retain the origin, starting width and graph gesture state until the SDK supplies owner-specific drag state with cancellation and off-canvas release. Preserve the platform magnification path.
