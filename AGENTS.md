
<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.55.3 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->

## Development and releases

Do development work on the permanent `develop` branch. Promote changes through a
`develop` → `main` pull request using a merge commit to retain development
history. Direct pushes to `main` are prohibited.

Use Conventional Commit subjects. `fix: retain the selected target` bumps patch,
`feat(cli): add version reporting` bumps minor, and `feat!: change the CLI
contract` bumps major. A `BREAKING CHANGE:` footer also bumps major. Maintenance
types such as `docs:`, `test:`, `ci:`, and `chore:` do not trigger a release
unless marked breaking. GitHub Actions uses the largest bump since the last
published release. See the [release runbook](<.backlog/docs/operations/doc-23 - Release-maintenance-and-publication-runbook.md>).

## Project Structure and Coding Practices

The workspace practices below apply throughout the project. For work in either
member crate, also read its scoped guide:

- [codecallnavigator-core](crates/codecallnavigator-core/AGENTS.md)
- [codecallnavigator-engine](crates/codecallnavigator-engine/AGENTS.md)

The crate guides supplement the practices and mandatory policies in this file.

## Upstream Dependency Changes

Keep all local changes to upstream projects, including vendored libraries, as
checked-in patch files under `patches/`. Upstream checkout edits must be captured
in those patches; do not rely on unrecorded edits or Git stashes to preserve them.
Document each patch's purpose, upstream base revision, and application order, and
integrate its application into the dependency bootstrap where applicable.

When updating an upstream project, reapply its patches to the new revision,
resolve any conflicts, refresh the patch files and revision/checksum metadata,
and verify the patched integration. Remove patches whose changes have landed
upstream. Avoid formatting unrelated upstream files, and scope formatting tools
to this project's files so they do not rewrite vendored sources.

## Ownership and dependencies

| Area | Responsibility |
| --- | --- |
| Root package, `src/` | Native desktop, presentation, interaction, background jobs and engine process client |
| [`codecallnavigator-core`](crates/codecallnavigator-core/AGENTS.md) | Shared contracts, graph/flow operations, canonical artifacts, discovery and storage support |
| [`codecallnavigator-engine`](crates/codecallnavigator-engine/AGENTS.md) | Standalone CLI, analysis lifecycle, build preparation and compiler-backed language adapters |
| `crates/codecallnavigator-mcp/` | Independently installed MCP adapter, public CLI wire contracts and owned process lifecycle |
| `tools/` | Analyzer resources, bootstrap, acceptance helpers and packaging |
| `fixtures/`, `tests/` | Reproducible inputs, frozen baselines and integration checks |
| `.backlog/docs/` | Internal architecture, research, testing policy and durable verification summaries |
| `docs/` | External user, installation, integration and redistribution documentation |
| `vendor/`, `patches/` | Upstream checkouts and the recorded patches applied to them |

Keep build-tool adapters separate from graph analysis and avoid duplicating
logic between the UI and CLI.

Keep production dependencies flowing from desktop and engine into core. Core
must not depend on either consumer. The desktop invokes the engine executable;
do not introduce production calls into its analyzer library. Engine dependencies
used by desktop acceptance tests are distinct from production coupling.
Use [the engine contract](docs/standalone-engine.md) for artifact, protocol and
language-extension behavior.

The MCP package communicates only with the installed CLI for graph information.
It must not depend on core, engine or desktop libraries, including test
dependencies or source inclusion. Keep project/source/artifact/database access,
graph algorithms and graph caching in the CLI; MCP owns argument/wire validation
and subprocess lifecycle. See [its contract and installation](docs/mcp.md).

## Documentation ownership

Internal project documentation belongs in Backlog documents and must be created
or updated through the Backlog CLI. This includes architecture and design
rationale, research, implementation investigations, maintainer runbooks, testing
strategy and durable verification summaries. Keep task scope and execution plans
in Backlog tasks. Use the [internal documentation index](<.backlog/docs/doc-33 - Internal-documentation-index-and-migration-manifest.md>)
to find the canonical document.

Reserve `docs/` for external user, installation, integration, public contract and
redistribution documentation. Split mixed documents by audience and link to the
canonical owner instead of duplicating content. Keep executable fixtures,
schemas, manifests, instruction entry points, package-facing skills and license
notices with their owning code or distribution.

Generated logs, screenshots, traces and reports belong in ignored artifact
directories and must not be checked in. Use `target/verification/` for new run
output; historical local captures under ignored `evidence/` may be retained.

## Publication privacy

Treat source, fixtures, Backlog records and release inputs as public. Keep
credentials, private project source and graph data, internal endpoints, personal
filesystem paths, and raw verification evidence out of these files. Summarize
findings from private workloads using generic descriptions and retain raw
evidence in ignored artifact directories.

