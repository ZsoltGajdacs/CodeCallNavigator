---
id: doc-38
title: Blood workspace and adapter replacement guide
type: other
created_date: '2026-12-27T19:42:49Z'
updated_date: '2026-12-28T13:56:18Z'
---
## TASK-151 workspace

Use the Rust reference in doc-37 and the planning commit on develop. Keep the two trees in one checkout. Run all Blood package commands from blood/. Commands produce disposable entry points until the owning implementation tasks deliver the products. They do not install commands, touch Rust binaries, select an active profile or sign an app.

### Apple Silicon build

Use the official arm64 Blood 0.0.25 distribution with bundled standard store e480e909 and Clang 16 or newer. The reference compiler SHA-256 is 50913458f1b8177e8a094bb49efec55f5c7d13c6fedd06feef828207a2eba1c6 and the bundled std-store/sysroot.k2 SHA-256 is ec7992c5dc738493bd6a5e23d82da63645cf621a8634bfd6c4d57615edd0e84c. The workspace pins the compiler. Core uses the first-party regex, yaml and xml packages from the v0.0.25 release with no capabilities or FFI. The lock pins the source commit and hashes. While online run `(cd blood && blood pkg fetch && blood pkg fetch --frozen)` to populate and verify the external cache. Set BLOOD_PKG_CACHE before fetching if using a nondefault cache. The selector defaults to $HOME/.cache/blood/v1/pkgs and isolates compiler stores per run. Use the existing compiler launcher. Keep Blood out of PATH changes made by installers.

For a manual development build use a new directory per run. Substitute any of core, engine, desktop, mcp or ui for the member. The selector performs independent frozen builds in owned category scratch directories.

```sh
cd blood
member=core
out=$(mktemp -d)
export BLOOD_PKG_CACHE="${BLOOD_PKG_CACHE:-$HOME/.cache/blood/v1/pkgs}"
export XDG_CACHE_HOME="$out/cache" BLOOD_DB="$out/store"
unset BLOOD_DAEMON
blood --version
blood build "ccn_$member.main" --frozen -o "$out/ccn_$member"
```

For automated verification use doc-21 and ./verify-changes.sh from the repository root. Run the development phase while iterating and the complete selected plan after the last edit. Manifest and lock changes require full verification. Treat the compiler, negative architecture cases, native tests and paired differential evidence as distinct signals.

### Product dependency policy

Keep the compiler's capability set empty until an owning task needs a specific grant. The initial checker compares complete manifest tokens, including field order, and reserves product namespace names even inside comments and strings. Unknown dependency forms require review. Keep core independent, engine and desktop on core, ui on desktop and mcp independent even in tests. Use the public CLI process contract for access to engine services. The five entry points exist solely to check compilation and linkage during bring-up.

### Upgrade and rollback

1. Record the current Git revision and compiler/store hashes. Use a disposable checkout. Install the candidate compiler alongside the current one and record its actual standard facilities and behavior.
2. Update the workspace pin, version assertions and policy examples together. Recreate package.lock using blood pkg lock, review the dependency graph and capabilities and check in any required upstream patches under patches/ per doc-32.
3. Compare both revisions using identical doc-37 inputs, order, errors, lifecycle, time and memory measurements. Evaluate the following candidates at each phase exit. Remove the custom implementation when the replacement passes the same tests and approved budgets. Record the evidence and decision here.
4. To roll back, create a detached worktree at the recorded previous revision and use its workspace pin, package.lock and matching installed SDK. Re-run the selector against isolated copies. Never downgrade a live store or replace the active Rust CLI as part of this procedure.

### Adapter decisions to revisit

These are candidates for evaluation. No adapter is authorized solely by appearing here.

