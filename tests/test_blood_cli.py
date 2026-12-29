"""Only the actual executables exercise argv, exit status, Cargo and graph library locks."""
import fcntl
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from verification.blood_build import blood_environment


class EngineCli(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        self.project = self.root / 'sample project'
        self.project.mkdir()
        self.library = self.project / 'library'
        self.env = dict(os.environ, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library),
                        RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true')
        self.env.pop('CODECALLNAVIGATOR_RESOURCES', None)
        build = Path(os.environ['CARGO_TARGET_DIR']).resolve()
        self.blood = build / 'cold/engine'
        self.probe = build / 'cold/probe'
        self.rust = Path(os.environ['CODECALLNAVIGATOR_TEST_ENGINE']).resolve()

    def invoke(self, binary, *args, status=0, data=b''):
        result = subprocess.run([binary, *args], input=data, capture_output=True,
                                cwd=self.root, env=self.env, timeout=35)
        self.assertEqual(result.returncode, status, (binary, args, result.stderr[:1000]))
        if status:
            self.assertEqual(result.stdout, b'')
            self.assertTrue(result.stderr)
            return result.stderr
        self.assertEqual(result.stderr, b'')
        return result.stdout

    def test_parse_choices(self):
        workspace = Path(os.environ["TMPDIR"]) / "engine-workspace"
        subprocess.run(["blood", "test", "ccn_engine", "--frozen"], cwd=workspace,
                       env=blood_environment(self.root / "compiler-cache"), check=True, timeout=90)

    def test_argument_errors(self):
        project = ('--project', self.project.name)
        cases = [
            ('unknown',), ('--help', 'extra'), ('-V', 'extra'), ('query', 'extra'),
            ('capabilities', 'extra'), ('query-session', 'extra'), ('serve-once', 'extra'),
            ('analysis-session', 'extra'), ('observe', '--auto-refresh', 'extra'),
            ('discover',), ('discover', '.', '.'), ('graph-path', '.'),
            ('clear-cache', '--project'), ('clear-cache', *project, '--all'),
            ('analyze-native',), ('analyze', *project, '--output', 'other'),
            ('analyze', *project, '--root', 'repo=other'), ('watch', *project, '--root', 'bad'),
            ('analyze', '--', *project), ('analyze', *project, *project),
            ('verify', *project, '--', '--project'), ('verify', *project, '--cargo-feature', 'http'),
            ('compare', *project, '--base', 'HEAD'), ('compare', *project, '--base', 'a', '--base', 'b'),
            ('impact-preview', *project, '--base', 'HEAD', '--head-snapshot', 'id'),
            ('snapshot-status', *project, '--revision', 'a', '--target', 'b'),
            ('prepare-snapshot', *project, '--revision', 'a', '--cargo-target', 'x', '--cargo-target'),
        ]
        for args in cases:
            with self.subTest(args=args):
                expected = self.invoke(self.rust, *args, status=2)
                self.assertEqual(self.invoke(self.blood, *args, status=2), expected)

    def test_help_version_and_capabilities(self):
        expected = self.invoke(self.rust, '--version')
        for flag in ('-V', '--version'):
            self.assertEqual(self.invoke(self.blood, flag), expected)
        # Blood intentionally advertises just the currently available subset.
        exposed = {'--version', 'capabilities', 'query', 'query-session', 'discover',
                   'analyze', 'clear-cache', 'graph-path', 'watch', 'observe', 'verify', 'snapshot-status', 'prepare-snapshot'}
        lines = self.invoke(self.rust, '--help').decode().splitlines()
        usage = [line.split(' ', 1)[1] for line in lines if line.split()[1] in exposed]
        self.assertEqual({line.split()[0] for line in usage}, exposed)
        alias = self.root / 'ccnavigator'
        alias.symlink_to(self.blood)
        for binary, name in ((self.blood, 'codecallnavigator-engine'), (alias, 'ccnavigator')):
            help_text = ''.join(f'{name} {line}\n' for line in usage).encode()
            for flags in ([], ['-h'], ['--help']):
                self.assertEqual(self.invoke(binary, *flags), help_text)
        reference = json.loads(self.invoke(self.rust, 'capabilities'))
        supported = ('query_version', 'analysis_failure_version', 'default_limits', 'maximum_limits')
        features = {key: reference[key] for key in supported}
        for kind in ('entry_points', 'invocation_boundaries', 'architecture_boundaries',
                     'flow_expansion', 'flow_languages', 'source_origins', 'generation_binding',
                     'flow_resources', 'generation_required', 'freshness', 'automatic_refresh', 'analysis_session', 'local_snapshots'):
            features[kind] = reference[kind]
        features['operations'] = (
            'flow_resources status snapshot inspect live_source architecture search entry_points '
            'invocation_boundaries architecture_boundaries symbol source explorer selection '
            'render_selection neighbors flow flow_expansion freshness snapshot_status'
        ).split()
        self.assertTrue(set(features['operations']).issubset(reference['operations']))
        self.assertEqual(json.loads(self.invoke(self.blood, 'capabilities')), features)

    def test_build_discovery(self):
        files = {
            'web/tsconfig.json': '{"files":["main.ts"]}',
            'web/tsconfig.test.json': '{"files":["main.ts"]}',
            'web/main.ts': 'export const value = 42;',
            'web/node_modules/skipped/tsconfig.json': '{}',
            'api/App.csproj': '<Project Sdk="Microsoft.NET.Sdk"/>',
            'service/pom.xml': '<project><artifactId>example</artifactId></project>',
            'rs/Cargo.toml': '[workspace]\nmembers = ["member"]\nresolver = "2"\n',
            'rs/Cargo.lock': 'version = 3\n\n[[package]]\nname = "member"\nversion = "0.1.0"\n',
            'rs/member/Cargo.toml': '[package]\nname = "member"\nversion = "0.1.0"\nedition = "2021"\n',
            'rs/member/src/lib.rs': 'pub fn value() -> u8 { 42 }',
        }
        for name, text in files.items():
            path = self.project / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        args = ('discover', self.project.name)
        expected = json.loads(self.invoke(self.rust, *args))
        found = json.loads(self.invoke(self.blood, *args))
        self.assertEqual(found, expected)
        targets = {Path(row['path']).relative_to(self.project).as_posix() for row in found['targets']}
        defaults = {Path(row['path']).relative_to(self.project).as_posix() for row in found['default_selection']}
        self.assertIn('rs/member/Cargo.toml', targets)
        self.assertIn('rs/Cargo.toml', defaults)
        self.assertNotIn('rs/member/Cargo.toml', defaults)
        # A missing or relative PATH must not grant an untrusted project
        # the ability to supply the executable used to inspect its manifest.
        trap = self.project / 'rs/cargo'
        trap.write_text('#!/bin/sh\n: > executed-locally\n')
        trap.chmod(0o755)
        self.env['PATH'] = ':.'
        self.invoke(self.blood, *args)
        self.assertFalse((trap.parent / 'executed-locally').exists())
        self.assertIn('web/tsconfig.test.json', targets)
        self.assertIn('web/tsconfig.json', defaults)
        self.assertNotIn('web/tsconfig.test.json', defaults)
        self.assertNotIn('web/node_modules/skipped/tsconfig.json', targets)
        self.assertEqual({row['language'] for row in found['targets']}, {'csharp', 'java', 'rust', 'typescript'})

    def test_graph_path_and_cache_scope(self):
        graph = ('graph-path', '--project', self.project.name)
        clear = ('clear-cache', '--project', self.project.name)
        for engine in (self.rust, self.blood):
            self.invoke(engine, *graph, status=2)
        artifact = json.dumps(dict(schema='codecallnavigator.graph.v2',
                                   graph=dict(nodes=[], edges=[], roots=[], diagnostics=[])))
        request = dict(root=str(self.project), op='publish', artifact=artifact,
                       second=artifact, metadata='null')
        self.assertEqual(self.invoke(self.probe, data=b'storage:' + json.dumps(request).encode()), b'ok')
        expected = self.invoke(self.rust, *graph)
        self.assertEqual(self.invoke(self.blood, *graph), expected)
        manifest = Path(expected.decode().rstrip('\n'))
        self.assertTrue(manifest.is_relative_to(self.library))
        saved = manifest.read_bytes()
        state, = (self.library / 'state').iterdir()
        caches = [state / f'inference.sqlite3{suffix}' for suffix in ('', '-wal', '-shm', '-journal')]
        outside = self.project / 'inference.sqlite3'
        outside.write_bytes(b'preserved')
        for engine in (self.rust, self.blood):
            with self.subTest(engine=engine):
                for path in caches:
                    path.write_bytes(b'corrupt')
                with (state / 'graph.lock').open('rb') as lock:
                    fcntl.flock(lock, fcntl.LOCK_EX)
                    self.invoke(engine, *clear, status=2)
                self.assertTrue(all(path.read_bytes() == b'corrupt' for path in caches))
                for count in (4, 0):
                    output = self.invoke(engine, *clear)
                    self.assertEqual(output, f'Cleared inference cache ({count} files removed)\n'.encode())
                    self.assertFalse(any(path.exists() for path in caches))
                    self.assertEqual(outside.read_bytes(), b'preserved')
                    self.assertEqual(manifest.read_bytes(), saved)
                    self.assertEqual(self.invoke(engine, *graph), expected)