Use synthetic or redistributable fixtures and portable paths. Before publishing
source or an archive, review the files it will include, including generated
manifests, the contents of compressed graph fixtures, and the history reachable
from any bundled Git refs. Keep redistribution notices with third-party material.

## Organizing changes

- Give each module one cohesive responsibility and a small explicit interface.
  Split by domain responsibility, such as geometry versus interaction or build
  preparation versus symbol normalization, rather than arbitrary line counts.
- Keep shared semantic decisions in core or the owning analyzer, then consume
  their results from the desktop and CLI. Avoid parallel implementations of
  identity, filtering, relationship resolution or artifact conversion.
- Keep entry points and event handlers thin. Move substantial work into named
  operations with explicit inputs and results. Prefer existing modules and
  concrete types over speculative traits, registries or generic frameworks.
- Keep public APIs deliberate; default helpers to private or `pub(crate)`.
  Document invariants and nonobvious tradeoffs near the code that enforces them.

## Rust and runtime practices

- Use domain structs and enums for meaningful states instead of loosely related
  booleans, tuples or string tags. Validate external data at its boundary and
  preserve validated invariants internally.
- Prefer borrowed inputs and clear ownership. Clone large graphs or source text
  only when the operation requires an independent copy; keep expensive work out
  of frame preparation and input handling.
- Return recoverable failures through `Result` with useful operation/path
  context. Reserve `unwrap`, `expect` and panics for demonstrated invariants or
  tests; do not silently convert failed analysis into an empty successful graph.
- Keep mutable state with its owner. Background jobs must support cancellation
  and publish results only when complete; keep blocking subprocess, filesystem
  and analysis work off the UI path.
- Preserve certainty, provenance, source locations and unsupported-case
  diagnostics. A possible relationship or reference does not prove execution.
- Keep changes focused, avoid unrelated formatting, and add dependencies only
  when existing code and standard-library facilities do not meet the need.

## Testing strategy and verification

Follow [the testing strategy](<.backlog/docs/testing/doc-12 - Testing-strategy.md>). Choose the lowest and
fastest layer that can reliably prove the behavior. Unit tests should carry most
behavioral combinations; integration tests prove real boundaries, and a smaller
set of end-to-end journeys proves the assembled application. There is no numerical
quota. Roughly one minute of warm unit-test execution is an aspiration, never a
pass/fail gate or permission to weaken verification.

- Design production decisions and transformations to take explicit inputs and
  return observable results or errors. Keep filesystem, SQLite, compiler,
  subprocess and UI effects at their owning boundaries when the design permits.
  Exercise the same production logic with in-memory data and avoid test-only
  branches or seams that exist only to substitute behavior.
- Write tests so independent cases can run in parallel whenever practical. Give
  each case its own temporary directories, mutable fixtures, environment and
  process ownership; avoid shared mutable state and order dependencies. Keep
  steps that prove one mutation/recovery sequence together. When a real shared
  resource requires serialization, record the reason and use the verification
  runner-supported serialization metadata (`serial_group` for Rust). Preserve
  native/performance exclusivity and let the runner enforce concurrency limits;
  do not rely on execution order.
- Unit tests use explicit in-memory inputs and isolated logic. Filesystem,
  database, compiler, native-window and application-process behavior belongs in
  integration or acceptance tests with real dependencies and temporary resources.
- Do not mock business behavior, fabricate successful analyzer results, or build
  replacement services that reproduce production decisions. Narrow, explicitly
  documented process/protocol fault probes are permitted for failures that real
  dependencies cannot reliably produce (blocked pipes, stalled children, malformed
  frames). These are integration tests, not evidence of successful real journeys.
- Every new expensive test must state the risk covered and why a cheaper layer
  cannot prove it. Keep tests with unique boundary value even when slow. Do not
  shorten necessary correctness/recovery timeouts to meet a timing aspiration.
- Classify each test by component, category, requirements and coverage purpose in
  the verification inventory. Location and ignored status do not define category.
  Fixture setup alone does not make a test an integration test. Preserve certainty,
  provenance, source ownership and failure-recovery assertions.
- Before removing an expensive test, map its assertions and defect scenario to
  retained coverage and demonstrate that the replacement detects the failure.

CodeScene Code Health reviews and pre-commit safeguards are optional in this
repository. Run them only when explicitly requested. This overrides any shared
skill's CodeScene requirements, including those in `backlog-task-loop`.
Verification, task completion and commits never depend on CodeScene results.

Agents must use the deterministic selector for verification and test execution:

```sh
./verify-changes.sh
./verify-changes.sh --format json
./verify-changes.sh --phase development --run
./verify-changes.sh --run
./verify-changes.sh --base origin/main --run
```

