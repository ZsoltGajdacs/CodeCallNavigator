---
id: doc-37
title: Blood parity inventory and Rust reference
type: other
created_date: '2026-12-27T19:38:14Z'
updated_date: '2027-01-02T10:03:47Z'
---
## TASK-150 reference and restore

Use `cd964c4d64113d12120916115a4da9db5830884dfd9bc9e1713c6d6686dde51b` for the committed Rust baseline and `335988f297240c9098b10979198fa3f1668f5359eba13c0691bee3b4bbbbd93d` for the planning checkout including TASK-146. The second commit captures the full source overlay. Its Backlog-only changes do not enter the manifest. The installed 0.1.0 CLI and older packaged desktop are secondary comparison points. Neither establishes checkout parity.

In a clean clone containing both commits, create separate detached worktrees in unused directories. Use the same platform, doc-21 prerequisites and bootstrap in both. Keep generated profiles and evidence isolated. To reproduce the manifest, run the following from the candidate worktree. Compare the output against the block below, including the final newline and two spaces before each path.

```sh
git worktree add --detach ../ccn-reference cd964c4d64113d12120916115a4da9db5830884dfd9bc9e1713c6d6686dde51b
git worktree add --detach ../ccn-candidate 335988f297240c9098b10979198fa3f1668f5359eba13c0691bee3b4bbbbd93d
cd ../ccn-candidate
export LC_ALL=C
git rev-parse HEAD^
git diff --name-only HEAD^ HEAD -- ':!.backlog' | while IFS= read -r file
do
  shasum -a 256 "$file"
done
```

Verified all 36 Git blobs against the planning manifest, SHA-256 `6c3c453ccbbfc9272a4bca438299c24834cd528891fcdf723ad5413ce150f927`. The following 9 paths were untracked at planning time. The remaining 27 were modified.

- `src/projection/boundary_overview/call_map.rs`
- `src/projection/boundary_overview/call_map_layout.rs`
- `src/projection/boundary_overview/call_map_measure.rs`
- `src/projection/boundary_overview/map_geometry.rs`
- `src/projection/boundary_overview/routing_map.rs`
- `src/projection/boundary_overview/routing_prototype.rs`
- `src/projection/route_geometry.rs`
- `src/view/graph_canvas/call_map.rs`
- `src/view/graph_canvas/call_map_inspector.rs`

```text
cd964c4d64113d12120916115a4da9db5830884dfd9bc9e1713c6d6686dde51b
747f79558f50446200ca4791219e3cb224332a7f9d525af6799ac1a47abd14af  crates/codecallnavigator-core/src/query/invocation_boundaries.rs
1dadf740f20d029a8bb9e55f37e709480ae96ea995387d3ce050962e194cd21f  crates/codecallnavigator-core/src/query/invocation_boundaries/overview.rs
662647cb527fda80a475ff46e9089bad8f9789186909d2a4331af49b6b690532  crates/codecallnavigator-core/src/query/invocation_boundaries/tests.rs
5b35c66f08ee29d35bc1fecf1a0c028fb11768ea0c6e16b77395df7566f856d5  docs/standalone-engine.md
b826959a122c6339db11d0066fb0abd0b32ca4634149d109ee8140240f0586a6  src/boundary_selection.rs
af70e71267bd8788374f9689c1ed8db5502fac452b35c5f4f5fa58008589ee5a  src/connection_overview_tests.rs
c65106f03afa61687a13d935a82e1c4fad5cd33933057dc6c5e1948437d0ae18  src/edges/boundary_bundles.rs
b8b5a8151ef09aa11f52fedea7420b8c350ac8b935578a2a8ec5c2991e918e7c  src/edges/display.rs
e636906d7914b10a952ea53909f8c437bf3a16a323f143df3d6aafaeea5c71a2  src/edges/geometry.rs
08769e5cb4b5ee81ec135492f3a336c7c6ed55da35a1e8722cb954435f8317e6  src/graph_queries/connection_canvas.rs
e93e281f2c3b4bd6c0d356995660345cebe63add886727ec964dbbff0e103065  src/projection.rs
c1ff579b37dab675b24a24ff9c2461f11276f6f984452dcbef2b1ba6c964a4fd  src/projection/boundary_overview.rs
4bcee0075b72717ae423947bb7984eaeab8559ba61ea15c69673e7d414eeaff0  src/projection/boundary_overview/call_map.rs
26da0f05eb3216496bd332a6185bd810ab5cc7297d8f3e829cdb44f4fba50b4a  src/projection/boundary_overview/call_map_layout.rs
be62f09d4b718121aba6223c150bbfea245b578fdb6e79874af094aa22924962  src/projection/boundary_overview/call_map_measure.rs
ef36640fbef7e00a5e5d291b827731e9b0287eb51f60a0348cb0860f2208b847  src/projection/boundary_overview/map_geometry.rs
c3ffa0b21f7b415eb186879a6fcac39fab1558acc2c218360e5f71507c13d1a8  src/projection/boundary_overview/placement.rs
841d32e3c41a663a683ee116f4a0aff0628d1dc4a273f5e71e1b4ea596c0cb1c  src/projection/boundary_overview/placement_areas.rs
830a7ef24178804be6cb2e8fa107d69c0a106acce037e64995a70aab860cbcc9  src/projection/boundary_overview/routing.rs
baac02fa8f9843b6c5ce1820f900fb639c47911caf5c82e99648420266068fdd  src/projection/boundary_overview/routing_map.rs
7915d340313863e04e2ab8ff4b93241749204cc8abd131c106d74d2585ef5e1f  src/projection/boundary_overview/routing_paths.rs
ed5098fcc9ebf92e57d9337c04bd174e2c49a17394baa0e1656dc5059da72871  src/projection/boundary_overview/routing_prototype.rs
76f28d6b69bc514864274478e370dfdd31d4220725c02a173ff579717cd0153d  src/projection/boundary_overview/tests.rs
e9c2b1bcb153f18d20d3d83a792c4b1693324448f6e742f996ff3acd7695343a  src/projection/boundary_overview/topology.rs
36351e670b01631544129368de6e89f240568d4f0337dc004eb14efd237f1b79  src/projection/boundary_overview/trace.rs
a79e0125df5c9bc8ef5dd04405af94e52b7914b6dc4ecd621c9b66f9f8c2c246  src/projection/connection_overview.rs
19f78ac7b73f033513cbe243a6b03e40a8f38ee1ce64572f9db0277acacfb0ce  src/projection/route_geometry.rs
7b6da9ce885efa7725f34d423da1ffe22f5e15562b83b9a7d617cbc66f8b488c  src/ui_tests/cli_backend.rs
7c93d640b5a4affb5af1b21926075800e3dfc33624965098212a5cdc3e65901d  src/ui_tests/cli_backend/architecture.rs
17622f0761d0e94be9274ba15ee247c996fce300cc9df97fbbad913352f2359a  src/ui_tests/cli_backend/boundary_selection.rs
5ae2fcdeaae230314f37727f8deb8d6ddc51f13d821f9cb2961994111eea6648  src/ui_tests/cli_backend/rust.rs
775fb5c42c70c264e1195934b5beea38b72786548daf2ff5cda5970326ded251  src/view/architecture_status.rs
49e51196395dcaa9a923bac8a1825b461f5b7b0e1dad5be4d6288b2271e3830b  src/view/graph_canvas.rs
f257f31b69d56d00b03ce44d12df652be040ff82410700a3327912d4e7ee8c82  src/view/graph_canvas/call_map.rs
fa6ab78fd51d1979bbe15ce25aeb489e92b3fde715c7e13f086c17b4c4d9b42f  src/view/graph_canvas/call_map_inspector.rs
6a00eb70a4d0e6063b65b7a6c95f929397197fcfb78d412e614dca716cbc1fa6  tools/verification/test-inventory.json
```

### Environment and dependencies

Apple Silicon, macOS 27.2.1, Apple clang 21.0.0, Git 2.98.0, Python 3.15.3, Graphviz 16.1.2, Blood 0.0.25 store e480e909. At freeze time Rust and Cargo were absent from PATH and only .NET 10.0.405 was visible. The selector stopped at prerequisites before compiling. This is a source inventory, with runtime comparison results pending. Keep the actual compiler versions alongside each run.

Use Cargo.lock (SHA-256 f48401cd228182b28dbdb7834105fcdbc5939d07160aec7715a227c2682f87a7) and analyzers.lock.json (1d20073e326880bba865502bad80a4500c5bf2fdba64a877eb2ffbc34953f47e). Follow doc-32 and tools/bootstrap.py. Verified active patches against the lock for Rune 8fa6403ae9c34b502f22cf04946bd803bb18d7da and CallAtlas 916c2419c0cdb91b5b86b84df4842dadb17bb6b4. Do not stack historical patches.

### Repeatable capture controls

Use a fresh isolated profile for each product and a separate copy of the same saved generation for every paired replay. Record the fixture digest, generation, project roots, filters, selected IDs, logical bounds, backing scale, camera center and zoom with each pair. Reject mismatched inputs. Use 1420 × 900 logical points and repeat at 1050 × 768 and 1717 × 1341. Capture both system appearances at 1× and 2×, normal and reduced motion, US English and default text scaling. Match src/theme.rs system UI 14 pt at 400 and 550 weight with 20 pt line height, compact 18 pt line height and SystemMono for code. Preserve OS font versions. Record unavailable display modes separately.

Use the explicit --scene fixture from src/main.rs with six symbols and six relationships, fixture/project/Start at depth four, Fit and default filters. Capture the settled frame, select Start, zoom in one step at viewport center, pan 120 points right and 60 down over 500 ms, release, Fit and return via history. For dense-canvas use 300 cards and 6000 edges, identical visible counts and Fit before each run. Keep saved-canvas, cached and cached-focus tied to the copied profile. Replay class-tree, method-tree, method-callers, method-callees, graph-motion, function-flow, source-preview and source-files from their initial cameras. Capture at rest, mid-transition and after settling. Compare hit targets and selected IDs alongside pixels.

For real projects start from clean fixture copies under fixtures/. Open a valid build, search, focus a result and preserve the last good graph. Switch to an empty folder, then a copy with a compiler error. Capture no-build, failure, cancel and retry, restore the original inputs and verify recovery. For source errors remove a file only in the copy after analysis, request preview, restore it and retry. Never publish private captures. Keep evidence under target/verification/.

### Reviewed differences

| Reference | Difference | Disposition |
|---|---|---|
| 335988f vs parent | TASK-146 Call map changes | Compare separately pending design and compatibility review |
| TASK-147 to TASK-149 | Simplified rendering and Rust CLI backed experiments | Measurement context only |
| f6f0a3c · TASK-216 | C# build preparation for restricted GUI launches checks an absolute DOTNET_ROOT after PATH and before platform defaults | Independent code review and configured_dotnet_root_precedes_system_fallbacks passed. The native light Worktree replay passed under the restricted PATH. See the native acceptance results below. Preserve the frozen source hashes. TASK-170 should cover the configured SDK case. |

For every subsequent Rust delta append commit, affected inventory IDs, observed change, decision, reviewer and replacement evidence before changing any expectation. No custom Blood code is required to freeze the reference.

## Surface index

This is a catalog of reference cases, not a record of passed tests. Resolve named tests in `tools/verification/test-inventory.json` at the checkpoint. Each prose case specifies a capture to perform under the fixed controls. Use isolated copies of the named inputs. Unless marked otherwise, rows target current Rust behavior. A shipped binary may predate that behavior. Preserve both raw output and failure context locally.

Both `ccnavigator` and `codecallnavigator-engine` use the parser in `crates/codecallnavigator-engine/src/entrypoints/arguments.rs`. Compare standard output, standard error, status, file mutations and cancellation. For query operations send v2 JSON through one-shot and negotiated session transports where supported. Repeat against a stale generation.

### Engine commands

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `--help/-h` | `crates/codecallnavigator-engine/src/entrypoints/arguments.rs` | TASK-166 | `path_command_exposes_the_same_public_contract` |
| `--version/-V` | `crates/codecallnavigator-engine/src/entrypoints/arguments.rs` | TASK-166 | Compare both aliases and both executables with the package version. Reject extra arguments. |
| `capabilities` | `crates/codecallnavigator-engine/src/entrypoints/arguments.rs` | TASK-166 | `capabilities_and_missing_graph_are_machine_readable` |
| `query` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `queries_preserve_stable_ids_uncertainty_source_and_bounds` |
| `query-session` | `crates/codecallnavigator-engine/src/entrypoints/query_session.rs` | TASK-167 | `session_rechecks_inputs_and_rejects_replaced_generations` |
| `observe` | `crates/codecallnavigator-engine/src/entrypoints/observer.rs` | TASK-176 | `observer_stream_emits_initial_and_stale_repairs_then_exits_on_eof` |
| `discover` | `crates/codecallnavigator-engine/src/analyzers/build_discovery.rs` | TASK-169 | Discover a copy of fixtures and then a missing project. Compare target order and labels. |
| `analyze` | `crates/codecallnavigator-engine/src/entrypoints/analysis.rs` | TASK-169 | `cargo_analysis_publishes_queryable_views_and_verified_feature_variants` |
| `watch` | `crates/codecallnavigator-engine/src/entrypoints/analysis.rs` | TASK-176 | Start on a TypeScript project, edit one source, await publication and terminate. Check descendants and last valid graph. |
| `verify` | `crates/codecallnavigator-engine/src/entrypoints/verification.rs` | TASK-176 | `cli_checks_inputs_preserves_bytes_and_reports_mixed_failures` |
| `clear-cache` | `crates/codecallnavigator-engine/src/entrypoints/arguments.rs` | TASK-169 | `cli_clears_only_inference_cache_and_is_idempotent` |
| `graph-path` | `crates/codecallnavigator-engine/src/entrypoints/arguments.rs` | TASK-166 | Request --project for a copied project with and without a graph and compare path and exit status. |
| `compare` | `crates/codecallnavigator-engine/src/entrypoints/comparison.rs` | TASK-178 | `committed_comparison_needs_no_working_graph_or_linked_checkout` |
| `impact-preview` | `crates/codecallnavigator-engine/src/entrypoints/impact_preview.rs` | TASK-178 | Compare two local commits changing a called method. Capture affected callers and a missing revision error. |
| `snapshot-status` | `crates/codecallnavigator-engine/src/entrypoints/snapshots.rs` | TASK-177 | Check local HEAD before and after preparation. Compare variants and missing status. |
| `prepare-snapshot` | `crates/codecallnavigator-engine/src/entrypoints/snapshots.rs` | TASK-177 | `prepared_and_retained_graphs_compare_across_worktrees` |
| `serve-once` | `crates/codecallnavigator-engine/src/entrypoints/machine.rs` | TASK-166 | `initial_request_eof_and_malformed_protocol_fail_without_replacing_graph` |
| `analysis-session` | `crates/codecallnavigator-engine/src/entrypoints/analysis_session.rs` | TASK-169 | Start analysis on a copied build, cancel, close stdin and verify child cleanup. |
| `analyze-native` | `crates/codecallnavigator-engine/src/entrypoints/arguments.rs` | TASK-169 | Compare native target output on fixtures/dotnet/Fixture.sln and the missing-target error. |