| Owner | Boundary and reason | Standard replacement test |
|---|---|---|
| TASK-161 | Streaming codec for compressed canonical objects | Read Rust fixtures and round-trip Blood output in Rust with identical digests, bounds and corrupt-stream rejection |
| TASK-162 | SQLite transactions and file publication for crash recovery | Compare recovery after interruption, lock contention, cache isolation, migration and reader consistency |
| TASK-165 | Process ownership for compilers and sessions | Exercise cancellation, backpressure, orphan prevention and cleanup with real descendants |
| TASK-180 and TASK-181 | MCP framing and validation for independently installed clients | Repeat stdio contract, malformed input, disconnect and child cleanup cases without application imports |
| TASK-190 | Graphviz layout and text measurement for shared geometry | Compare routes, anchors, clipping and hit results across scales with timeouts and stale jobs |
| TASK-195 | Native UI controls and text shaping for Rune parity | Compare both themes, glyph metrics, keyboard focus, accessibility and reduced motion |
| TASK-199 and TASK-215 | Metal drawing only if standard drawing misses fidelity or frame budgets | Replay identical 300-card, 6000-edge scenes at both scales plus saved projects. Compare primitive counts, paired captures, frame times and memory before substitution |

### TASK-160 Discovery snapshots

The engine collects absolute UTF-8 POSIX paths, file bytes and raw link targets. Failed enumeration or unknown file types must stop collection. Unreadable file contents are reported when the path is selected. Core follows physical targets while separately retaining lexical bindings for fingerprints. It uses first-party XML and reads static Gradle declarations without running project builds. Replace the literal reader only after InputParity and the malformed, missing, scoped and relocated input cases pass. Unbound XML namespaces and dynamic Gradle expressions need special attention during adapter work.

### TASK-161 Canonical object encoding

For engine builds, use the selector. The simple manual build above applies to packages without native libraries. The verification builder copies the engine into a temporary workspace and compiles the encoder there. Populate the locked Cargo cache before going offline. The builder checks the zstd-sys 2.1.3+zstd.1.5.7 archive checksum against the pinned value and builds only compression and common sources. Zstandard is copyright Meta Platforms, Inc. and affiliates. Include the BSD terms from zstd/LICENSE inside that archive in any redistribution of the linked library.

The engine exposes two Zstandard symbols. Core owns the canonical split, BLAKE3, manifest validation, standard Zstandard decompression and round-trip checks. Blood 0.0.25 does not expose the required compression level and streaming frame settings through the standard encoder. Remove the adapter, build step and manifest exceptions together when ArtifactParity reproduces Rust level 9 bytes, both readers agree on manifests and payloads, and corrupted inputs fail at the same boundaries.

### TASK-162 Persistent stores

The engine owns native SQLite, descriptor-relative file operations and locks. The isolated build extracts the checksum-pinned SQLite amalgamation from libsqlite3-sys 0.39.1 and embeds the three public schema companions. No application database is opened by the tests. SQLite is public domain. The product manifest lists each allowed symbol and links the math library required by FTS5. Extension loading stays disabled.

Keep schema, ownership, retention and recovery decisions in Blood. Update the version in engine/cache.blood when changing matching, evidence or routing semantics. A mismatched implementation must recompute decisions. Replace the SQLite and filesystem adapters when StorageParity passes with the same Rust libraries, including FTS, typed binds, read-only generations, lazy capture, cancellation, stale handles, sidecars, link rejection and process death during publication. Confirm that shared readers still see a consistent generation across eviction. The filesystem adapter targets macOS and Linux.

### TASK-164 Headless substitution review

Core builds with the frozen first-party XML, regex and YAML packages and the standard JSON, compression reader and BLAKE3 facilities. No UI, database, analyzer, MCP or process capability is required by core. Keep the glob translator, static discovery adapters and source diff until direct replacements pass layer rules, InputParity and ComparisonParity, including repeated-line alignment. The pure diff keeps native link permissions out of core. Keep the flow decoder loops and typed occurrence paths until the regression cases in doc-37 can use compiler-supported replacements.

For this pin, the native verification builder targets macOS 15.0 to match the arm64 Blood linker. This does not certify execution on an older OS. The pinned encoder, SQLite and file adapters above still require byte identity, actual crash recovery and descriptor lifetime evidence before substitution. Process, Graphviz, Metal and UI decisions remain with their corresponding later milestones.