Development targets Blood. Use `./dev.sh` for the Blood app and
`./rust-reference.sh` only for manual comparison with the old desktop.
Run UI tests headlessly by default, including rendering, input and navigation.
Use a window only when the assertion absolutely requires a live platform service.
Document why an offscreen surface cannot prove that behavior. The final selector
must work on a locked Mac. Run AppKit acceptance separately on an unlocked Mac
with `./verify-changes.sh --desktop-only --run` after building the matching controls
probe in the default UI run. Report native results separately.

Reporting is the default and creates no build/evidence artifacts. The default
comparison is HEAD plus staged, unstaged and nonignored untracked changes; use
`--base REF` to include committed changes. All commands work from any directory
when invoked by their absolute path.

During implementation and while fixing failures, run only the deterministic
unit tests with `--phase development --run`. This phase runs the setup, build and
cleanup needed for the selected unit tests. A change can select zero unit tests.

After the last edit, run the complete computed final plan with `--run` and a base
that covers the whole change. If a required check fails, fix it, use the
development phase while iterating, and rerun the complete plan. Development
results cannot satisfy final verification. Use this same selector throughout
the task.

The default selector runs affected Blood tests and offscreen controls checks. Broad changes and unknown paths select the Blood suite.
Keep tests requiring the Rust reference or language analyzer, Rust suites,
consumer replays and performance suites out of development selection. Use the same policy for reporting and execution.

Unavailable prerequisites and selected checks that did not run must be reported
truthfully. Run automatically selected full verification outside the macOS sandbox
for Metal and descendant cleanup. Do not weaken selection to bypass prerequisites.

Documentation/descriptive metadata changes require content, path, syntax and diff
checks only. Do not run application builds or runtime suites for those changes.
Executable/dependency/bootstrap/packaging changes require applicable runtime checks.

Preserve incremental Blood compiler stores and build outputs. Keep test verdict
caching disabled. Each category owns an isolated test workspace and cleans its Rust outputs and
temporary fixtures/profiling copies before returning, including on failure,
timeout or catchable interruption. Stop and reap owned processes first; prove
ownership and inactivity before deletion. Never remove another run's artifacts.
Preserve downloaded Cargo caches, logs, reports, acceptance evidence, current
packages and one package rollback per app name. Cleanup failure or uncertainty
fails verification. Reclaim abandoned workspaces only after proving inactivity.
`--keep-artifacts` is an explicit diagnostic exception: report paths and sizes.
Report compilation, setup, test execution and cleanup timing separately; do not
hide rebuilding cost or weaken cleanup for apparent speed.

Run full outside the macOS sandbox so Metal and descendant cleanup are available.
Benchmarks use an isolated copied profiling workspace, never the live store.
Keep operational hang timeouts separate from performance aspirations. See
[validation prerequisites](<.backlog/docs/testing/doc-21 - Verification-prerequisites-and-operations.md#validation>). Execution records stages under
`target/verification/`, fails nonzero on failures/unavailable prerequisites, and
marks later stages not run. Use `--base <ref>` for comparisons.

Format only touched project-owned Rust files, for example
`rustfmt --edition 2024 --config skip_children=true path/to/changed.rs`.
Never format recursively into vendor sources. Do not run debug-profile
`--include-ignored`: canvas benchmarks require release mode. Perform applicable
native visual acceptance for substantial UI changes and report limitations honestly.

## Blood dependencies

For the Blood rebuild and prototypes, use only Blood's standard library
and first-party extensions published and maintained by Anomaly. Check
direct and transitive Blood packages, including test dependencies, against
their pinned upstream sources. Do not add community packages, forks or
vendored copies as substitutes. This rule leaves the Rust reference,
existing native integrations and external analyzer tools in place.

Prefer a supported first-party API when it meets the same behavior and
compatibility requirements. Where a gap remains, keep the project adapter
narrow and document its removal criteria in Backlog doc-38.

## Blood cloud development

Read [blood/AGENTS.md](blood/AGENTS.md) for the five-package rebuild and
Backlog doc-39 for Linux setup. Use the same selector on Linux. During
iteration run `./verify-changes.sh --phase cloud-unit --run`. Before handoff
run `./verify-changes.sh --phase cloud --base <starting-commit> --run`.
These phases always exercise the Blood workspace, even in a clean checkout.
Record the starting commit, tested commit, platform and pending checks in
Backlog. Use the same base for final headless verification on macOS. Run any required
AppKit checks separately with `--desktop-only` on an unlocked Mac. Cloud results cover only the
reported Blood checks. They cannot close outstanding Rust,
native, performance or packaging requirements.
