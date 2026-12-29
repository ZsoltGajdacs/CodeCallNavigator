"""A copied Rust library must remain usable across an actual Blood publication.

Only the two executables can prove that the copied catalog still resolves its
objects and that switching the library back leaves the original working graph.
"""
from pathlib import Path
import shutil
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))

import agent_cli
import agent_mcp
import agent_mcp_journeys
from graph_bundle import graph_path
from test_blood_mcp_headless import Headless


class BloodMcpMigration(Headless, unittest.TestCase):
    def git(self, *args):
        return subprocess.check_output(
            ['git', '-C', self.project, *args], env=self.env, text=True, timeout=30).strip()

    def baseline(self):
        self.git('init', '-q')
        self.git('config', 'user.email', 'migration@example.invalid')
        self.git('config', 'user.name', 'Migration fixture')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', '/dev/null')
        self.git('add', 'entry.ts', 'other.ts', 'tsconfig.json')
        self.git('commit', '-qm', 'Baseline')
        # Give Rust a working generation distinct from the committed snapshot
        # Blood must prepare. Keep the two same-named symbols for disambiguation.
        (self.project / 'other.ts').write_text('export function start(): number { return 7; }\n')
        return self.git('rev-parse', 'HEAD')

    def rust(self, library):
        env = self.env | {'CODECALLNAVIGATOR_RESOURCES': str(ROOT),
                          'CODECALLNAVIGATOR_GRAPH_LIBRARY': str(library)}
        return agent_cli.Client(self.build / 'release/codecallnavigator-engine', self.project, env)

    def blood(self):
        return agent_mcp.Client(['codecallnavigator-mcp', '--engine', 'ccnavigator'],
                                self.env, project=self.project)

    def publish(self, original, commit):
        with self.blood() as client:
            current = client.call('rust-generation', 'graph_status', {'expected_generation': original})
            self.assertEqual(current['generation'], original)
            symbol = agent_mcp_journeys.inspect_graph(client, original)
            source = client.call('rust-source', 'symbol_source', {
                'symbol': symbol, 'origin': 'analyzed', 'expected_generation': original})
            self.assertEqual(source['generation'], original)
            prepared = client.call('prepare-base', 'prepare_graph_snapshot',
                                   {'revision': 'HEAD', 'targets': ['tsconfig.json']})
            base = prepared['result']['snapshot']
            self.assertEqual(base['identity']['commit'], commit)
            client.call('still-working', 'graph_status', {'expected_generation': original})
            (self.project / 'other.ts').write_text('export function changed(): number { return 42; }\n')
            latest = client.call('replace-working', 'refresh_graph', {})['generation']
            self.assertNotEqual(latest, original)
            client.call('obsolete', 'graph_status', {'expected_generation': original},
                        error='generation_mismatch')
            return latest, base

    def restart_and_fail(self, latest, base):
        args = dict(base='HEAD', base_snapshot=base['id'], head='WORKTREE')
        manifest = graph_path(self.project, 'ccnavigator', self.env)
        self.assertTrue(manifest.resolve().is_relative_to(self.library))
        before = manifest.read_bytes()
        with self.blood() as client:
            result = client.call('compare-after-restart', 'compare_graphs',
                                 dict(args, expected_generation=latest))['result']
            self.assertEqual(result['base']['snapshot'], base)
            self.assertEqual(result['head']['digest'], latest)
            self.assertFalse(result['graph_equal'])
            self.assertTrue(result['changes'])
            (self.project / 'other.ts').write_text("const invalid: number = 'broken';\n")
            failure = client.call('invalid-source', 'refresh_graph', {}, error='failed')
            self.assertEqual(failure['cli_event']['event'], 'failed')
            saved = client.call('last-good', 'graph_status', {'expected_generation': latest})
            self.assertEqual(saved['generation'], latest)
            self.assertEqual(saved['freshness']['input_status'], 'stale')
        self.assertEqual(graph_path(self.project, 'ccnavigator', self.env).read_bytes(), before)
        # Reopen the upgraded copy with the old reader, including the snapshot
        # and its comparison identity rather than only the current pointer.
        reader = self.rust(self.library)
        comparison = reader.query('rust-readback', dict(kind='compare', **args), latest)
        self.assertEqual(comparison['result'], result)

    def test_rust_library_upgrade_failure_recovery_and_isolated_rollback(self):
        commit = self.baseline()
        previous = self.root / 'original Rust library'
        rust = self.rust(previous)
        rust.analyze('seed')
        original = rust.query('original', {'kind': 'status'})['generation']
        manifest = graph_path(self.project, rust.engine, rust.environment)
        self.assertTrue(manifest.resolve().is_relative_to(previous))
        before = manifest.read_bytes()
        # Every writer is closed before copying the catalog and its sidecars.
        shutil.copytree(previous, self.library)
        worktrees = self.git('worktree', 'list', '--porcelain')
        latest, base = self.publish(original, commit)
        self.restart_and_fail(latest, base)
        self.assertEqual(self.git('worktree', 'list', '--porcelain'), worktrees)
        rollback = rust.query('switch-back', {'kind': 'status'}, original)
        self.assertEqual(rollback['generation'], original)
        self.assertEqual(graph_path(self.project, rust.engine, rust.environment).read_bytes(), before)
        rust.query('isolated', {'kind': 'status'}, latest, error='generation_mismatch')
