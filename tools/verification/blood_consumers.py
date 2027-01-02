"""Replay headless clients with each isolated Blood executable and the installed pair."""
import hashlib
import os
from pathlib import Path
import sys


# These are additional bindings of registered cases. The original cases keep
# their categories, engine, requirements, ignore settings and scheduling policy.
DESKTOP = (
    'engine_client::tests::real_engine_roundtrip_publishes_and_preserves_graph_on_failure',
    'engine_client::flow_comparison::client::real_tests::packaged_cli_decodes_bound_saved_catalog_and_detail_without_current_graph',
    'ui_tests::cli_backend::actual_cli_keeps_graph_context_across_edited_root_and_drives_search_source_flow',
    'ui_tests::cli_freshness::actual_cli_freshness_reload_preserves_loaded_binding_camera_and_discards_obsolete_jobs',
    'ui_tests::flow_comparisons::find_worktree_without_a_snapshot_rereads_git_changes',
    'ui_tests::flow_comparisons::selecting_revisions_rebinds_and_opening_a_picker_does_not_retarget',
    'ui_tests::flow_comparison_catalog::moved_tag_preserves_the_selected_commit_until_another_is_loaded',
    'ui_tests::flow_comparison_panes::target_and_back_restore_active_source_tab_scroll_selection_and_cameras',
    'ui_tests::flow_comparison_outcomes::incompatible_endpoint_membership_and_missing_cached_source_are_not_guessed',
)
MCP = (
    'stdio_queries::real_stdio_refresh_queries_and_errors_preserve_the_cli_contract',
    'stdio_freshness::real_freshness_preserves_cli_observations_and_generation_errors',
    'stdio_comparison::real_stdio_comparison_preserves_cli_pages_metadata_and_errors',
    'stdio_comparison::real_stdio_snapshot_preparation_and_comparison_preserve_cli_results',
)
CONSUMERS = (tuple('codecallnavigator/bin:codecallnavigator::' + name for name in DESKTOP)
             + tuple('codecallnavigator-mcp/test:' + name for name in MCP))
TEST_MCP = 'CODECALLNAVIGATOR_TEST_MCP'


def mixed_rust_selection(selected, cloud):
    # Rust replay belongs to the legacy mixed suites. A Blood-only run still
    # builds reference binaries when its own differential cases require them.
    return not cloud and sys.platform == 'darwin' and any(row['runner'] == 'rust' for row in selected)


def mcp_consumer_rows(inventory, selected, cloud=False):
    # Exercise every stdio target, including ignored acceptance journeys and
    # process fault probes. The adapter is the only substitution in this run.
    if not mixed_rust_selection(selected, cloud) or not any(
            row['category'] == 'integration' and row['component'] == 'blood-mcp' for row in selected):
        return []
    rows = [row for row in inventory if row['id'].startswith('codecallnavigator-mcp/test:stdio_')]
    if not rows or any(row['runner'] != 'rust' or 'native' in row['requirements'] for row in rows):
        raise ValueError('Expected registered headless Rust MCP stdio tests')
    return rows


def mcp_environment(build):
    return {TEST_MCP: str(build / 'warm/mcp')}


def verify_mcp_environment(output):
    build = output / 'build'
    expected = mcp_environment(build)
    if os.environ.get(TEST_MCP) != expected[TEST_MCP]:
        raise ValueError('Blood MCP executable binding changed')
    adapter = Path(expected[TEST_MCP])
    engine = build / 'release/codecallnavigator-engine'
    for key in ('CODECALLNAVIGATOR_ENGINE', 'CODECALLNAVIGATOR_TEST_ENGINE'):
        if os.environ.get(key) != str(engine):
            raise ValueError(f'Rust reference engine binding changed: {key}')
    for binary in (adapter, engine):
        if binary.parent.is_symlink() or binary.is_symlink() or not binary.is_file() or not os.access(binary, os.X_OK):
            raise ValueError(f'Missing or redirected consumer executable: {binary}')
    print(f'Running Rust stdio clients with {adapter} and {engine}', flush=True)


def consumer_rows(inventory, selected, cloud=False):
    if not mixed_rust_selection(selected, cloud) or not any(
            row['category'] == 'integration' and row['component'] == 'blood-engine' for row in selected):
        return []
    by_id = {row['id']: row for row in inventory}
    result = []
    for identity in CONSUMERS:
        row = by_id.get(identity)
        if not row or row['runner'] != 'rust' or 'native' in row['requirements']:
            raise ValueError(f'Expected a registered offscreen Rust consumer: {identity}')
        result.append(row)
    return result


def consumer_environment(build):
    package = build / 'blood-cli'
    engine = str(package / 'bin/codecallnavigator-engine')
    return {
        'CODECALLNAVIGATOR_ENGINE': engine,
        'CODECALLNAVIGATOR_TEST_ENGINE': engine,
        'CODECALLNAVIGATOR_FRESHNESS_EXECUTABLE': engine,
        # Runtime::discover otherwise injects the desktop source tree into every child.
        'CODECALLNAVIGATOR_RESOURCES': str(package / 'Resources'),
    }


def digest(path):
    with path.open('rb') as binary:
        return hashlib.file_digest(binary, 'sha256').digest()


def verify_consumer_environment(output):
    build = output / 'build'
    expected = consumer_environment(build)
    for key, value in expected.items():
        if os.environ.get(key) != value:
            raise ValueError(f'Packaged Blood consumer binding changed: {key}')
    package = build / 'blood-cli'
    binary = Path(expected['CODECALLNAVIGATOR_ENGINE'])
    resources = Path(expected['CODECALLNAVIGATOR_RESOURCES'])
    for path in (package, binary.parent, binary, resources, resources / 'analyzers'):
        if path.is_symlink() or not path.exists():
            raise ValueError(f'Missing or redirected Blood package path: {path}')
    if not os.access(binary, os.X_OK) or digest(binary) != digest(build / 'packaged/engine'):
        raise ValueError('Relocated CLI does not match the packaged Blood build')
    for key in ('CODECALLNAVIGATOR_RUST_WORKER', 'CODECALLNAVIGATOR_TEST_RUST_WORKER'):
        os.environ.pop(key, None)
    print(f'Running Rust consumers with {binary}', flush=True)


def installed_rows(mcp):
    # Repeat only real CLI cases. Fault probes already run in the mixed binding.
    if not mcp:
        return []
    by_id = {row['id']: row for row in mcp}
    return [by_id['codecallnavigator-mcp/test:' + name] for name in MCP]


def installed_environment(build):
    return consumer_environment(build) | {TEST_MCP: str(build / 'blood-mcp/bin/codecallnavigator-mcp')}


def verify_installed_environment(output):
    verify_consumer_environment(output)
    build = output / 'build'
    binary = Path(installed_environment(build)[TEST_MCP])
    if os.environ.get(TEST_MCP) != str(binary):
        raise ValueError('Installed Blood MCP binding changed')
    if any(path.is_symlink() for path in (binary.parent.parent, binary.parent, binary)):
        raise ValueError('Redirected Blood MCP package')
    if not os.access(binary, os.X_OK) or digest(binary) != digest(build / 'packaged/mcp'):
        raise ValueError('Installed adapter does not match the packaged Blood build')
    print(f'Running installed Blood MCP from {binary}', flush=True)
