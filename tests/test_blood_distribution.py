"""Installed paths, compiler cleanup and process costs require real relocated executables."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

from test_blood_analysis import AnalysisFixture, wire


ROOT = Path(__file__).resolve().parents[1]
ADAPTER = 'Resources/analyzers/typescript/analyze.js'
WORKER = 'Resources/analyzers/rust/codecallnavigator-rust-analyzer'


def checksum(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def measure(binary, operation, payload, cwd, env):
    # wait4 attributes usage to this invocation, unlike a cumulative
    # RUSAGE_CHILDREN sample. ru_maxrss is a high-water mark, not summed RSS.
    with tempfile.TemporaryFile(dir=cwd) as out, tempfile.TemporaryFile(dir=cwd) as err:
        started = time.monotonic_ns()
        with subprocess.Popen([binary, operation], cwd=cwd, env=env, stdin=subprocess.PIPE,
                              stdout=out, stderr=err) as proc:
            try:
                proc.stdin.write(wire(payload))
                proc.stdin.flush()
                if operation == 'query':
                    proc.stdin.close()
                # serve-once interprets EOF as cancellation. Keep its pipe open.
                while True:
                    pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
                    if pid:
                        proc.returncode = os.waitstatus_to_exitcode(status)
                        break
                    if time.monotonic_ns() - started > 120_000_000_000:
                        raise subprocess.TimeoutExpired(proc.args, 120)
                    time.sleep(.001)
            finally:
                if proc.returncode is None:
                    if not proc.stdin.closed:
                        proc.stdin.close()
                    try:
                        proc.wait(timeout=30)
                    except subprocess.TimeoutExpired:
                        proc.kill()
                        proc.wait()
        elapsed = time.monotonic_ns() - started
        out.seek(0)
        err.seek(0)
        if proc.returncode:
            raise AssertionError((operation, proc.returncode, err.read(2000), out.read(2000)))
        peak = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
        return [json.loads(line) for line in out], dict(elapsed_ns=elapsed, maxrss_bytes=peak)


class BloodDistribution(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.stage = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'blood-cli'
        self.engine = self.stage / 'bin/ccnavigator'
        self.launches = self.root / 'worker-starts'
        runtime = self.root / 'runtime'
        runtime.mkdir()
        # Record the real analyzer script and PID, then replace this process
        # with Node. The restricted PATH contains neither CLI nor a checkout.
        node = shlex.quote(shutil.which('node'))
        wrapper = runtime / 'node'
        wrapper.write_text('#!/bin/sh\n'
                           f'printf "%s %s\\n" "$$" "$1" >> {shlex.quote(str(self.launches))}\n'
                           f'exec {node} "$@"\n')
        wrapper.chmod(0o755)
        (runtime / 'git').symlink_to(shutil.which('git'))
        self.scratch = self.root / 'compiler-output'
        self.scratch.mkdir()
        self.env = {k: v for k, v in self.env.items()
                    if not k.startswith(('CODECALLNAVIGATOR_', 'CCN_', 'BLOOD_', 'CARGO_'))}
        self.env.update(PATH=str(runtime), TMPDIR=str(self.scratch),
                        CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library))

    def workers_finished(self, expected):
        scripts = []
        for line in self.launches.read_text().splitlines():
            pid, script = line.split(' ', 1)
            with self.assertRaises(ProcessLookupError, msg='TypeScript worker survived CLI exit'):
                os.kill(int(pid), 0)
            scripts.append(Path(script).resolve())
        self.assertIn(expected.resolve(), scripts)
        self.launches.unlink()
        self.assertEqual(list(self.scratch.glob('ccn-ts-*')), [])

    def check_package(self, package):
        files = json.loads((package / 'Resources/BUILD_SOURCE.json').read_text())['files']
        actual = {p.relative_to(package).as_posix(): checksum(p) for p in package.rglob('*')
                  if p.is_file() and p.name not in ('.ccnavigator-install', 'BUILD_SOURCE.json')}
        self.assertEqual(files, actual)
        self.assertEqual(set(p.name for p in (package / 'bin').iterdir()),
                         {'ccnavigator', 'codecallnavigator-engine'})
        self.assertNotEqual(actual['bin/ccnavigator'], checksum(self.reference))
        self.assertEqual(actual['bin/ccnavigator'], checksum(self.stage.parent / 'packaged/engine'))
        self.assertEqual(actual['bin/ccnavigator'], actual['bin/codecallnavigator-engine'])
        self.assertEqual(actual['Resources/package.lock'], checksum(ROOT / 'blood/package.lock'))
        self.assertEqual(actual['Resources/analyzers.lock.json'], checksum(ROOT / 'analyzers.lock.json'))
        self.assertEqual(actual['Resources/Licenses/rust/Cargo.lock'], checksum(ROOT / 'tools/rust-analyzer/Cargo.lock'))
        for name in ('Resources/Licenses/Blood/UNICODE-LICENSE.txt',
                     'Resources/Licenses/Blood/THIRD-PARTY-NOTICES.md',
                     'Resources/Licenses/SQLite/LICENSE', 'Resources/Licenses/zstd/LICENSE',
                     'Resources/Licenses/java-callgraph2-LICENSE', 'Resources/Licenses/callatlas-LICENSE',
                     'Resources/Licenses/rust/inventory.json', ADAPTER, WORKER, 'Resources/analyzers/typescript/worker.js',
                     'Resources/analyzers/callatlas/callatlas.dll',
                     'Resources/analyzers/java-bytecode/lib/codecallnavigator-bytecode.jar',
                     'Resources/analyzers/gradle-metadata.gradle', 'Resources/analyzers/maven-metadata.jar',
                     'Resources/Licenses/CodeCallNavigator-AGPL-3.0.txt',
                     'Resources/Licenses/THIRD_PARTY_NOTICES.md', 'Resources/Licenses/Blood/LICENSE'):
            self.assertIn(name, files)
            self.assertGreater((package / name).stat().st_size, 0)
        self.assertTrue(os.access(package / WORKER, os.X_OK))

    def test_installed_resources_and_no_fallback(self):
        # Only a private installation can exercise missing resources without
        # mutating a package used concurrently by the other language checks.
        prefix = self.root / 'Moved package ü'
        subprocess.run([sys.executable, self.stage / 'install.py', '--prefix', prefix],
                       cwd=self.root, env=self.env, check=True, capture_output=True, timeout=90)
        self.engine = prefix / 'bin/ccnavigator'
        package = prefix / 'share/CodeCallNavigatorEngine'
        self.assertEqual(self.engine.resolve(strict=True), package / 'bin/ccnavigator')
        self.check_package(package)
        capabilities = [json.loads(subprocess.check_output([binary, 'capabilities'], cwd=self.root,
                                                          env=self.env, timeout=30))
                        for binary in (self.engine, package / 'bin/codecallnavigator-engine')]
        self.assertEqual(*capabilities)
        self.assertTrue(capabilities[0]['generation_binding'])
        self.assertEqual(capabilities[0]['cargo_analysis'], {'version': 1})
        (package / WORKER).unlink()
        reduced = json.loads(subprocess.check_output([self.engine, 'capabilities'], cwd=self.root,
                                                     env=self.env, timeout=30))
        self.assertNotIn('cargo_analysis', reduced)
        generation = self.serve(self.base)[-1]['digest']
        self.workers_finished(package / ADAPTER)
        # A valid checkout override must never rescue a broken installation.
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(ROOT)
        (package / ADAPTER).unlink()
        for missing in ('adapter', 'resources'):
            with self.subTest(missing=missing):
                if missing == 'resources':
                    (package / 'Resources').rename(self.root / 'hidden')
                failure = self.serve(self.base, 2)[-1]
                self.assertEqual(failure['code'], 'failed')
                self.assertTrue(failure['message'])
                self.assertFalse(self.launches.exists())
                self.assertEqual(self.query()['generation'], generation)

    def saved_bytes(self, binary, env):
        manifest = Path(subprocess.check_output([binary, 'graph-path', '--project', self.project],
                                                env=env, cwd=self.root, text=True, timeout=30).strip())
        objects = Path(env['CODECALLNAVIGATOR_GRAPH_LIBRARY']) / 'objects'
        raw = manifest.read_bytes()
        parts = json.loads(raw)
        saved = {'manifest': raw}
        for key in ('structure', 'flows'):
            record = parts[key]
            saved[key] = (objects / f"{record['digest']}.{key}.json.zst").read_bytes()
            self.assertEqual(len(saved[key]), record['compressed_bytes'])
        return saved

    def test_cold_warm_analysis_and_saved_query(self):
        # Independent libraries distinguish persisted cache hits from shared
        # state. Alternate order on refresh and record costs without time gates.
        self.source.write_text(self.source.read_text() +
                               'export function request(){return fetch("/api/items")}\n')
        runs = {'Rust': self.reference, 'Blood': self.engine}
        reports = {name: {} for name in runs}
        generations = {}
        snapshots = {}
        artifacts = {}
        for phase in ('cold', 'warm', 'snapshot'):
            for name in (reversed(runs) if phase == 'warm' else runs):
                binary = runs[name]
                env = dict(self.env, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.root / name))
                adapter = self.stage / ADAPTER
                if name == 'Rust':
                    env['CODECALLNAVIGATOR_RESOURCES'] = str(self.stage / 'Resources')
                if phase == 'snapshot':
                    request = self.request(dict(kind='snapshot'), generations[name])
                    rows, costs = measure(binary, 'query', request, self.root, env)
                    response, = rows
                    self.assertIsNone(response['error'])
                    self.assertEqual(response['generation'], generations[name])
                    self.assertFalse(self.launches.exists())
                    snapshots[name] = response['result']
                else:
                    request = dict(self.base, expected_generation=generations[name]) if phase == 'warm' else self.base
                    rows, costs = measure(binary, 'serve-once', request, self.root, env)
                    self.workers_finished(adapter)
                    event = rows[-1]
                    self.assertEqual(event['event'], 'complete')
                    self.assertEqual(generations.setdefault(name, event['digest']), event['digest'])
                    saved = self.saved_bytes(binary, env)
                    self.assertEqual(artifacts.setdefault(name, saved), saved)
                    counters = event['metrics']['counters']
                    cache = {key: counters.get('inference.cache_' + key, 0)
                             for key in ('hits', 'misses', 'rejected')}
                    self.assertEqual(cache['rejected'], 0)
                    self.assertGreater(cache['misses' if phase == 'cold' else 'hits'], 0)
                    self.assertEqual(cache['hits' if phase == 'cold' else 'misses'], 0)
                    costs['cache'] = cache
                self.assertGreater(costs['maxrss_bytes'], 0)
                reports[name][phase] = costs
        identical = {key: data == artifacts['Blood'][key] for key, data in artifacts['Rust'].items()}
        print('Blood CLI qualification ' + json.dumps(dict(
            measurements=reports, identical_bytes=identical,
            identical_generations=generations['Rust'] == generations['Blood'])), flush=True)
        for phase in ('cold', 'warm'):
            self.assertEqual(reports['Rust'][phase]['cache'], reports['Blood'][phase]['cache'])
        self.assertEqual(snapshots['Rust'], snapshots['Blood'])
        self.assertTrue(snapshots['Blood']['edges'])
        # A different compressed representation may still be interoperable.
        # Read both saved generations with the opposite implementation.
        for name, reader in [('Rust', self.engine), ('Blood', self.reference)]:
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(self.root / name)
            if reader == self.reference:
                self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.stage / 'Resources')
            response = self.once(reader, self.request(dict(kind='snapshot'), generations[name]))
            self.assertIsNone(response['error'])
            self.assertEqual(response['result'], snapshots[name])