### Query operations

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `flow_resources` | `crates/codecallnavigator-engine/src/entrypoints/query_session.rs` | TASK-168 | `flow_resources::session_residency_is_explicit_and_structure_stays_lazy` |
| `status` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `path_command_exposes_the_same_public_contract` |
| `freshness` | `crates/codecallnavigator-core/src/freshness.rs` | TASK-176 | `query_freshness_is_bounded_while_verify_retains_the_complete_report` |
| `snapshot` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `snapshot_preserves_recorded_analyzer_versions` |
| `inspect` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `inspector_and_render_metadata_preserve_large_graph_and_parallel_relationships` |
| `live_source` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `live_file_and_architecture_operations_remain_explicit` |
| `architecture` | `crates/codecallnavigator-core/src/architecture.rs` | TASK-157, TASK-167 | `architecture_session_cache_distinguishes_configuration_roots` |
| `search` | `crates/codecallnavigator-core/src/search.rs` | TASK-155, TASK-167 | `class_search_does_not_expand_all_member_identities` |
| `entry_points` | `crates/codecallnavigator-core/src/entry_points.rs` | TASK-155, TASK-167 | `generation_bound_entry_and_boundary_queries_round_trip_saved_graph` |
| `invocation_boundaries` | `crates/codecallnavigator-core/src/query/invocation_boundaries.rs` | TASK-156, TASK-167 | `generation_bound_entry_and_boundary_queries_round_trip_saved_graph` |
| `architecture_boundaries` | `crates/codecallnavigator-core/src/architecture.rs` | TASK-157, TASK-167 | `generation_bound_entry_and_boundary_queries_round_trip_saved_graph` |
| `symbol` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `queries_preserve_stable_ids_uncertainty_source_and_bounds` |
| `source` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `queries_preserve_stable_ids_uncertainty_source_and_bounds` |
| `explorer` | `crates/codecallnavigator-engine/src/entrypoints/query.rs` | TASK-167 | `explorer_includes_hidden_entries_and_does_not_follow_symlinks` |
| `selection` | `crates/codecallnavigator-core/src/query.rs` | TASK-154, TASK-167 | `render_membership_is_complete_while_agent_selection_is_bounded` |
| `render_selection` | `crates/codecallnavigator-core/src/query.rs` | TASK-154, TASK-167 | `render_membership_is_complete_while_agent_selection_is_bounded` |
| `neighbors` | `crates/codecallnavigator-core/src/query.rs` | TASK-154, TASK-167 | `queries_preserve_stable_ids_uncertainty_source_and_bounds` |
| `flow` | `crates/codecallnavigator-core/src/flow.rs` | TASK-158, TASK-168 | `csharp_flow_queries_keep_exact_snapshot_and_overload_targets_without_dotnet` |
| `compare` | `crates/codecallnavigator-engine/src/entrypoints/comparison.rs` | TASK-163, TASK-178 | `comparison_identity_keeps_the_original_endpoint_tuple_and_field_serialization` |
| `comparison_changes` | `crates/codecallnavigator-engine/src/entrypoints/comparison_changes.rs` | TASK-178 | `change_pages_and_source_diff_use_the_same_saved_revision_binding` |
| `git_comparison_changes` | `crates/codecallnavigator-engine/src/entrypoints/git_comparison_changes.rs` | TASK-178 | `git_source_pages_survive_missing_graphs_and_require_reload_after_edits` |
| `class_flow_comparison` | `crates/codecallnavigator-engine/src/entrypoints/class_flow_comparison.rs` | TASK-178 | `committed_catalog_and_detail_use_endpoint_source_and_targets_without_working_graph` |
| `class_comparison_source` | `crates/codecallnavigator-engine/src/entrypoints/class_comparison_source.rs` | TASK-178 | `change_pages_and_source_diff_use_the_same_saved_revision_binding` |
| `flow_comparison` | `crates/codecallnavigator-engine/src/entrypoints/flow_comparison.rs` | TASK-178 | `session::session_and_oneshot_match_without_using_or_mutating_current_graph` |
| `flow_expansion` | `crates/codecallnavigator-engine/src/entrypoints/flow_expansion.rs` | TASK-159, TASK-168 | `expansion_cli_is_generation_bound_and_keeps_ordinary_flow_unchanged` |
| `snapshot_status` | `crates/codecallnavigator-engine/src/entrypoints/snapshots.rs` | TASK-177 | Inspect retained and absent revisions in the same project before and after preparing HEAD. |
| `impact_preview` | `crates/codecallnavigator-engine/src/entrypoints/impact_preview.rs` | TASK-163, TASK-178 | Repeat the impact-preview command case over JSON and compare affected identities and paging. |

For each MCP tool capture tools/list schema and tools/call over stdio with a copied project, then omit project and verify rejection. Compare with the corresponding direct CLI result. Also exercise unsupported optional capabilities, disconnect and cancellation through TASK-181.

