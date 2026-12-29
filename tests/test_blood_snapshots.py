"""Only real Git, compiler and catalog processes exercise snapshot isolation."""

import fcntl
import json
import os
from pathlib import Path
import subprocess
import unittest

from test_blood_analysis import AnalysisFixture, wire
from test_blood_analysis_lifecycle import EventStream


class SnapshotFixture(AnalysisFixture):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(Path(__file__).resolve().parents[1])
        # A verification runner launched from a Git hook may export its own
        # index path. Fixture commands may only touch this temporary repository.
        for key in list(self.env):
            if key.startswith('GIT_'):
                self.env.pop(key)
        self.git('init', '-q')
        self.git('config', 'user.email', 'snapshot@example.invalid')
        self.git('config', 'user.name', 'Snapshot acceptance')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', '/dev/null')
        self.alternate = self.project / 'tsconfig.alt.json'
        self.alternate.write_bytes(self.config.read_bytes())
        (self.project / 'tsconfig.link.json').symlink_to(self.config.name)
        self.git('add', 'main.ts', 'tsconfig.json', 'tsconfig.alt.json', 'tsconfig.link.json')
        self.git('commit', '-qm', 'Project')
        self.commit = self.git('rev-parse', 'HEAD')
        self.git('tag', '-a', 'release', '-m', 'Packed annotation')
        self.git('pack-refs', '--all')
        self.git('repack', '-ad')

    def git(self, *args):
        return subprocess.check_output(['git', '-C', self.project, *args], env=self.env,
                                       text=True, timeout=30).strip()

    def status(self, project, revision):
        values = []
        for binary in (self.reference, self.engine):
            data = subprocess.check_output([binary, 'snapshot-status', '--project', project,
                                            '--revision', revision], cwd=self.root, env=self.env, timeout=30)
            values.append(json.loads(data))
        self.assertEqual(*values)
        request = dict(self.request(dict(kind='snapshot_status', revision=revision)), project=str(project))
        for binary in (self.reference, self.engine):
            reply = self.once(binary, request)
            self.assertEqual(reply, dict(version=2, generation=None, freshness=None, result=values[0], error=None))
        return values[0]

    def snapshot_request(self, **selection):
        return dict(version=2, command='prepare_snapshot', project=str(self.project),
                    revision='HEAD', **selection)

    def prepare_machine(self, binary, request, success):
        with subprocess.Popen([binary, 'serve-once'], cwd=self.root, env=self.env, bufsize=0,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
            try:
                stream = EventStream(proc)
                proc.stdin.write(wire(request))
                self.assertEqual(stream.read(), dict(event='hello', version=2))
                event = stream.read()
                while event['event'] == 'progress':
                    event = stream.read()
                stream.finish(0 if success else 2)
                self.assertEqual(event['event'], 'snapshot_prepared' if success else 'failed', event)
                return event
            finally:
                if proc.poll() is None:
                    proc.kill()


class BloodSnapshots(SnapshotFixture, unittest.TestCase):
    def test_packed_variants_linked_checkout_and_dirty_publication(self):
        # Shared catalog interoperability and checkout-specific working bindings
        # are invisible to tests of individual identity or selection functions.
        tag = self.status(self.project, 'release')
        self.assertEqual(tag['commit'], self.commit)
        self.assertEqual(tag['snapshots'], [])
        self.assertFalse(self.library.exists())
        linked = self.root / 'linked'
        self.git('worktree', 'add', '-q', '--detach', linked, self.commit)
        (linked / 'node_modules').symlink_to(self.project / 'node_modules')
        before = self.git('worktree', 'list', '--porcelain')
        original = self.source.read_text()
        self.source.write_text(original.replace('7', '8'))
        working = self.serve(self.base)[-1]
        self.assertEqual(working['retention']['status'], 'working_only')
        self.assertEqual(self.status(linked, 'HEAD'), tag)
        record = json.loads(subprocess.check_output(
            [self.engine, 'prepare-snapshot', '--project', self.project,
             '--revision', 'release', '--target', self.config.name],
            cwd=self.root, env=self.env, timeout=120))
        self.assertEqual(self.git('worktree', 'list', '--porcelain'), before)
        self.assertEqual(self.source.read_text(), original.replace('7', '8'))
        self.assertEqual(self.query()['generation'], working['digest'])
        self.assertEqual(self.status(linked, self.commit)['snapshots'], [record])
        self.assertEqual(record['identity']['commit'], self.commit)
        self.assertNotEqual(record['digest'], working['digest'])

        exact = dict(path='./tsconfig.alt.json', language='typescript', kind='typescript')
        request = self.snapshot_request(exact_targets=[exact, exact])
        second = self.prepare_machine(self.engine, request, True)['snapshot']
        self.assertNotEqual(second['id'], record['id'])
        variants = self.status(self.project, 'HEAD')['snapshots']
        self.assertCountEqual(variants, [record, second])
        selected = {json.loads(row['identity']['selection'])['analyzers'][0]['path'] for row in variants}
        self.assertEqual(selected, {'@repo/tsconfig.json', '@repo/tsconfig.alt.json'})
        self.assertEqual(self.git('worktree', 'list', '--porcelain'), before)

        # A detached linked checkout shares history, but its working generation
        # and clean attribution must never replace the dirty checkout's graph.
        linked_target = dict(self.target, path=str(linked / self.config.name))
        published = self.serve(dict(self.base, project=str(linked), targets=[linked_target]))[-1]
        retention = published['retention']
        self.assertEqual(retention['status'], 'verified', retention)
        self.assertEqual(retention['commit'], self.commit)
        retained = self.status(linked, 'HEAD')['snapshots']
        self.assertIn((retention['snapshot'], published['digest']), [(r['id'], r['digest']) for r in retained])
        self.assertEqual(self.query()['generation'], working['digest'])

    def test_missing_and_redirected_targets_are_isolated(self):
        # Rejection after worktree registration must clean up *only* the owned
        # checkout. Invalid requests must never start discovery as a fallback.
        before = self.git('worktree', 'list', '--porcelain')
        for ref in ('missing-ref', '-q', 'HEAD:main.ts'):
            reply = self.compare(dict(kind='snapshot_status', revision=ref))
            self.assertEqual(reply['error']['code'], 'snapshot_unavailable')
        target = dict(kind='typescript', language='typescript', path='tsconfig.json')
        for selection, detail in [
            (dict(exact_targets=[]), 'at least one exact'),
            (dict(targets=['.'], exact_targets=[target]), 'Cannot combine'),
            (dict(targets=['../outside']), 'project-relative'),
            (dict(exact_targets=[dict(target, path='missing.json')]), 'Target path is unavailable'),
            (dict(exact_targets=[dict(target, path='tsconfig.link.json')]), 'Target path is redirected'),
        ]:
            with self.subTest(selection=selection):
                for binary in (self.reference, self.engine):
                    event = self.prepare_machine(binary, self.snapshot_request(**selection), False)
                    self.assertIn(detail, event['message'])
                    self.assertEqual(self.git('worktree', 'list', '--porcelain'), before)
        self.assertFalse(list(self.root.glob('ccnavigator-snapshot-*')))
        self.assertEqual(self.status(self.project, 'HEAD')['snapshots'], [])
        self.assertEqual(self.query()['error']['code'], 'graph_missing')

    def test_preparation_lease_allows_readers_and_cancellation_removes_checkout(self):
        # Hold the Rust lease across the Blood attempt, so scheduling cannot
        # accidentally hide different lock keys or exclusive catalog locking.
        before = self.git('worktree', 'list', '--porcelain')
        target = dict(kind='typescript', language='typescript', path=self.config.name)
        request = self.snapshot_request(exact_targets=[target])
        record = self.prepare_machine(self.reference, request, True)['snapshot']
        saved = self.status(self.project, 'HEAD')
        self.assertEqual(saved['snapshots'], [record])
        lock, = (Path(saved['cache_path']) / 'preparation').glob('*.lock')
        with lock.open('rb') as guard, subprocess.Popen(
            [self.engine, 'serve-once'], cwd=self.root, env=self.env, bufsize=0,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        ) as proc:
            try:
                fcntl.flock(guard, fcntl.LOCK_EX | fcntl.LOCK_NB)
                stream = EventStream(proc)
                proc.stdin.write(wire(request))
                self.assertEqual(stream.read()['event'], 'hello')
                waiting = stream.read()
                self.assertIn('Waiting for snapshot preparation', waiting['message'])
                self.assertEqual(self.status(self.project, 'release'), saved)
                fcntl.flock(guard, fcntl.LOCK_UN)
                while True:
                    event = stream.read()
                    self.assertEqual(event['event'], 'progress', event)
                    if 'Preparing analysis inputs' in event['message']:
                        break
                proc.stdin.write(wire(dict(command='cancel', version=2)))
                event = stream.read()
                while event['event'] == 'progress':
                    event = stream.read()
                self.assertEqual((event['event'], event['code']), ('failed', 'cancelled'), event)
                stream.finish(2)
            finally:
                if proc.poll() is None:
                    proc.kill()
        self.assertEqual(self.git('worktree', 'list', '--porcelain'), before)
        self.assertFalse(list(self.root.glob('ccnavigator-snapshot-*')))
        self.assertEqual(self.status(self.project, 'HEAD'), saved)
        self.assertEqual(self.query()['error']['code'], 'graph_missing')

    def test_detached_cargo_requires_committed_lock(self):
        # A local, untracked lock must never satisfy Cargo in a detached tree.
        worker = Path(os.environ['CODECALLNAVIGATOR_TEST_RUST_WORKER'])
        staged = Path(os.environ['TMPDIR']) / 'probe-workspace' / worker.name
        self.env.update(CODECALLNAVIGATOR_RUST_WORKER=str(staged.resolve(strict=True)),
                        CARGO_NET_OFFLINE='true')
        for key in ('CARGO_TARGET_DIR', 'CARGO_BUILD_BUILD_DIR'):
            self.env.pop(key, None)
        (self.project / 'Cargo.toml').write_text(
            '[package]\nname = "history"\nversion = "0.1.0"\nedition = "2024"\n')
        (self.project / 'src').mkdir()
        (self.project / 'src/main.rs').write_text('fn leaf() {}\nfn main() { leaf(); }\n')
        self.git('add', 'Cargo.toml', 'src/main.rs')
        self.git('commit', '-qm', 'Manifest only')
        subprocess.run(['cargo', 'generate-lockfile', '--offline'], cwd=self.project,
                       env=self.env, check=True, timeout=60)
        lock = self.project / 'Cargo.lock'
        contents = lock.read_bytes()
        request = self.snapshot_request(exact_targets=[dict(kind='cargo', language='rust', path='Cargo.toml')])
        before = self.git('worktree', 'list', '--porcelain')
        for binary in (self.reference, self.engine):
            failure = self.prepare_machine(binary, request, False)
            self.assertIn('lock', failure['message'].lower(), failure)
            self.assertEqual(lock.read_bytes(), contents)
            self.assertEqual(self.git('worktree', 'list', '--porcelain'), before)
        self.assertEqual(self.status(self.project, 'HEAD')['snapshots'], [])
        self.git('add', 'Cargo.lock')
        self.git('commit', '-qm', 'Lock dependencies')
        before = self.git('worktree', 'list', '--porcelain')
        for binary in (self.engine, self.reference):
            record = self.prepare_machine(binary, request, True)['snapshot']
            self.assertIn(record, self.status(self.project, 'HEAD')['snapshots'])
            self.assertEqual(self.git('worktree', 'list', '--porcelain'), before)
        self.assertEqual(self.query()['error']['code'], 'graph_missing')