### MCP catalog

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `compare_graphs` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_comparison_preserves_cli_pages_metadata_and_errors` |
| `compare_function_flows` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_comparison_preserves_cli_pages_metadata_and_errors` |
| `preview_graph_impact` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_comparison_preserves_cli_pages_metadata_and_errors` |
| `graph_snapshot_status` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_snapshot_preparation_and_comparison_preserve_cli_results` |
| `prepare_graph_snapshot` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_snapshot_preparation_and_comparison_preserve_cli_results` |
| `compare_changes` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_comparison_preserves_cli_pages_metadata_and_errors` |
| `compare_source_changes` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_comparison_preserves_cli_pages_metadata_and_errors` |
| `compare_class_flows` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_comparison_preserves_cli_pages_metadata_and_errors` |
| `entry_points` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `invocation_boundaries` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `architecture_boundaries` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `graph_status` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `graph_freshness` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_freshness_preserves_cli_observations_and_generation_errors` |
| `find_symbols` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `symbol_details` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `graph_section` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `neighbors` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `symbol_source` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `function_flow` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `explore_directory` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `discover_builds` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |
| `refresh_graph` | `crates/codecallnavigator-mcp/src/tools.rs` | TASK-180, TASK-181 | `real_stdio_refresh_queries_and_errors_preserve_the_cli_contract` |

### Schemas, transports and additional entry points

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `graph` | `docs/graph.schema.json` | TASK-153, TASK-161 | `test_graph_contract.GraphContract.test_invalid_known_fields_are_rejected_by_schema` |
| `manifest` | `docs/graph.manifest.schema.json` | TASK-161, TASK-162 | Check a published manifest, then corrupt an object digest and require rejection. |
| `Request/Event-v2` | `crates/codecallnavigator-core/src/protocol.rs` | TASK-166 | `initial_request_eof_and_malformed_protocol_fail_without_replacing_graph` |
| `failure-v1/v2` | `crates/codecallnavigator-core/src/protocol.rs` | TASK-166 | `busy_failure_is_structured_only_when_requested_and_old_envelope_is_unchanged` |
| `query-v2` | `crates/codecallnavigator-core/src/query/contract.rs` | TASK-167 | `invalid_requests_and_legacy_csharp_flow_unavailability_remain_explicit` |
| `capability-extensions` | `crates/codecallnavigator-core/src/query.rs` | TASK-166, TASK-167 | Diff complete capabilities JSON, including negotiated versions, generation rules, styles, selections, paging, resource actions and byte limits. |
| `freshness-v1` | `crates/codecallnavigator-core/src/freshness.rs` | TASK-176 | `freshness_negotiation_and_generation_errors_do_not_mix_context` |
| `observe/analysis/activity-v1` | `crates/codecallnavigator-core/src/refresh.rs` | TASK-169, TASK-176 | `automatic_refresh_rejects_a_pinned_observation_without_touching_the_project` |
| `MCP-stdio` | `crates/codecallnavigator-mcp/src/wire.rs` | TASK-180, TASK-181 | `malformed_and_incompatible_query_responses_are_tool_errors` |
| `MCP-help/version` | `crates/codecallnavigator-mcp/src/main.rs` | TASK-180 | `help_and_version_do_not_require_a_configured_cli_or_project` |
| `MCP---engine` | `crates/codecallnavigator-mcp/src/configuration.rs` | TASK-180 | `incompatible_cli_is_rejected_before_serving_mcp_tools` |
| `desktop-analyze` | `src/cli.rs` | TASK-187, TASK-194 | Analyze a project with --project, --timings, --layers and --layer-root. Reject a timing destination inside graph storage. |

### Analysis adapters

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `CSharp-CallAtlas` | `crates/codecallnavigator-engine/src/analyzers/csharp.rs` | TASK-170 | `every_roslyn_target_framework_import_is_observed` |
| `Java-Gradle` | `crates/codecallnavigator-engine/src/analyzers/java.rs` | TASK-171 | `gradle_snapshot_proves_custom_class_output_and_ignores_unrelated_directory` |
| `Java-Maven` | `crates/codecallnavigator-engine/src/analyzers/java.rs` | TASK-171 | `maven_preparation_retains_a_revision_with_generated_source_roots` |
| `Java-javac/BCEL` | `crates/codecallnavigator-engine/src/analyzers/java.rs` | TASK-172 | Analyze fixtures/flow/java-execution and compare exact targets, unresolved calls, source spans and bytecode attribution. |
| `TypeScript/JavaScript` | `crates/codecallnavigator-engine/src/analyzers/typescript.rs` | TASK-173 | `real_typescript_facts_survive_stable_ids_cached_queries_and_excluded_targets` |
| `Rust-Cargo` | `crates/codecallnavigator-engine/src/analyzers/rust.rs` | TASK-174 | `cargo_analysis_publishes_queryable_views_and_verified_feature_variants` |
| `composition` | `crates/codecallnavigator-engine/src/analyzers/compose.rs` | TASK-175 | Compare fixtures/mediatr-dispatch, spring-events and reactive-inventory. Preserve dispatch evidence, routing uncertainty and unsupported diagnostics. |

For scene rows invoke the exact `--scene` value registered in `src/main.rs`. Capture before and after each interaction. Use normal workspace boot for real project actions. Start with a copied fixtures tree containing dotnet/Fixture.sln, typescript-corpus/tsconfig.json and the flow projects. Generate comparison histories exclusively in disposable copies.

### Registered native scenes

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `fixture` | `src/scenes.rs` | TASK-200 | Fit, click LoadOrder, wait past double-click interval, select ValidateOrder, then Back. |
| `dense-canvas` | `src/canvas_fixture.rs` | TASK-199, TASK-209 | Verify 300 cards and 6000 edges, drag diagonally, reverse and release. |
| `saved-canvas` | `src/canvas_fixture.rs` | TASK-199, TASK-209 | Repeat dense drag on the same saved generation for both clients. |
| `class-tree` | `src/traversal_scenes.rs` | TASK-201 | Select a neighbor, change depth and return. |
| `method-tree` | `src/traversal_scenes.rs` | TASK-201 | Change direction, expand depth and return. |
| `function-flow` | `src/flow_scenes.rs` | TASK-206 | Select a branch, inspect details and reset zoom. |
| `source-preview` | `src/source_popup.rs` | TASK-203 | Pin, resize, select text, copy and dismiss. |
| `source-files` | `src/source_popup.rs` | TASK-203 | Filter a group, open a file and return. |
| `method-callees` | `src/method_scenes.rs` | TASK-201 | Select a callee and inspect incoming context. |
| `graph-motion` | `src/method_scenes.rs` | TASK-200 | Interrupt focus with pan. Repeat with Reduce Motion. |
| `method-callers` | `src/method_scenes.rs` | TASK-201 | Select a caller and inspect outgoing context. |
| `cached` | `src/scenes.rs` | TASK-186, TASK-196 | Restore a saved workspace and check pane sizes. |
| `cached-focus` | `src/scenes.rs` | TASK-188, TASK-201 | Restore the saved symbol and compare camera and filter state. |

### Native workspace journeys

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `shell` | `src/view.rs` | TASK-195, TASK-196 | Launch empty, resize to 1050 × 680, enter full screen and return. Check menus, focus order, appearance, keyboard and accessibility. |
| `panes` | `src/view/pane_controls.rs` | TASK-186, TASK-196 | Toggle Files and Inspector independently, drag divider, double-click reset, relaunch. |
| `projects` | `src/view/project_picker.rs` | TASK-187, TASK-197 | Cmd-O, cancel, open project, switch recent, reopen missing path and retry. |
| `builds` | `src/view/build_picker.rs` | TASK-187, TASK-197 | Find builds, scroll, toggle targets, Escape, rescan, inspect retained defaults and tooltips. Repeat with linked roots, Cargo options and empty folder. |
| `analysis` | `src/view/activity.rs` | TASK-187, TASK-197 | Start, inspect counts, relationship legend, timings and busy actions. Cancel and restart. Clear cache and confirm graph survives. |
| `failure` | `src/view/analysis_failure.rs` | TASK-187, TASK-197 | Break a build after success, inspect diagnostics, repair and retry. Preserve old graph during failure. |
| `freshness` | `src/view/freshness_diagnostics.rs` | TASK-187, TASK-198 | Edit saved source, verify, copy details, reload generation, disconnect and retry. |
| `automatic-refresh` | `src/view/automatic_refresh.rs` | TASK-187, TASK-198 | Compare opt-in and disabled modes. Trigger saved edit, cancel attempt, fail build, recover and disable. |
| `files` | `src/view/explorer.rs` | TASK-191, TASK-202 | Expand hidden directory, confirm symlink stays a leaf, refresh, retry missing directory, single-select then double-click file. Select graph node and check reciprocal reveal. |
| `search` | `src/view/search_modal.rs` | TASK-191, TASK-202 | Double Shift within 400 ms, query hidden symbol, page categories, arrow and Enter. Reopen with Cmd-F, check retained query and Escape. |
| `inspector` | `src/inspector.rs` | TASK-191, TASK-202 | Select parallel relationships and verify signatures, certainty, provenance, source location and unavailable actions. |
| `canvas` | `src/view/graph_canvas.rs` | TASK-190, TASK-199, TASK-200 | Hover and select direct, reference and uncertain links. Check dimming, trackpad pan, pinch anchor, wheel, drag, motion cancellation and hit targets. |
| `controls` | `src/view/graph_controls.rs` | TASK-188, TASK-201 | Cycle project, namespace, folder, layer, class, file and method. Change depth and direction, page and Fit. |
| `filters` | `src/view/graph_filters.rs` | TASK-188, TASK-200 | Toggle test, generated, relationship and resolution options independently. Reach empty state, Reset, click outside. |
| `history` | `src/navigation.rs` | TASK-188, TASK-201 | Drill down, select path endpoints, change page, Back, Forward and Overview. Reopen after generation replacement. |
| `within-class` | `src/view/within_class.rs` | TASK-188, TASK-201 | Double-click class, scroll methods independently, inspect external callers and return. |
| `source` | `src/source_popup.rs` | TASK-191, TASK-203 | Hover for 400 ms, transfer pointer, pin, resize, scroll both axes, copy Unicode and close. Repeat with missing, oversized and stale source. |
| `entries` | `src/connection_listing.rs` | TASK-189, TASK-204 | Switch overview/list, compare start and candidate badges, search handler and route, inspect witness, page and return from focus. |
| `invocation` | `src/boundary_selection.rs` | TASK-189, TASK-205 | Select region, gateway, crossing and member page. Compare directional totals, camera and source. |
| `architecture` | `src/view/architecture_status.rs` | TASK-189, TASK-205 | Cycle Auto and advertised styles. Inspect evidence, violations, ambiguity and fallback. |
| `flow` | `src/flow_view.rs` | TASK-192, TASK-206 | Open fixtures/flow/csharp-desktop method, select step, resize source, follow target, Alt-Left and Escape. Check unavailable bodies and immutable analyzed source. |
| `expansion` | `src/flow_workspace.rs` | TASK-192, TASK-206 | Use fixtures/flow/expansion-desktop, expand repeated and nested calls, cancel, retry and collapse one occurrence. Reopen after 60 seconds hidden. |
| `compare` | `src/flow_comparison_view.rs` | TASK-193, TASK-207 | Compare two local commits and Worktree on fixtures/flow/csharp-comparison. Prepare missing snapshot, refresh Changes, inspect added and deleted files, source diffs, class depth, independent cameras, manual pairing, follow and return. Cancel and close. |
| `profile` | `src/pan_profile.rs` | TASK-209 | Record repeated saved-view drag with frame, memory and child lifetime telemetry. Reject mismatched membership or viewport. |
| `native-flow-driver` | `src/flow_acceptance.rs` | TASK-208 | Boot normally with native tracing. Run expansion and comparison acceptance and compare source, selection and focus restoration. |

### Explicit exceptions and open work

| Surface | Rust owner | Blood | Reference case or capture |
|---|---|---|
| `TASK-146-candidate` | `src/projection/boundary_overview/call_map.rs` | TASK-156, TASK-189, TASK-205 | Compare the parent invocation view and checkpoint Call map separately. Capture isolated classes, no regions, bundles, crossings, selection, labels and detours. Pending design approval. |
| `TASK-144-partial` | `integrations/shared` | TASK-182, TASK-183, TASK-210 | Project routing and installer work are present. Exercise both agent hosts and shared skills on a clean installation before claiming discovery, approval and host parity. |
| `TASK-145-partial` | `.github/workflows/release.yml` | TASK-210, TASK-211 | Dry-run version calculation and compare package metadata to tag and commit. Hosted branch protection, promotion and publication remain unverified. |

## TASK-151 package isolation

The selector ran six tests in tests/test_blood_boundaries.py covering allowed dependencies and rejected product references, test imports, source inclusion, native engine linkage and manifest drift. All passed. The five tests in tests/test_blood_build.py independently compiled and linked the minimal core, engine, desktop, mcp and ui entry points with frozen Blood 0.0.25, vintage e480e909. Each used a temporary compiler store, cache and output path. No product was installed. See doc-38 for the adapter exception register and replacement cases. These checks cover packaging boundaries only. CodeScene does not analyze Blood sources.

## TASK-152 ordered incident edges

From develop base 649bb7d, compare the real Rust GraphIndex::incident_edges
for node 0, Both, default filter in crates/codecallnavigator-core/examples/incident.rs
with ccn_core.incident_edges via tools/verification/incident.blood. The probe grants
only its temporary driver standard I/O. tests/test_blood_parity.py compares status
and stdout byte for byte, without normalization. Diagnostic prose on stderr is
outside this fixture contract. Parallel edges, a loop, direction, counts, order,
certainty and nonincident edges are observable. Both builds must reject an invalid
endpoint, zero count and unknown fixture certainty before publishing output.
Only the probe restricts tags to direct, possible and dispatch. Complete relationship
classification, other labels and filtered traversal remain for TASK-153 and TASK-154.
Replace the initial scan only when these cases also pass with the production index.

The offline Linux ARM64 selector passed all 11 stages. Setup 6.689 s, compilation
20.293 s, tests 40.698 s and cleanup 0.340 s. Rust reference build 15.224 s.
Blood 0.0.25 compiled all five packages and the probe in 4.380 s with fresh
per-target stores, then 0.689 s with those stores reused and distinct outputs.
These are build measurements, not application performance comparisons. Native
unit test startup is included in test time. Mutation checks rejected certainty,
link, ordering, output and exit changes. The stalled build timed out and cleanup
verified process exit and reclamation. CodeScene has no Blood coverage.

## TASK-212 desktop and UI boundaries

The saved-query version check exercises ui → desktop → core without a window.
Both fresh and warm desktop and UI executables passed library inspection before
running with an empty environment on macOS and Linux ARM64. The runtime allowlist
rejects unknown intermediary libraries. Source checks cover public core leaks,
native handles, process and store access, interpolation, includes and binding
drift. Tests in test_blood_selection.py verify full fallback for a native binding.
Keep these checks until compiler dependency and public signature inspection can
detect the same negative cases. Replace the minimal UI launch with a dedicated
headless consumer before granting real UI window capabilities. No visual parity
is implied.

## TASK-153 shared graph facts and canonical IDs

The incident differential driver also sends synthetic declarations through
Rust artifact::canonical_with_identities and the Blood symbol table. Compare
sorted ID sets only for this unordered identity case. The ordered edge test
still compares bytes without sorting. C#, Java overloads, Rust, TypeScript
named and anonymous callables matched across different checkout roots and
reversed input, including quotes and Unicode. Unknown ownership, native
duplicates, semantic collisions and missing anonymous keys all failed closed.
The additional Blood suite checks both index directions, span bounds,
evidence and diagnostics, raw certainty and relationship precedence, legacy
method policy v3 and pruning by adapter-supplied exclusions. Adapters resolve
relative roots before entering the pure core. Revisit binding and reference
rewrites when boundary, architecture and flow inventories land in TASK-156
through TASK-158 and verify wire hydration in TASK-161. Preserve compact Rust
JSON identity bytes when replacing path or JSON operations.

## TASK-154 Indexed traversal and graph selections

SelectionParity and GraphParity compare the compiled Rust GraphIndex and Blood for directed walks, path, incidence, inspection, class, file, entry, overview, cycles, errors, parallel edges, ordering and complete render membership before grouping. Core units cover classification intersections and multi-root witnesses. Mac final 15/15 and offline Linux 11/11 passed from 52d98f7. No observed output differences. Filter summaries are recomputed, with caching deferred until a caller owns a generation lifetime.

Blood 0.0.25 CsrDiGraph lacks filtered endpoint and classification predicates and bounded witness ordering. Replace the paired offset and original edge-ID arrays when standard traversal preserves parallel identity, snapshot order, omissions, and the same SelectionParity cases without per-query rebuilding.

Blood probe single sample on Mac, 300 nodes with 300 / 6000 edges respectively. Index 23.6 / 127.6 µs, 30 rotating two-hop walks 14.4 / 1510.6 µs total, whole process peak 2.52 / 3.77 MiB including parsing. No UI, rendering or speedup inference.

## TASK-155 Full-generation name search and recognized entries

SearchParity compares real Rust and Blood name ranks, display details, member indices, file labels, hidden overloads, pagination, route names, entry counts, reverse witnesses, truncated searches, overview edges and focus depths. Core tests include stale witnesses, filter interactions, incomplete traversal and full-generation overview. Mac headless passed 24/24 stages and Linux 11/11 from 17dffb3 with TASK-219. No differences in the compared fields.

Blood 0.0.25 simple lowercase needs an adapter for dotted I and final sigma. Context for uncommon Unicode case-ignorable or cased characters is approximate. Replace search_lower and the whitespace adapter when full standard contextual lowercase and Unicode trim pass the accented, dotted, modifier, combining and Greek cases in search_tests and SearchParity.

## TASK-156 Boundary resolution and invocation regions

RegionParity compares compiled Rust and Blood route resolution across five frameworks, unsupported competitors, provenance, gateway membership, crossing order, paging, depth and empty graphs. Rust cd964c4 returned regions and snapshot_edges. TASK-146 at 335988f additionally sends standalone classes and outside-only edges even when empty. Current readers were tested with both formats by removing the additive field from the real response. No historical binary was executed. No observed differences. Mac 19/19 and offline Linux 11/11 stages passed from 8063515.

The pinned graph package lacks immediate dominators. Replace the iterative class dominator implementation only when the source-cycle, external-root, nested membership and RegionParity cases still agree. Configuration consumes selected build identities. Discovery owns selector normalization. TASK-158 will integrate the exact call records into the chart model.

## TASK-157 Architecture classification and layers

ArchitectureParity compares Rust configuration signatures, imported layer rules, presets, failures and style reports. Blood tests cover doc-35 evidence, ambiguity and abstention across Auto and eight explicit styles. Inputs are read-only snapshots with a canonical root supplied by discovery. Replace the glob translation and embedded preset adapters when standard facilities preserve these cases. See doc-38. Mac headless passed 65/68 with three window checks deferred. Offline Linux passed 11/11.

## TASK-158 Checked control flow

FlowParity compares saved inventories and checked charts against Rust across TypeScript, Java and language-specific cleanup fixtures. Malformed inventory, missing body, lookup ambiguity and pruning cases exercise the same typed operations. FlowIndex binds offsets to an immutable graph generation. Replace direct decoder loops only when the compiler supports recursive generic callbacks on the native target and these tests still pass. Mac 15/15 and offline Linux 11/11.

## TASK-159 Bounded flow expansion

ExpansionParity compares dispatch, expansion replay, caller paths, owned source and budget stops with Rust. Typed occurrence paths are stamped only on requested flow copies. Replace stamping when stable borrowed identities preserve recursive stops, repeated and sibling sites, cleanup replay and independent collapse. Cancellation of external work remains with the engine. Headless Mac 14/14 and Linux 11/11.

## TASK-160 Discovery and input fingerprints

InputParity compares real filesystem discovery, ordered build targets and content hashes with captured input trees. Blood tests cover scoped and legacy observations, unavailable sources, stale reasons, relocation, exclusions and repeated lexical symlinks. The engine supplies sparse POSIX snapshots. See doc-38 for XML and Gradle boundaries. Offline Linux passed 11/11. Mac passed 62/65 with only the three live desktop journeys deferred.

## TASK-161 Canonical graph objects

ArtifactParity checks the committed 104-function bundle and exact Rust publication bytes, canonical ordering, both readers, corruption, malformed references and unsupported versions. Core constructs validated parts and verifies every compressed frame. Only the engine calls native Zstandard. See doc-38 for the pin and removal criteria. Duplicate JSON properties are rejected. Numeric extension spellings outside the corpus remain unqualified. Mac passed 64/67, with only live windows deferred. Linux passed 11/11 offline.

## TASK-162 Graph library and SQLite isolation

StorageParity opens real Rust and Blood SQLite generations, working graphs and retained commit variants across implementations. It covers interrupted writers, concurrent publication, unsafe paths and cache sidecars, malformed catalogues and indices, explicit reader release and lazy flow recovery after repair. In-memory retention tests cover shared objects and the 2 GiB policy. The native SQLite and POSIX wrappers stay in the engine. See doc-38 for replacement tests and cache versioning. Mac passed 65/68 and offline Linux 11/11.

## TASK-163 Revision changes and impact

ComparisonParity cross-checks saved comparisons, full differences, ordered rows, caller impact and diffy line hunks. Native tests cover bound continuation, byte exhaustion, missing or ambiguous owners, captured Git content, repeated lines, asymmetric edits and manual flow selection without implicit renames. Git capture and response envelope sizing for the CLI remain engine responsibilities. Replace the pure Myers implementation when a standard package can reproduce the paired hunk cases without adding native capabilities to core. Mac 15/15 and Linux 11/11.

## TASK-164 Standalone core qualification

Phase base `649bb7d`. The two final selectors tested the same source tree `aa523761ad9f4621b2a339db63dc593721a0cc2f0ae51112224f7919ea7fc809` before recording results. The local offline Linux snapshot was `91fbf4f`. The Mac used `36606c6` plus the qualification changes. Reproduce from the delivered development branch with the phase base. Use the root selector with `--phase cloud --headless --run` on Linux and `--headless --run` on macOS, adding `--base 649bb7d` to each.

The Apple Silicon Mac passed 92 of 95 stages with zero failures. Exit 3 preserves the three unperformed desktop journeys for C#, saved flow comparison and expansion. Offline ARM64 Linux passed all 11 portable stages. The Mac ran all 252 Blood core cases without refusals or skips. Frozen builds and negative dependency cases keep core independent of the UI, engine process, MCP and analyzers. The parity cases above cover both publication directions, historical readers, corrupt objects, interrupted transactions, exact changes and conservative attribution. No unexplained mismatch remained in this corpus. See doc-38 for the adapter review and the specific cases to rerun when replacing each adapter.

### Repeated measurements

SelectionParity and CoreQualification alternate five fresh processes per implementation on each input. Values are medians. Indexing excludes graph construction. Traversal covers 30 two-hop searches in both directions. The read and encode cases use the same graph.semantic.json fixture and check digests. Measurements include native codec work and validation. Peak RSS covers the whole probe, including input handling. Linux child-process accounting can include the launcher memory floor. Compare within each platform only.

| Platform | Workload | Rust ms | Blood ms | Rust peak bytes | Blood peak bytes |
|---|---|---:|---:|---:|---:|
| macOS | 300 nodes and 300 edges, index then walks | 0.0275 / 0.0382 | 0.0299 / 0.0179 | 3637248 | 3325952 |
| macOS | 300 nodes and 6000 edges, index then walks | 0.0786 / 1.8585 | 0.1261 / 1.5304 | 5013504 | 4669440 |
| macOS | Encode | 9.1634 | 4.6711 | 24117248 | 20905984 |
| macOS | Read | 5.3341 | 3.7360 | 13205504 | 8863744 |
| Linux | 300 nodes and 300 edges, index then walks | 0.0266 / 0.0330 | 0.0344 / 0.0153 | 10792960 | 10792960 |
| Linux | 300 nodes and 6000 edges, index then walks | 0.0773 / 1.4973 | 0.1161 / 1.4411 | 10928128 | 10846208 |
| Linux | Encode | 8.8385 | 4.3469 | 23515136 | 19947520 |
| Linux | Read | 4.8816 | 3.4809 | 12177408 | 10924032 |

The Blood dense index took about 47 microseconds longer on the Mac. Repeated traversal and codec work took less time on these inputs. Check larger project distributions before prioritizing indexing changes. These measurements do not establish renderer latency, frame rate or desktop memory.

### Native acceptance for TASK-216, TASK-151 and TASK-164

The full Apple Silicon macOS selector passed all 106 stages at `69f10d2` with no failures or deferrals. The command `./verify-changes.sh --base 335988f --run` covers the original SDK fix and package isolation. Its plan included every command selected from the later core base `649bb7d`. The 252 Blood core cases, 331 Python integration tests, five frozen packages, installed CLI, MCP, performance checks and cleanup passed.

All three packaged desktop journeys passed at 1050 × 680 in light and dark themes. C# desktop verified the relocated application. Flow comparison used the unchanged restricted Git PATH and configured .NET SDK. The light Worktree journey preserved the source-only comparison through search and cancellation, refreshed and drew the uncommitted diff, then returned to the graph. Flow expansion and collapse passed in both themes. Spaceman users can keep the app floating with a persistent rule for `dev.codecallnavigator.app`. These windows exercise the Rust reference application. Blood UI qualification belongs to a later phase.

The stage totals were 8.534 s for preparation, 573.543 s for compilation, 825.916 s for test stages, 49.256 s for cleanup and 669.537 s for other checks, packaging and gates. Native gates accounted for 203.048 s of that last category. Earlier headless deferrals above describe historical runs and are resolved for this revision.

## TASK-165 Engine process ownership and resource integrity

The Rust references are core process_ownership and engine analyzers/process, analyzers.rs and the Gradle and C# build budgets. The Blood engine runs the selected commands serially, sets half the available processors (minimum one) inside Gradle and .NET, and returns a complete batch only after cleanup. The process probe exercises real kernel I/O and process ownership. The resource probe exercises the same discovery functions with a trusted development root and digests, including relocation under bin and Contents/MacOS.

On Apple Silicon from 5485bb4 with TASK-165 applied, both EngineProcesses cases and all three ResourceDiscovery cases passed in the full selector's 336-test Python integration stage. Coverage includes closed stdin, simultaneous large writes, early pipe closure, output limits, stderr tails, exit errors, worker budgets, pre-start and live cancellation, busy children, disconnect, deadlines, separate groups and observed detached sessions, unrelated process survival, development patch and lock mismatches, relocated resources, overrides, missing files, unlisted modules and links.

Blood 0.0.25 IoChild.abort cannot report verified descendant cleanup. Replace the POSIX adapter when the standard API can preserve process identities across leader exit, track separate groups and sessions and report failed cleanup to the caller. Re-run EngineProcesses before removal. Like the Rust sampler, this cannot prove containment of a descendant that leaves the session and loses its parent before observation. The package checks compare file digests with release metadata and the pinned analyzer lock. Signature authentication remains a distribution responsibility. The launcher supplies trusted build pins. Persistent worker framing and analyzer-specific execution are covered by later engine tasks.

## TASK-166 Standalone engine and versioned transport

EngineCli compares the Rust ccnavigator and internal entrypoint contract with Blood argument handling, discovery, graph paths and cache ownership. EngineTransport exercises the query and machine protocols in docs/standalone-engine.md with real child processes, including partial UTF-8, mixed frames, explicit EOF, cancellation, typed and legacy failures, relocation through PATH and a changed analyzer lock. The development executable pins analyzer inputs during staging. Shipping a standalone distribution remains separate. Only working commands appear in help. Graph operations will enter capabilities as their implementations land from TASK-167 onward. Analysis requests currently support validation and failure reporting.

Apple Silicon verification from 643232f passed all seven development stages, all nine new integration cases and all 345 Python integration cases. The final selector passed 63 of 66 stages including performance and cleanup. C# desktop, flow comparison and flow expansion acceptance await an unlocked Mac. Linux was not exercised. Replace process signal and stdin polling helpers when Blood can interrupt idle reads and detect cancellation without blocking. Preserve EngineTransport interactive and EOF coverage.

## TASK-167 Saved graph sessions

The Rust entrypoints/query_executor.rs and core query operations are the references for GraphQueries, NavigationQueries, QueryFiles, QueryLayers, BoundaryQueries and StyleQueries. The fixtures publish through the local catalog and compare real query responses with Rust, including generation, freshness, results and error codes. Error wording remains implementation-specific. All 15 structural operations are advertised. Flow inventory, observer, analysis and comparison protocols are separate tasks.

The session checks the catalog and opens the current structure on every request. It reuses one hydrated index and its search, layer and style projections only for matching manifest bytes and ordered root mappings. Source and input checks run again when needed. Unbound live navigation bypasses the catalog. Keep the explicit JSON projections until a standard serializer can preserve omitted fields, enum tags, nulls and original snapshot offsets under the same paired tests.

Apple Silicon from 643232f through the TASK-167 changes passed all 257 core cases and all 361 Python integration cases, including 16 paired saved graph cases. Coverage includes canonical offset retention above 6,000 edges, corruption and recovery, publication metadata updates, root changes, input edits, symlink containment, live versus saved ownership and configuration invalidation. The final selector passed 70 of 73 stages including performance and cleanup. C# desktop, flow comparison and flow expansion acceptance still require an unlocked Mac.

## TASK-168 Flow queries and residency

FlowQueries pairs the Blood CLI with Rust entrypoints/query/resources.rs and flow_expansion.rs. Ordinary results resolve selected checkout paths while expansions retain portable owners. The session lazily indexes a validated inventory, reports load time and a runtime-specific byte estimate, and releases only the requested generation and roots. The estimate covers stored payloads and index keys and does not measure RSS. Keep the explicit wire encoding until standard Blood serialization preserves Rust tags, omission rules and compact byte budgets.

The Apple Silicon selector from 643232f passed all 264 Blood core cases and 369 Python integration cases. Seven paired flow cases cover saved source ownership, diagnostics, expansion choices and limits, an escaped 24 MiB response, unmapped secondary checkout, publication replacement, status, release, corruption and repair. QueryCancellation verifies termination while waiting for the real library lock. Cancellation is cooperative between processing steps and cannot interrupt an in-progress decompression. Final verification passed 72 of 75 stages including performance and cleanup. C# desktop, flow comparison and flow expansion acceptance still await an unlocked Mac.

## TASK-169 Shared analysis lifecycle

AnalysisPublication and AnalysisLifecycle exercise the command, serve-once v2 and initial analysis-session v1 attempt against the Rust session, composition and analysis entry point contracts. A real project-local TypeScript compiler produces the graph. Rust and Blood read the same published generation. Cases cover progress and stage costs, busy and stale leases, invalid and incomplete builds, input changes, split cancellation controls, retention and successful retry.

The 0.0.26 Apple Silicon selector from 643232f passed 81 of 84 stages including all five lifecycle cases, 271 core tests, 374 Python integration cases, performance and cleanup. The locked desktop deferred C# desktop, saved comparison and expansion checks. Linux ARM64 passed all 13 cloud stages. Replace one-shot TypeScript extraction after worker reuse, crash recovery and diagnostics pass TASK-173. Explicit boundary configuration, continuous observation and Git retention remain with TASK-175 through TASK-177.

## TASK-170 Roslyn preparation and graph parity

CSharpAnalysis runs the pinned and patched CallAtlas against independent Rust and Blood stores. Fixture.sln exercises linked, generated, test and UTF-16 sources, imported properties, dispatch, entries, known effects, exceptions and unsupported flows. Collisions.sln and two individually selected projects check assembly ownership, configuration inputs, restore evidence and analyzer identity. Missing SDKs, invalid code, mid-build edits, contention and cancellation preserve the prior generation. The working graph uses compiler evidence. Clean checkout attribution is owned by TASK-177.

Linux ARM64 passed 13/13 stages and 97 integration tests. macOS ARM64 from 643232f passed 82/85 stages including 378 Python integration cases, performance and cleanup. Locked desktop checks for C#, flow comparison and expansion remain open. Retain the MSBuild preprocessing reader until a supported evaluated import API preserves the same source ownership and stale-input cases.

## TASK-171 Java build preparation

JavaPreparation compares the Blood preparation pass with Rust analyzers/java/build.rs, gradle.rs and maven on real composite and reactor builds. It checks generated roots, resources, profiles, test compilation, dependencies, warm reuse, preserved timestamps, mid-build edits and preflight failure before compilation. Gradle observation stays with each participating build to respect composite project locks. Retain the observation journals until native build APIs expose equivalent ordered source-set ownership, classpaths and before/after hashes. Maven failures carry bounded process diagnostics. Rust log grouping is not reproduced.

Linux ARM64 passed 13/13 stages including 100 integrations. macOS ARM64 from 643232f passed 84/87 stages including all 381 Python integrations, packaging, performance and cleanup. Locked desktop checks for C#, flow comparison and expansion remain open.

## TASK-172 Java compiler and bytecode attribution

JavaGraph compares seven real projects with Rust Java analysis, including snapshot fields, selected flows, class hashes, ownership, BCEL bridges, compiler attribution, lambda and Reactor relationships. Keep the pinned helper until equivalent javac and bytecode evidence matches this corpus. Automatic output refresh belongs to TASK-176.

Linux ARM64 passed 13/13 stages including 106 integrations. macOS ARM64 from 643232f passed 85/88 stages including 387 Python integrations. C#, flow comparison and flow expansion desktop checks remain pending on a locked desktop.

## TASK-173 TypeScript compiler sessions

TypeScriptGraph and TypeScriptWorker compare the real worker and Rust engine for TypeScript 5.9.3 and 6.0.3, config references, shared sources, JS policy, class and callable identities, React, Next, grouped failures, input edits and recovery after killing Node. Single-run commands release workers before publication. TASK-176 retains sessions across refresh epochs. Keep Node until another adapter preserves compiler resolution, exact graph and flow evidence, version detection and recovery. Blood preserves failure targets and phases but omits ephemeral Rust scratch log paths.

Linux ARM64 passed 13/13 stages including 111 integrations. Mac ARM64 passed 87 of 90 stages from 643232f including 392 Python integrations. C#, flow comparison and flow expansion desktop acceptance remain pending while locked.

## TASK-174 Cargo analysis and the compiler bridge

RustGraph compares real Cargo selection, target cfg, features, procedural macros, build scripts, locked inputs, workspace starts, Axum and Actix routes, diagnostics, flow results and recovery. Restore locked dependencies before offline verification. Blood owns the test overlay, route entry identities and diagnostics, macro warnings and evidence limits. The v2 worker supplies Cargo resolution, HIR/VFS, source hashes and consistency, cfg-specific facts, call lowering, binary starts, graph validation and syntax-based framework recognition. The Rust client retains v1. Keep this worker until a replacement has equivalent HIR, cfg, expansion, source evidence and graph and flow parity on these fixtures.

Linux ARM64 passed 14/14 stages including 115 integrations. Native verification remains open for the cumulative macOS selector from 643232f.

## TASK-175 Framework and deployment inference

DispatchInference and InferenceGraph compare paired compiler results for MediatR, DI, Spring, observers, Next, TypeScript to Java HTTP and callback references. Check changed policy, ambiguous and duplicate routes, deployment scope, source spans, malformed configuration and cache recovery. Retain the explicit deployment validation and inference cache identity while YAML decoding alone cannot enforce project-specific ambiguity, certainty or implementation invalidation.

Linux ARM64 passed 14/14 stages including 118 integrations. Native verification remains open for the cumulative macOS selector from 643232f.

## TASK-176 Automatic refresh and observation

BloodObservation, Refresh, JavaRefresh, AnalysisLifecycle and EngineTransport exercise saved verification, bounded reason reporting, opt-in and initial sessions, edit coalescing, invalid builds and recovery, Java output-only re-extraction, cancellation, malformed input followed by EOF and coordinator release. A Linux ARM64 sample measured Rust and Blood respectively at 1.51 and 5.18 ms initial observation, 248.84 and 250.02 ms edit detection, 1798.58 and 1503.40 ms edit-to-ready and 9160 and 6388 KiB observer RSS. CPU rounded to zero in both five-second idle samples. Concurrent verification influenced timings. Retain verified polling. Use pkg/watch as a wake-up source only after recursive edit, denial, fallback, idle and latency parity.

Linux ARM64 passed 14/14 stages including 126 integrations. Native verification remains open for the cumulative macOS selector from 643232f.

## TASK-177 Local Git snapshots

BloodSnapshots compares local status and preparation, packed tags, linked and dirty worktrees, variants, redirected targets, concurrent readers, cancellation, missing and committed Cargo locks, dependency links and live publication isolation. Submodule and symlink unit cases prevent false attribution. Keep the Git process adapter for packed objects, common-directory resolution, no-fetch semantics and detached worktree ownership. Revisit pkg/git once these fixtures and cleanup after cancellation pass without the process bridge.

Linux ARM64 passed 14/14 stages including 130 integrations. Native verification remains open for the cumulative macOS selector from 643232f.

## TASK-178 Revision comparison and impact

Compare, BloodGitChanges, BloodClassComparison and FlowComparison exercise real saved endpoints, variants, CLI exits, stale tokens, partial availability, manual counterparts, directional class calls, previews and tracked impact. The tests compare Git changes from staged, unstaged, untracked, renamed, missing, binary and CRLF files. Keep the existing diffy-compatible hunk implementation until pkg/diff matches repeated-line alignment and source spans. Replace descriptor-relative reads and local Git commands only after pkg/git proves bounded bytes, attributes, symlink safety, complete identities and no checkout or fetch on the same fixtures.

Linux ARM64 passed 14/14 stages including 136 integrations. Native verification remains open for the cumulative macOS selector from 643232f.

## TASK-179 Relocatable engine and existing clients

BloodDistribution installs both CLI names into an isolated prefix, checks lockfiles, notices and resources, and rejects missing adapters even with a valid source checkout override. The packaged build embeds no development analyzer location. CSharpAnalysis, JavaGraph, RustGraph, TypeScriptGraph, AnalysisLifecycle, Refresh and BloodSnapshots run against the package. Real consumers caught missing parent stage timing and incompatible preparation progress. Both were corrected. The macOS selector ran nine Rust desktop and four MCP cases with explicit paths and a digest-checked Blood engine. The cases exercised publication, failure recovery, saved navigation, stale reload, flow, Git and snapshot comparison.

One Apple Silicon TypeScript sample with the same adapter inputs measured Rust and Blood respectively at 1024.87 and 985.75 ms cold, 863.95 and 855.45 ms warm, and 15.03 and 16.83 ms for a saved graph query. Process peak RSS from wait4 in bytes was 480722944 and 479215616 cold, 488292352 and 479068160 warm, 7487488 and 6422528 for the query. These are process high-water marks from one sample, not the simultaneous sum of a process tree. Each engine missed once cold and hit once warm. Generations and all three serialized objects were byte-identical. Both readers opened both generations and no TypeScript worker survived exit. Rust and Blood edit detection took 229.99 and 229.24 ms, edit to ready 1814.65 and 1510.78 ms, observer RSS 8320 and 6640 KiB.

Retain the process and filesystem bridges pending equivalent verified descendant cleanup, bounded duplex I/O, no-follow relative opens, cancellation and ownership tests. Keep the compiler adapters and pinned storage codecs until the paired language, byte and recovery checks pass with replacements. The standalone build is an opt-in qualification path. Release packaging still uses Rust.

Linux ARM64 passed 15/15 stages including 138 integrations. Cumulative macOS ARM64 verification from 643232f passed 118 of 121 stages, including all 419 Python integrations, 13 headless Rust desktop and MCP consumer checks, packaging, performance and cleanup. The locked Mac deferred windowed C#, flow comparison and flow expansion acceptance.

## Engine desktop verification for TASK-166 through TASK-179

On macOS ARM64 at 1fb5534, the unlocked desktop retry passed C# navigation (23.505 s), saved flow comparison (150.442 s) and flow expansion (24.367 s). Setup took 2.499 s and cleanup took 1.453 s. The retry reused the packaged Rust app without compilation. Together with the 118 stages already passed from 643232f, this completes all 121 macOS stages. The separate 13 headless consumer cases exercised the isolated Blood CLI.

## TASK-180 Independent MCP wire adapter

The Rust tools/list result exported from the installed adapter on 5fb1c8d defines 22 tools. BloodUnits.test_mcp_wire checks its complete compact UTF-8 digest, all request mappings, argument limits, generation and comparison binding, analysis events, reply metadata, typed failures and legacy negotiation. The development selector passed 32 native cases on macOS ARM64. The MCP manifest grants no product dependency. Invalid argument messages can use different field wording from Serde. The wire code preserves the error code. Server identity identifies the actual adapter.

Blood 0.0.26 jsonrpc provides typed request parsing, IDs and result encoding. Its sibling mcp.Version omits 2024-11-05 and 2025-03-26. Keep local negotiation, window-independent framing and tool dispatch until mcp.stdio passes the same discovery, limits, cancellation and disconnect checks. The public catalog can be regenerated from a reviewed Rust tools/list response when the contract changes. TASK-181 connects the process entry point. TASK-182 exercises installed clients.

## TASK-181 Bounded MCP processes

The separate Blood MCP binary now serves stdio. The existing Rust clients ran all 14 stdio cases against it and the Rust CLI, including failed refresh preserving the previous graph, cancellation and disconnect during analysis and Git read, stale generation, malformed replies, comparison, and legacy capabilities. All eight BloodMcpProcess integration cases passed, covering a 15-second stalled capabilities process, blocked stdin, dropped client, stderr pressure, oversized output, invalid hello, abrupt exit with an inherited pipe and a detached TERM-resistant child. The macOS ARM64 adapter selector passed 16 stages with 35 native cases. Setup 9.661 s, compilation 59.410 s, execution 74.372 s, cleanup 1.762 s and other checks 0.146 s.

The shared OS bridge in blood/native/process.c is independently compiled into each consumer. No application package import or source inclusion is required. The MCP event loop limits active children to 16, pending output to 64 MiB, CLI input to 4 MiB, stdout to 32 MiB and stderr capture to 64 KiB. A failed analysis that exits before live descendant capture carries a cleanup diagnostic. Blood 0.0.26 IoChild ownership alone does not verify separately grouped descendants, and blocking mcp.stdio reads cannot supervise concurrent requests. Replace the bridge only after a standard implementation passes the real disconnect, deadline and fault cases, including detached descendants and cleanup diagnostics.

## TASK-182 Installed agent integrations

The focused macOS ARM64 selector passed 19 stages. StandaloneMcp and BloodMcpInstall relocate the package, exercise ownership checks, upgrade, removal, both plugin catalogs, project switching and skills in isolated directories. BloodMcpJourneys compares the ordered 22-tool catalog, initialization except server identity and real TypeScript and Cargo workflows with the Rust server. Four installed-pair Rust stdio cases and 14 mixed Rust CLI cases passed. Cargo analysis now requires a verified worker before the Blood CLI advertises it. The CLI supports flow expansion but neither MCP catalog offers it. Verify the direct CLI operation and MCP argument refusal together until the public contract changes. Authenticated host sessions remain in TASK-144.

## TASK-183 Headless distribution and rollback

BloodMcpMigration uses the Rust CLI to seed a two-file TypeScript project. After copying the closed library, only the packaged Blood CLI and MCP, Git and Node are on PATH. The adapter opens the original generation, reads source and flow, prepares a commit snapshot, refreshes edited work and restarts. A compiler failure leaves the last good manifest intact. Rust reads the same comparison from the upgraded library, then reopens the original generation in the original library. The project checkout is unchanged in location. See docs/blood-mcp.md for the rollback procedure.

HeadlessNotices checks both project licenses, the SDK lock and notices, the exact JSON-RPC source pin and the CLI native notices. The distribution and standalone installer tests cover independent relocation. No release or global registration is implied. See doc-38 for the SDK review and TASK-144 for authenticated clients.

BloodMcpMemory sampled the simultaneous RSS of the server, CLI and TypeScript compiler via ps with a 10 ms pause between samples. Cold starts a new server and empty library, then refreshes and requests status. Warm repeats the same calls without edits on that server. Neither phase clears OS caches. The CLI starts per operation. Adapter RSS is measured after status. Shared pages may be counted multiple times and brief peaks missed.

| macOS ARM64, median of three runs | Total ms | Tree peak MiB (range) | Adapter MiB |
| --- | ---: | ---: | ---: |
| Blood cold | 1101 | 474.72 (474.47–486.11) | 4.59 |
| Rust cold | 1148 | 463.03 (459.91–470.14) | 6.80 |
| Blood warm | 1063 | 488.91 (483.70–490.30) | 5.53 |
| Rust warm | 1073 | 487.64 (454.83–499.27) | 7.05 |

These are observations from one focused and two cumulative runs, with Blood first and variable machine load. The adapter itself used less memory. The compiler dominated the combined peak and there was no consistent reduction across runs. Timing samples are too few to claim a general speedup. In the final offline Linux ARM64 run, Blood sampled 436.33 MiB cold and 436.85 MiB warm at 1291 and 1122 ms. The Rust MCP comparison runs on macOS only.

## TASK-213 Typed desktop boundary

Rust app, workspace binding, navigation and graph interaction supply the reference. The Blood desktop contract separates inspection from focus, validates view revisions, tracks request progress and retry, and publishes typed source, flow and comparison destinations. BloodUnits.test_desktop_contract exercised eight cases including a Shared reader spanning cancellation, replacement and observed final release. Text placement and clipped hits agree at 1x and 2x with explicit time and metrics. The real UI consumer executes through desktop only. All ten macOS ARM64 selector stages passed from f7a5ab7. Setup 6.12 s, compilation 2.70 s, tests 42.27 s, cleanup 1.89 s, other 0.02 s. TASK-185 will reconcile surviving identities with an actual graph inventory. No custom ownership adapter is necessary.

## TASK-184 Persistent desktop CLI

Rust engine_client and graph_queries define capability negotiation, session limits, logical roots, snapshot positions and idle flow release. DesktopOperations covered the 27 operations on both executables and compared each validated reply to the corresponding one-shot result. DesktopQueries retained all 6001 filtered original offsets from 6002 edges. Five live pipe fault probes checked response and blocked-write cancellation, timeout, malformed, stale, abrupt and oversized cases, with lease checks after teardown. The focused macOS ARM64 run passed 18 stages with 29 Blood unit cases and 17 integration cases. Setup 11.02 s, compilation 154.28 s, execution 68.61 s, cleanup 2.85 s and other 0.23 s.

DesktopCost used the same saved 300-symbol 6000-edge generation through the Blood client. First graph includes negotiation, conversion and probe transfer. Search and refocus are medians of five. Peak RSS samples only CLI descendants of the probe, 5 to 8 samples per run, so brief peaks may be missed.

| CLI mode | First graph ms | Search ms | Refocus ms | Child peak KiB | Idle unload ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust session | 121.025 | 7.633 | 7.836 | 23312 | 7.546 |
| Rust one-shot | 131.259 | 24.188 | 24.374 | 21744 | No session |
| Blood session | 129.185 | 7.569 | 7.817 | 12368 | 8.598 |
| Blood one-shot | 138.972 | 16.910 | 16.872 | 8704 | No session |

Both persistent sessions released all retained flow bytes (Rust 161724, Blood 104520). No one-shot process was launched for idle release. The UI can link desktop but cannot call its private foreign service. Retain the shared OS bridge until the SDK supplies bounded partial writes and descendant cleanup that pass the same pipe tests. Analysis and observation have independent lifetimes in TASK-187.

## TASK-185 desktop jobs and generation adoption

Reference cases in src/jobs, src/background_work.rs, src/workspace.rs, src/graph_install.rs and src/generation_reload.rs. Open, pinned reload and successful analysis install only a complete indexed CLI snapshot. Active descriptor, epoch and lane tickets gate publication. Compatible projects keep the camera and surviving navigation identities. Switching projects clears them. Queued work has a single replaceable slot. Cancellation, retirement and shutdown release process ownership on workers.

On macOS arm64 Blood 0.0.26, the development selector passed 39 desktop cases. Focused final changes-_2npsr2u passed 16 stages against the local tooling checkpoint. Setup 11.47 s, compilation 175.87 s, tests 71.49 s, cleanup 2.57 s and other 0.13 s. DesktopJobs ran project round trips, concurrent TypeScript analysis, live source and Graphviz, late delivery during a held view and shutdown with an observed Node descendant against Rust and Blood. Rust read back the retained or refreshed digest. Full-base tooling and native verification remain at phase end.

The private process bridge and latest-pending worker policy can be replaced when standard APIs pass the same cancellation, retirement, descendant cleanup and stale completion tests. This slice uses explicit analysis roots and publishes stage labels and preview identity. TASK-187 owns initial root inference and detailed progress, later projection and source tasks own presentation content. Layout currently reports measured bounds. No native framework is involved.

## TASK-186 projects, session recovery and derived state

Reference src/workspace.rs, src/navigation.rs, src/project_open.rs, src/recent_projects.rs, src/cache_retention.rs and src/presentation_cache.rs. Restore and explicit import of a checkpointed Rust catalog copy keep draft and active folder, descriptor, linked roots, target variants, Cargo options, filter migration, cameras and pane settings independent. As in Rust, startup requests the latest CLI graph at the saved address. Retention pins its digest. Only accepted state can save a matching marker. UI receives prepared settings and commands, with no store access.

Blood uses a separate ccn-blood-v1.sqlite3 file in the supplied directory, a versioned document and one replaceable profiling snapshot rather than Rust generation files. The shared private SQLite adapter has no graph policy. A single worker serializes requests, coalesces pending edits and checks schema and document version in transaction. The profiling copy is never a query source. Return to Rust by reopening the unchanged original. The immutable importer requires a standalone checkpointed copy and ignores Rust cache pointers. The data directory must already exist.

macOS arm64 Blood 0.0.26 focused final changes-9bp0phrq passed all 16 stages after development, including 51 desktop units and 21 integration checks. Setup 11.47 s, compilation 178.23 s, tests 78.66 s, cleanup 2.76 s, other 0.15 s. DesktopSession tested both CLI implementations, new store, alias, draft, malformed navigation, restart, marker loss and replacement, foreign format refusal, rollback journal failure and byte-identical originals. Full-base native and tooling checks remain for phase end.

pkg/cache offers memory eviction and weighted entries. It lacks durable SQLite restart and atomic session marker semantics. Replace this adapter when a standard storage layer passes the same immutable import, failed-write, invalidation and restart tests. In-memory eviction alone cannot replace the durable single-entry cache.

## TASK-187 desktop discovery, analysis and refresh

Matches src/build_discovery.rs, src/analysis_feedback, src/automatic_refresh.rs, src/freshness_workspace, src/engine_client/observation_process.rs and src/cli.rs. Discovery keeps path and kind choices, normalizes Cargo configuration, follows the selected folder and requires confirmation. Manual work waits for observer retirement. Session-only opt-in, attempt cancellation, disable, retry and pinned reload have separate transitions. No implicit analysis on browsing. Desktop publishes stage times, counts, messages and failures.

Blood 0.0.26 macOS arm64 focused final changes-nq5gj99l passed 18 stages including 65 desktop units and 26 integration cases. Setup 13.72 s, compilation 230.01 s, tests 105.39 s, cleanup 3.38 s, other 0.24 s. DesktopWorkflow verified alias discovery, rescan, linked roots, manual analysis and cache clearing against both CLIs. DesktopObserve killed and reconnected a passive monitor, reloaded a newer generation, exercised authorized refresh, cancellation, failure, repair and disable. DesktopHeadless checked real analyze, layer totals, session readback and successful and failed timing output including protected paths. Phase-wide tooling and native checks remain at the end.

The desktop command uses CODECALLNAVIGATOR_ENGINE and a separate CodeCallNavigatorBlood data location or CODECALLNAVIGATOR_BLOOD_DATA_DIR. The executable replays successful messages on stderr at completion. Interactive workers publish progress during the run. Blood needs a separate root build for service-bearing main and matching dependency capability ceilings. UI direct filesystem, environment, process and stdio usage remains forbidden by the boundary checks. Remove staging when the same service entry builds as a dependency and the consumer and headless tests still pass. Keep the process adapter until standard streams preserve bounded cancellation, event ordering, process ownership and reaping.

## TASK-188 desktop projection and group navigation

Rust cases in src/projection.rs, groups, focus, aggregation and src/navigation.rs are covered by DesktopProjection, desktop traversal and grouping tests, and DesktopJobs. The isolated Rust projector and Blood consumed the same saved graph through both CLIs. Compared identities, labels, members, ordering, cycles, counts, classified links, omissions, paths, expansion and focus across the 1,500-node and 6,000-edge page boundaries. The selection change regression failed before the fix. Late worker results are rejected, and history preserves grouping, selection, filter, endpoints, expansion and cameras through refresh.

Blood 0.0.26 macOS arm64 focused final changes-dqkatmp2 passed 18 stages including 77 desktop unit cases. Setup 11.44 s, compilation 218.37 s, tests 100.38 s, cleanup 2.66 s, other 0.18 s. Phase-wide selector tooling and native checks remain at the end.

Rust defaults to the project, class and method hierarchy. Blood keeps that default and adds opt-in namespace/package, folder, file and layer partitions checked with synthetic identities. Those additional modes have no identical Rust menu command. Session import uses the reference hierarchy. Replace custom grouping and walking only when a library reproduces separate directed distances, ties, stable parent choice, edge identity, cycle flags, complete aggregation before paging and pinned focus on both saved fixtures.

## TASK-189 entry points and boundaries

The saved DesktopConnections fixtures compare src/projection/connection_overview.rs and boundary_overview with Blood over both CLIs. Entry and call overviews matched identities, labels, class summaries, evidence offsets, directed bundles and class pairs. The compact fixture matched Rust endpoint positions and sizes, route control points and labels within 0.01 logical units. Verified directional totals, inspector samples, isolated classes, Auto fallback, entry witness replay, functional core and shell roles and drill-down, 52 catalog rows with visible previews only and a 14-neighbor gateway with out-of-range page recovery. Navigation tests cover independent camera and filter state, stale requests, preview errors and missing focus. DesktopJobs exercises real worker delivery after switching modes.

Blood 0.0.26 macOS arm64 focused final changes-aokfwl6j passed 18 stages with 94 desktop units and 32 integration cases. Setup 11.16 s, compilation 159.77 s, tests 104.69 s, cleanup 2.57 s, other 0.16 s. Phase-wide native checks remain at the end.

TASK-146 design approval remains open. Standalone presence selects the compact candidate and absent standalone preserves the legacy adaptive template. Expanded templates have structural and overlap tests. They currently use one adaptive placement trial and simpler leads without iterative contact refinement. Dense expanded layouts may differ visually. TASK-190 owns Graphviz geometry for ordinary views and details. Retain the custom area planner until a replacement preserves the tested ownership, orientation, evidence, labels, inspector and obstacle cases. Compare dense expanded maps again before UI sign-off.

## TASK-190 shared geometry, motion and hit testing

The Rust projection example uses src/projection/geometry.rs and geometry_dot.rs. DesktopProjection compares a real five-card Graphviz 16.1.2 layout with parallel edges, a loop and disconnected components over both CLI generations, forces immediate child timeout and checks the next layout. The initial comparison caught a 0.95 pt control-point difference. Matching the reference f32 conversion of points to inches brought all positions, sizes and controls within 0.01 pt. DOT requests use numeric identifiers and hex cluster names, a 15 second process deadline, 32 MiB output and 64 KiB diagnostics. JSON validation replaces the previous plain-size decoder and tests. The desktop currently resolves dot from PATH. Packaged discovery still belongs to distribution work.

Blood now uses the 0.0.26 SDK motion.sample spring with Rune's independent settling thresholds and explicit frame time. Tests cover interrupted transitions, port anchoring, ghosts, reduced motion, file bounds, cursor zoom, measured label changes, preserved geometry after timeout and stale worker rejection. SceneIndex tests cover zoom limits, 300 cards and 6,000 edges, overlapping targets, padded clipping, dash phase, arrow tangents, and pan without rebuilding the index. Replace custom route/index code only with matching cubic, clipping and hit results. Frame publication still copies scene values pending TASK-214.

Blood 0.0.26 macOS arm64 focused final changes-nlzp496t passed 19 stages with 112 desktop units and 33 integration cases. Setup 11.23 s, compilation 160.42 s, tests 104.28 s, cleanup 2.58 s, other 0.24 s. The Linux image now provisions Graphviz from the existing checked release source. Full native and cloud verification remain at the phase boundary.

## TASK-191 explorer, lookup, inspection and source

DesktopBrowse and DesktopLookup exercise the Rust and Blood CLIs on the same saved graphs. Against src/explorer, search.rs, inspector.rs and source_popup, verified lazy child loading, symlink leaves, root and generation changes, directory retry, 64 same-name results across three pages, filter widening and undo, file and class activation, reciprocal reveal, linked roots, neighbor paging and parallel relationships with original edge offsets. The source worker retains analyzed CRLF and live normalized content separately. Byte and line tests cover Unicode, invalid locations, selection direction, copy, syntax, cancellation, delayed hover and stale close. Clipboard and color mapping remain with UI.

Blood 0.0.26 macOS arm64 focused final changes-v__b9vy2 passed 18 stages with 130 desktop units and 36 integration cases. Setup 10.96 s, compilation 160.61 s, tests 105.87 s, cleanup 2.59 s, other 0.20 s. Native and cloud checks remain at the phase boundary.

For 10,000 candidates the worker substring sample took 0.104 ms for Blood indexed symbol lookup after a 1.512 ms index build, 0.718 ms for loaded explorer filtering, 0.271 ms for SDK fuzzy and 0.200 ms for SDK exact. These are single in-process samples of the Rust-compatible paths, excluding IPC. Both SDK modes changed equal-name order and Unicode final sigma matching. Keep fuzzy test-only until all six cases preserve offsets. The SDK lexer covers Rust and TypeScript. Retain the Java and C# scanner and TSX masking until standard support passes multiline and exact byte tests. Native styling remains unverified.

## TASK-192 ordinary and expanded flow workspaces

The DesktopFlow journey compares src/flow_workspace and flow_residency.rs behavior using Rust and Blood sessions, immutable source bodies that differ from disk, and real Graphviz. Verified fixed flow box layout, link curves and hit testing, per-visit camera and scroll, previous method and graph return, body unavailable, cancellation and retry, stale publication, occurrence-specific calls and source mounting, recursion, depth stop, collapse and recovery of ordinary selection. Unit checks cover malformed spans and addresses, stop badges, cleanup, blocked selections, shared markers and retaining resources while comparison is visible. The test clock advances 59,999 then 60,000 ms and checks an acknowledged CLI unload, empty desktop cache and a fresh successful load. The CLI has no idle deadline.

Blood 0.0.26 macOS arm64 focused final changes-09cahoku passed 17 stages with 143 desktop units and 37 integration tests. Setup 11.53 s, compilation 177.58 s, tests 108.18 s, cleanup 2.74 s, other 0.12 s. Full core and native checks remain at the phase boundary. Comparison detail uses its own pair and target identities in TASK-193. Ordinary cache entries and history currently copy source data. TASK-214 must measure and bound retention. Preserve structural call identity, source byte ownership and typed stop reasons when replacing the wire glue or manual Graphviz adapter.

## TASK-193 comparison state

DesktopCompare, DesktopPair and DesktopSnapshots replay src/flow_comparison and src/engine_client/flow_comparison with real temporary Git histories, TypeScript compilation, saved graphs and Graphviz. Both CLIs passed. The project is resolved before and after the operation. Tracked Git changes have their own binding and captured commits. The graph identity retains the requested refs, variants and both digests. A missing graph leaves the tracked diff usable. A rename appears as removed and added paths following the CLI. Verified cancellation with an actual held result, mutation after capture, mismatch and retry, pending project change, two snapshot variants, failed detached preparation with preserved state, confirmed Worktree reanalysis and generation-bound reopen. Active graph adoption stays separate.

Compared one- and two-hop class geometry, class source and method diff marks, call following and back, manual, absent and unsupported targets, independent cameras and immutable sources after a later edit. Current page matches supply exact method diff marks. Other changed methods require loading their change page. Keep exact-target preparation, paired layout, binding guards and manual attribution until equivalent SDK operations pass these same fixtures.

Blood 0.0.26 macOS arm64 focused final changes-bajcivff passed 19 stages with 158 desktop units and 40 integration tests. Setup 12.17 s, compilation 198.91 s, tests 135.50 s, cleanup 2.70 s, other 0.20 s. Native and cloud verification remain at the phase boundary.

## TASK-214 · Prepared readers and pan cost

Reference src/presentation_cache.rs, src/camera.rs, src/graph_layout.rs, src/graph_motion.rs and src/pan_profile.rs. View and incremental selection tests compare fresh publications, grouped membership and hit results across navigation, filtering, expansion, metric changes, hover, camera, scale, theme and generation replacement. A stale completion cannot displace the current page. Publish once, then republish against an earlier reader from the same owner. Apply paint_offset to strokes and arrow triangles. The full containment test reuses paint until clipping changes. Partial scenes query the spatial index and clip visible segments. Replace manual stamps and translation only when an SDK cache passes these equivalence and ownership checks.

macOS ARM64, Blood 0.0.26, focused final changes-_0ms7o_g (selector setup checkpoint 39f1c92). 166 desktop units and 41 integration cases passed. Setup 11.61 s, compilation 173.39 s, tests 142.02 s, cleanup 2.74 s, other 0.19 s. DesktopPan loaded the saved CLI graph, exercised a Graphviz path (2 cards, 1 edge), then used the fixed src/canvas_fixture.rs grid (300 cards, 6000 edges, zoom 0.16/0.20/0.24 at 1× and 2×). All 504 frames matched, with 12 warm and 60 measured per setting. Zero index rebuilds or measured pan allocations. Dense publication medians 0.0226–0.0255 ms reused versus 0.2375–0.2539 ms cold. Mean heap traffic 23,071 versus 3,689,359–4,633,199 bytes per publication, three versus 12,015 buffer copies. Includes hover lookup, excludes rendering, comparison assertions and release. This is CPU preparation only.

DesktopPair held two readers through three switches per CLI. The first release freed zero counted bytes and the last freed the full 7,971 logical bytes on the first Blood cycle (1,186 flow and 6,715 comparison). All cycles matched their measured totals. Logical bytes count selected UTF-8 and geometry, excluding allocator overhead, indexes and shared backing. First Blood cycle desktop RSS stayed at 8,480 KiB across release. Closing a comparison drops pair detail and history. Active history remains limited to 100 visits and the flow cache to 32 entries with idle expiry. Those limits bound counts, not bytes per arbitrary project.

## TASK-194 · Headless qualification

Use the Rust desktop journeys above and src/ui_tests/cli_backend as the behavioral reference. TASK-213 through TASK-214 document the individual cases and exceptions. The package now exposes a single scoped coordinator. The UI imports only the desktop package and consumes typed actions and immutable readers. No engine implementation, sample graph or prototype is linked as a substitute. See doc-38 for the bridge review and SDK replacement criteria.

| Journey | Headless evidence |
| --- | --- |
| Entry, projects, builds, analysis, failure and cancellation | DesktopHeadless, DesktopJobs and DesktopWorkflow cover analyzed results, timings, invalid destinations, stale completion and active compiler shutdown. DesktopSession exercises workspace import and recovery. |
| Freshness and automatic refresh | DesktopObserve and DesktopWorkflow check observer state, cancellation and adopted generations. |
| Canvas, controls, filters, history and paths | DesktopProjection, DesktopConnections and DesktopPan check Rust reference output, geometry, paint and hit order. Expanded boundary trace tests pin the selected class when changing traces, expand a bundle without layout and reverse the cumulative adjustment at the current zoom. |
| Files, search, inspector and source | DesktopBrowse and DesktopLookup exercise the saved graph, live files and source selection. |
| Flow, expansion and comparison | DesktopFlow, DesktopCompare, DesktopPair and DesktopSnapshots check history, historical source, snapshot variants, reader retention and release. |
| External consumption | DesktopConsumer uses the packaged Blood CLI, two independently analyzed TypeScript projects, a real Graphviz layout and SQLite. It rejects stale actions, checks shared reader counts, navigates back and forward, inspects a method, opens flow, switches away and back and verifies the saved generation. The shutdown check observes descendant PIDs across process groups. |

Linux ARM64 verification snapshot 8081508e1adf1ca45a0a29d2149b570116563595dc963ff8077ff81056421b4c from base f7a5ab7. Cloud-unit changes-9dc4m_rm and cloud changes-busm2o8b passed, including 170 desktop unit tests and 185 integration cases. Setup 27.37 s, compilation 335.30 s, tests 678.58 s and cleanup 1.08 s. The command needs libm for SQLite FTS5. For Node builds reporting MainThread verify the Linux executable of the sampled descendant before requesting cancellation. First useful view 68.8 ms, repeat filter navigations 9.0/14.9/8.9 ms, launch to exit 430.5 ms, 31 sampled descendants, none remaining.

Timing starts inside the consumer before worker startup and ends at visible laid-out cards. Navigation includes query, layout and publication. Launch to exit is measured externally. These single runs include process overhead and can vary with host load. Memory evidence covers bounded queues and history, observed descendants and the counted reader payload in TASK-214. No fixed RSS ceiling is inferred.

Native widgets and visual quality remain for the UI phase. The trace transitions have headless coverage. Expanded maps use the Blood area planner without Rust's iterative contact refinement. Preserve the dense-map design review in TASK-146 and verify actual trace painting with TASK-205. A comparison's source annotations require the relevant change page. The SDK substitutions and geometry tolerances in the individual task entries still apply.

macOS ARM64 final selector changes-1discp7c from f7a5ab7 against the same executable tree as Linux passed 93/93 stages. Setup 17.50 s, compilation 740.88 s, tests 2227.10 s, cleanup 58.42 s and other checks 220.59 s. All nine acceptance gates passed, including C# desktop, flow comparison and expansion on the packaged Rust app. This settles the deferred native checks for TASK-213, TASK-184 through TASK-193, TASK-214 and TASK-194. No Blood native UI is claimed. The external Blood consumer reached first useful layout in 125.7 ms and repeated filter navigations in 32.9/31.7/32.9 ms. Launch to exit 1036.5 ms, 25 observed descendants and none left. First view varied across runs (162.5 ms in changes-sguea0af and 305.0 ms in the focused run changes-lad4lrov). Dense 300/6000 publication medians were 0.250–0.263 ms cold and 0.022–0.025 ms reused on this final run. See TASK-214 for the scope of these CPU samples.

## TASK-195 · Open Canvas shared controls

The shell reference case starts with src/theme.rs, src/icons.rs and src/ui_tests/open_canvas_fidelity.rs. The Rust test blood_palette_matches_light_and_dark_rune_roles checks the semantic palette. native_metal_control_fidelity_captures compares the Rune views against tools/verification/ui_controls.blood through actual host fonts and Metal surfaces. Set CODECALLNAVIGATOR_FIDELITY_CAPTURES to an ignored output directory before running the final selector to retain the paired images and measurements. The separate blood_controls_desktop_acceptance gate checks nine AppKit names and dark then light effective appearance. Keep the desktop consumer headless.

In the Mac run from 28fdbea, both themes at 1× and 2× matched all ten bounds in x, y and height. Maximum logical width difference was under 0.009 pt. Require advances within 1/64 pt, bounds widths within 1/64 physical pixel and ascent and descent within 0.5 pt. These checks do not permit differences in focus, hit routing, selected options, editing, disabled controls or appearance transitions.

Compare text ink independently in the 640 × 360 pt sheets. Use logical x, y, width and height for Compare flows (32,26,106,20), Tests (51,96,39,24), Callers (154,98,63,24), Callees (235,98,68,24), depth (350,96,13,24), field (30,170,50,26), body (24,238,93,26) and mono (24,285,112,26). Multiply by backing scale. Weight each pixel by the absolute red-channel difference from the top left background, ignoring differences of 60 or less on the 8-bit scale. Compare the resulting vertical centroids in points. Maximum differences were under 0.94 pt for controls and 1.70 pt for standalone text. Blood renders lighter strokes, especially in dark mode. The depth chevron, checkbox mark and field shadow also have small raster differences. Review these again in context in TASK-208. See doc-38 for the removal criteria of the UI adapters.

Approved raster tolerance for TASK-195 is at most 1 pt of vertical ink displacement on control labels and 2 pt on standalone text. Recheck both scales and themes in TASK-208. This tolerance applies only to raster variation.

Verification from 28fdbea passed all 80 macOS stages, including the native AX and appearance gate and paired control sheet. Both Linux ARM64 phases passed on matching code. TASK-195 records timings and the source snapshot. TASK-196 owns mounting these controls in the production shell.

## TASK-196 · Native shell, panes and cached workspace

The shell, panes and cached workspace cases passed from 268d5a6. Compare the empty Rune and Blood shells at 1050 × 680, 1420 × 900, 1717 × 1341 and 2100 × 900 in both appearances at 1× and the narrow dark case at 2×. The paired gate checks element bounds to half a physical pixel. The 48 pt allowance belongs to the pane width budget. The Rust shell draws no separate rail.

On macOS changes-2c0qd8bt passed 69 stages and deferred four while locked. Changes-uhu_246w passed all four on the same packages, including the native Blood window, menu and accessibility checks, resize, full screen and return, keyboard routing and focus restoration. The window probe mounts the production view with controlled state. The independent real SQLite restart test covers saved pane widths and visibility using both CLIs. Linux arm64 passed both phases. See TASK-196 for timing and doc-38 for the titlebar, appearance and motion adapters.

Review the lighter text, platform icon substitutions and shadow differences again in TASK-208. Project, filter, search and activity content belongs to the feature cases that follow. The native shell result does not qualify project loading or canvas interaction.

## TASK-199 · Dense and saved canvas qualification

The dense-canvas and saved-canvas cases replay the settled Rust geometry and camera from the copied profiling workspace. The 300-card, 6,000-edge scene and a smaller saved scene run through Rune and all three Blood consumers. Each run uses ten warm-up frames followed by thirty GPU-complete samples. Times below are median / p95 milliseconds from macOS changes-1l8lchb8. Rune includes its controls. Blood times cover the graph alone, so these rows cannot establish a full application speedup or displayed FPS.

| Scene | Scale | Rune | Blood standard | Blood mesh | Blood Metal |
| --- | --- | --- | --- | --- | --- |
| Dense | 1× | 9.38 / 12.00 | 28.05 / 32.21 | 41.93 / 50.45 | 4.48 / 4.80 |
| Dense | 2× | 12.34 / 13.25 | 69.58 / 73.42 | 105.77 / 111.53 | 4.98 / 6.40 |
| Saved | 1× | 1.34 / 1.43 | 0.36 / 1.01 | 0.35 / 0.41 | 0.35 / 0.56 |
| Saved | 2× | 3.18 / 3.41 | 1.04 / 1.50 | 1.00 / 1.07 | 0.55 / 1.35 |

Blood consumers agreed on every submitted primitive count. Dense mean segments were 56,816 with Blood desktop precision and 56,768 with Rune. A separate diagnostic replay using Rune precision matched 56,768 on both scales. Preserve desktop precision. Frame 10 dense crop mean absolute RGB channel differences against Rune were 3.23 and 2.75 for Metal, including Rune controls. Crops are diagnostic, not pixel identity. Tests cover empty and replacement uploads, frame reuse, resize and font rebind. Each backing scale needs a separate SDK surface. TASK-215 owns substitution, independent geometry and memory evidence. TASK-200 owns production mounting. See doc-38 for the adapter contract.

The full Mac run passed 73 stages and deferred four while locked. The unchanged build passed all four in desktop-only changes-dwk9jrrg, including full screen and return after one transient window size mismatch. Both Linux phases passed. See TASK-199 for run identifiers, revisions and timings.

## TASK-197 · Project selection and analysis

Reference project_picker.rs, build_picker.rs, activity.rs and analysis_failure.rs. The paired Open Canvas fixture covers startup, project and build popovers, running, cancellation, warning and failure feedback, discovery completion, details and no builds at 1050 × 680 and 1420 × 900 in light and dark. Initial captures exposed vertical offsets in the popup, empty builds and activity row. The corrected controls meet the half-physical-pixel bounds check. Judge text by the TASK-195 tolerances. Compare transient overlays after opening because Rune fades them in.

Focused native run changes-dp816j9f passed 16 stages. Cmd-O and the project command each opened the real folder chooser at a Unicode folder. Cancellation restored focus. Automated approval timed out, so successful folder dispatch was tested separately with the actual Unicode directory and both engines. The real workflow covers linked roots, saved reopen, compiler cancellation, a broken nested TypeScript build and retry with one target. The last published graph survives failed work on the same project. TASK-198 covers validity and refresh. TASK-200 mounts graph presentation.

## TASK-215 · Renderer substitution

One prepared scene per swap window, with a five-frame Standard → Metal → Mesh → Metal → Standard replay. The native check compares ordered geometry, stroke offset, triangles, text bounds and resolved clips against the same desktop state, then verifies each detach, camera, selected hit, focus and retained scene. A grouped boundary map adds direct and possible links to the dense and saved cases. All six swap windows passed with zero reported drops. Each timed backend had its own process and 42 submissions including warm-up and replacement. The 30 measured frames exclude teardown.

Dense 300 cards and 6,000 edges. Cells give median / p95 GPU-complete milliseconds and peak process RSS in MiB when measured. Rune covers the workspace, Blood covers graph rendering. CPU-intensive verification was also active during the full run. Compare the two runs separately.

| Run | Scale | Rune | Standard | Mesh | Metal |
| --- | --- | --- | --- | --- | --- |
| Focused xoxff7gy | 1× | 9.58 / 12.06 | 27.41 / 32.88 · 97.84 | 41.98 / 49.69 · 133.69 | 6.34 / 6.67 · 75.48 |
| Focused xoxff7gy | 2× | 13.13 / 15.46 | 69.65 / 73.70 · 147.91 | 108.04 / 114.83 · 180.58 | 8.07 / 8.36 · 121.89 |
| Full ezbzjmur | 1× | 22.87 / 46.43 | 33.93 / 41.97 · 101.89 | 58.20 / 82.18 · 133.91 | 10.90 / 16.88 · 77.97 |
| Full ezbzjmur | 2× | 22.01 / 31.06 | 89.39 / 103.85 · 149.56 | 137.45 / 145.94 · 182.09 | 13.61 / 27.52 · 127.45 |

Metal dense mean absolute channel differences from Rune were 3.23 and 2.75 at 1× and 2×. Saved differences were 1.13 and 1.12. Boundary differences were 0.02 and 0.01. In the full run at 2× all three consumers peaked between 91 and 93 MiB for saved and boundary graphs. Retain Metal for dense views. No standard path met the dense latency target. Metal also missed p95 in the loaded full run. Use TASK-209 for matched application-level memory and latency with an idle host.

## TASK-198 · Freshness and automatic refresh

Compare the activity summary and Analysis details against activity_model.rs, automatic_refresh.rs and freshness_workspace/diagnostics.rs. The validity message describes the recorded inputs. The stage timer describes only an active analysis attempt. A newer saved generation may be available even when a disconnected observer needs a retry. Preserve both facts. A complete valid observation with only unmapped inputs and no omitted reasons stays quiet without claiming that all inputs match.

The native Rune and Blood comparison adds stale input, generation replacement and eight long diagnostic paths with three omitted reasons. At 1050 × 680 and 1420 × 900 in both appearances the corrected panels pass the half-physical-pixel bounds check. Diagnostic entries scroll within 200 pt. Cmd-C copies the selected entry as a whole. Copy details includes the remaining report context and read-only verification command. Revisit arbitrary text selection and glyph weight in TASK-208.

DesktopObserve drives both CLI implementations on macOS and Linux. It covers observation loss and retry, external generation reload, automatic publication before and after generation, failure and recovery, cancellation, disabling, and renewed consent after adding a build. It reads the resulting snapshot to check both builds. The Linux selectors passed on 1da49f4a, and the Mac run xhqiz9_n passed all 36 non-windowed stages. See TASK-198 for desktop acceptance.

## TASK-200 · Interactive workspace graph

Compare src/view/graph_canvas/cards.rs, src/edges.rs, src/graph_emphasis.rs, src/graph_interaction.rs, src/view/graph_filters.rs and src/view/graph_controls.rs with the desktop graph_input and graph_emphasis tests and the UI graph tests. The desktop owns hit identity, delayed focus, drill-down, connector selection, history, emphasis, framing and motion. The UI supplies the control inset for framing while keeping the whole canvas available to pan and paint. The window retains the last painted reader through resize. Only direct calls use solid links.

The TASK-215 substitution test checks the same published geometry across renderers. The assembled workspace case in ui_graph_swap_probe.blood uses a deterministic four-card projection with 18 methods, three relationship styles, a cycle and a two-line title. It checks scroll ownership and member activation. The native GPU test captures Fit, reading zoom, active drag, moving geometry and reduced motion at 1× and 2×. It checks actual pane and row colors, connector pixels, primitive counts, movement, and motion completion. This is offscreen evidence. TASK-201 owns traversal on loaded projects, TASK-204 and TASK-205 own specialized maps, TASK-208 owns the full window review and TASK-209 owns end-to-end performance.

From develop 11aed0f, snapshot 22810617 passed both Linux selectors (changes-lbjhlos0 and changes-ml7djcb5). Mac changes-fiscandz passed 66 stages including 214 desktop and 54 UI unit tests and 467 integration Python tests. The console was locked for four window checks. The desktop retry below completed the four deferred gates.

## TASK-201 · Project navigation

Use the graph and traversal cases above with TASK-200 checkpoint a0f37f8. The headless replay in tests/test_blood_desktop_projection.py applies navigation actions on the same saved graph with both CLI engines and compares the resulting projections with the Rust desktop reference. Check the project and class drill-down, method routes, incoming and outgoing links, cycles, depth, camera center, history and filtered selections. The separate large snapshot exercises the 1,500-node and 6,000-edge limits. Blood's additional groupings have explicit membership checks, including a Java layer assignment.

The UI scene probe scrolls two class lists independently and inspects heading and visibility semantics. Real TypeScript reload and copied-session tests exercise selection reconciliation, Unicode group keys and camera persistence. macOS changes-9gfwgptw passed all 31 headless stages including the three performance tests. The controls gate passed on retry. These checks compare navigation state and projections. Repeat identical pointer sequences with Rune and Blood and review presentation before native sign-off.

## TASK-202 · Files, search and relationship inspection

Compare src/view/explorer.rs, src/view/search_modal.rs, src/search_shortcut.rs and src/inspector.rs. The Blood UI scenes exercise pointer selection, retry, symlink activation, focus preservation, virtual scrolling and reveal. The search cases exercise Cmd-F and Ctrl-F, Unicode editing and undo, retained text, category changes, disabled paging, keyboard travel, Enter and Escape. Host-event sequences test two standalone Shift taps within 400 ms and interrupt them with input or blur.

The real desktop lookup probe traverses 64 equal-label matches and more than 60 neighbors, reopens a selected result on page two after an unsuccessful file reveal, and checks linked sources, hidden classes and methods, parallel relationships and evidence signatures. The flow probe activates a search hit above a real saved flow. Both passed on macOS and Linux. Mac changes-afb1m58x passed 20 headless stages including 224 desktop and 68 UI tests. Live controls, modifier delivery, IME candidate placement, file artwork and VoiceOver remain for the native review.

## TASK-204 · Entry Points

Compare src/view/connection_listing.rs and src/view/graph_canvas/cards.rs. Headless SDK scenes cover header activation by pointer and keyboard, stale activation rejection, a 78-row scroll, search return by symbol, horizontal and vertical wheel input, route labels, ordered search steps and omission counts. Desktop checks cover history, camera isolation, clipped preview strokes, independent offsets and preserving the visible range after filtering beyond the first batch.

CompilerEntries.test_next_routes_and_witnesses compares both CLI readers on a real Next.js project. The route has 14 direct callee files, 12 displayed and two omitted, plus a long chain yielding a truncated 65-symbol search path. Tests distinguish framework entries from uncalled candidates, query routes, handlers and reachable classes, and check no matches. A legacy copy strips both metadata sources to verify refresh guidance. The catalog fixture separately covers starts, possible calls and page boundaries.

Snapshot 903b26d8 passed the 22 headless macOS stages in changes-y2wohggr, including 231 desktop and 74 UI unit cases. The native controls gate passed on retry. Compare live zoom, trackpad momentum, dense labels, clipping and drag versus header activation with Rune during native acceptance.

## Native retry for TASK-200, TASK-201, TASK-202 and TASK-204

On develop ca5ceaf the desktop-only selector from 11aed0f passed all seven stages in changes-dv5dvuhm. The retained Rust app inputs match 22810617. The Blood controls probe validated its current source fingerprint. C# desktop, Blood accessibility and shell controls, flow comparison and flow expansion all passed. Setup took 4.38 s, test execution 211.85 s and cleanup 1.54 s. No rebuild was needed.

Pair these results with the earlier runs above. The native shell probe exercises appearance, accessibility, resizing, focus, reduced motion and project dialogs. It does not open a populated Blood graph. Matching traversal clicks, populated search and inspector journeys, and live Entry Points presentation remain open in TASK-201, TASK-202 and TASK-204 respectively.

## Populated native window journeys for TASK-201, TASK-202 and TASK-204

The controls gate now starts separate visible Blood windows for Project, lookup and Entry Points. The retained probe includes the staged test sources in its fingerprint. Run the normal selector first, then use the desktop-only retry with the same base when necessary. The first successful scoped run was changes-k4jsd3o_ (11 stages). These checks complement the compiler, saved-graph, projection and scene checks above.

- Project follows the Rune traversal test single_click_walks_both_sides_and_restores_previous_selection_and_camera. Both start focused on m1, click the similarly named m2, use Back and Forward, return to Overview and double-click app and Center. Compare selection before focus commitment, caller and callee order, camera, history, four classes and sixteen methods. Fixed test geometry isolates hit delivery. The paired projection oracle covers Graphviz geometry, paths, cycles, cross-links, paging and hidden counts.
- Lookup posts modifier, key and Unicode text events to the window inbox. Check native accessibility names, query retention, row scrolling, keyboard activation, disabled Flow, caller paging and parallel relationships. Scroll to Copy relationship and click it in the visible Inspector. Check the prepared text without overwriting the user clipboard. Real query results, filtering and flow transitions remain covered by the paired desktop tests.
- Entry Points uses 64 recognized entries over two catalog pages and an excluded candidate. Replay list zoom, wheel scrolling, framework activation, Back, overview magnification, pointer drag, card activation and camera restoration. The window uses the production gesture handler for a 1.2 scale sample. Route metadata, callee previews and directed exploration also have separate compiler-backed and scene checks.

The probes use explicit presentation fixtures and window-local input. They do not measure physical trackpad momentum, keyboard hardware, IME composition, external VoiceOver speech or pixel fidelity. Keep the visual review in TASK-208.

## Blood 0.0.30 qualification

TASK-224 from 635feba on macOS arm64 verified all three release archive hashes, 18 product dependencies and ten per UI prototype. Updated Ffi.links, YAML, lock checks, notice provenance and Clang floors. The new toolchain test failed before the helper was implemented. Development changes-ufma3i02 passed 7/7. A nested Linux clone triggered the ownership guard in changes-o0ciob1d. Moved the finished clone outside the scan without weakening cleanup. Offline Linux arm64 snapshot b41dfcb passed cloud-unit changes-jrk9pf_0 and cloud changes-azu8ysce (16 stages, 186 integration cases, setup 23.14 s, compile 266.13 s, tests 632.64 s, cleanup 1.08 s). Mac changes-pl__70os passed 71 stages, including independent builds, package consumers and 468 Python integrations (setup 19.00 s, compile 668.60 s, tests 1909.97 s, cleanup 50.07 s, other 179.72 s). Four desktop gates deferred on lock. Retain the desktop command root and the existing prototype smoke work in TASK-218.

## Blood titlebar and native retry

TASK-225 from 0518ad0. Development changes-8ytrqiw5 passed. Mac changes-f_vbegkx reached the Python stage timeout during simultaneous Linux verification. Linux snapshots nmy5geuf and o6u5m1gs reported Rust descendant ownership changes in different tests. The same 51d72e1 snapshot passed offline in isolation, changes-1ykvhp1v, 186 integrations (setup 15.79 s, compilation 289.20 s, tests 669.83 s, cleanup 1.09 s). One shell key timeout prompted an AppKit activation check. The next Blood gate passed while the Rust comparison probe timed out on hover. At user direction the mixed rerun changes-j9ms85o5 stopped after the updated Blood probe build and cleaned up. Use only Blood checks for this work. The selected Blood native stages in changes-01ktahn1 passed all eight headless header combinations and five live modes including resize and fullscreen restoration (setup 2.77 s, compilation reused, tests 8.54 s, cleanup 0.78 s). Header spacing follows the Rune formula, with live clearance checked on the attached display. Both scales used headless zero clearance. No physical button or drag automation.

## Blood scrolling and capture

TASK-226 from 0692e8b on macOS arm64. The Files cursor regression failed before migration. Blood treats a press without prior hover as touch, so the Inspector mouse test now moves onto the divider before pressing. An initial native run (changes-93bcvom9) timed out at the shell folder shortcut, exit 90. After adding Search wheel and keyboard coverage, development changes-m4wbm53x passed. Final changes-cujaxrrp passed all 12 Blood-only stages selected from the UI plan at user direction. The 14 unit harness cases included 74 Blood UI cases. Seven integration cases, eight headless header configurations and five live modes (access, shell including the folder dialog, Project, lookup and Entry Points) passed. Setup 8.29 s, compilation 46.81 s, tests 62.96 s, cleanup 2.60 s. Rust application verification excluded.

## TASK-205 · Boundary overview and listing

The invocation, architecture and TASK-146-candidate rows above use src/boundary_selection.rs, src/view/architecture_status.rs and src/projection/boundary_overview/call_map.rs. The TASK-189 DesktopConnections comparison records the earlier Rust geometry and evidence baseline. TASK-146 subsequently rejected the collapsed prototype. TASK-205 supersedes the earlier payload-based template choice. The standalone section now controls inclusion of extra edges and isolated classes. The normal Blood overview uses expanded regions and full class cards. A missing section preserves the legacy input. The compact template remains a comparison fixture. The user chose expanded regions and full-size standalone cards for TASK-205. Keep the existing adaptive planner. The reference experiment compares two expanded placements on the same input.

Run ./verify-changes.sh --run with the changes present. The headless boundaries journey in tools/verification/ui_native_boundaries.blood uses the core invocation query, one three-member Access region, two callers, a shared dependency and an isolated class. It captures the same standalone-capable snapshot in compact and expanded form at Fit and 1× logical zoom. The generated images use the prefix target/verification/blood-controls/boundary- and include Fit and detail for legacy, compact, expanded and standalone, plus drag and trace. Legacy omits the additive payload. The isolated class appears only with the additive response. Compare these separately from the TASK-146 saved-graph results. The seven-class case cannot establish dense graph parity.

The connection architecture tests cover negotiated choices and fallback. Boundary UI tests cover keyboard selection, Escape, listing targets and the inspector. The map and trace tests check directional counts, anchor restoration and separated bundle hits. The header opens the gateway. A region press selects all members. Pressing the gateway card traces the class. The separate keys prevent a one-hop selection on the gateway from overwriting the whole region. Retain the custom area planner and lane offsets until equivalent first-party routing passes the multi-zoom hit tests, label clearance, stable class anchoring and dense contact comparisons. TASK-203 owns navigation from the retained method and invocation locations.

### Expanded headless verification

The shared reference in src/projection/boundary_overview/tests.rs exercises the parent placement and the opt-in expanded_call_comparison variant. The Blood expanded_reference case copies its ownership, directed edges, resolution and snapshot IDs. The Blood case checks the isolated sixth card, two-edge forward bundle, separate reciprocal call and source-edge IDs. Adding 600 members and then 2,000 duplicate calls kept all 605 rectangles disjoint with the same positions and world extents. The 2,006 links still form four external routes. This is a comparison of the checked-in contracts, using the Blood selector.

The synthetic four-region case keeps 24 links in 12 directed routes, with two additional isolated cards. Removing regions produces ten cards and 24 routes. Six fixed trunks have nine proper crossings. At 1× five captions fit without overlap. At 0.3× all six are suppressed. Zoom refresh now updates expanded captions too. An obstructed 300-unit direct span uses a 396-unit path with eight units of clearance. The separated lane tests exercise both collapsed and expanded stroke hits across three scales. At Fit the seven-card map occupies 39% zoom and the legacy response shows six cards at 37%. At 1× a link crosses open space above the gateway, clear of the member labels. A drag on a class moves the camera by 24 and 12 logical points before a click on that class starts tracing. The class stays anchored, its incidental links remain emphasized and Escape restores the panned camera. An isolated-only snapshot renders all seven cards without an empty result message.

The mounted style journey selects Calls, all eight architecture styles and Auto via the scrollable production menu. It checks declaration conflicts and the ambiguous Auto fallback in the Inspector. The expanded navigation journey selects the region below the header, checks two incoming pairs and one outgoing pair, follows snapshot evidence to a method and goes Back. It opens the gateway from the Inspector, pages 14 members and checks saved project and overview cameras. The UI tests also retain the method call site with file, line and column. The scenarios use synthetic snapshots and core in-process queries. They do not require a live CLI or an unlocked window.

The final changes-_h_ukv3p headless run passed 19 stages with no deferred gates. Setup took 5.17 s, compilation 18.45 s, tests 84.52 s and cleanup 1.97 s. The separate TASK-146 saved input and its two Rust captures were unavailable. Its reported 45 regions, 483 member classes, 531 standalone cards and 2,917 crossing routes describe the reference only. Neither the old engine payload nor the compact fixture reproduces the two expanded Rust routing runs. Blood still uses the adaptive planner and a bounded route search. Exact large-scene crossing and length deltas need that original snapshot and the corresponding baseline and candidate geometry.

### TASK-205 design decision and desktop verification

The committed reference in src/projection/connection_overview.rs picks the compact map when the standalone payload is present and the adaptive layout on legacy input. The opt-in comparison in src/projection/boundary_overview.rs expands the same cards twice. TASK-146 records 45 regions, 483 enclosed classes, 531 standalone cards and 2,917 crossings between groups in each scene. The original placement measured 1,268,020 intersections and 42,787 median length. The alternative measured 225,548 and 2,383 respectively. Both avoided unrelated cards. These are historical Rust measurements. The alternative changed placement and routing, retaining the same presentation. For the Blood MVP the user chose expanded regions and full-size standalone cards. The additive response preserves the isolated card and the no-region case independently of template choice. Exact routing on the saved input remains a TASK-146 investigation. The standard desktop gate has no dependency on that private graph.

The macOS desktop-only retry changes-mo00i5ic passed all four stages against the retained controls probe from the 19-stage run. The access, shell and lookup-access checks passed on the unlocked desktop. Setup took 0.642 s, compilation 0 s, execution 5.422 s and cleanup 0.827 s. The eight captures at Fit and detail plus the drag and trace frames use the headless renderer. The native gate covers host integration.
