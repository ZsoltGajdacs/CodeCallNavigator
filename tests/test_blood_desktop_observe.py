"""Only live CLI streams and a real compiler prove consent across reconnects and edits."""
from contextlib import contextmanager
import os
import signal
import subprocess
import time
import unittest

from test_blood_analysis import AnalysisFixture
from test_blood_analysis_lifecycle import EventStream


class DesktopObserve(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.engine.parents[1] / 'Resources')
        self.desktop = self.probe.with_name('desktop-probe')

    def edit(self, value):
        replacement = self.root / 'incoming.ts'
        # Two revisions keep the same method identity. The next publication
        # inlines its implementation, removing the selected symbol entirely.
        statement = f'export function run(): number {{ return {value}; }}\n'
        if value in (1, 2):
            statement = (f'function leaf(): number {{ return {value}; }}\n'
                         'export function run(): number { return leaf(); }\n')
        replacement.write_text(statement)
        replacement.replace(self.source)

    def projects(self):
        for index, engine in enumerate([self.reference, self.engine]):
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(self.root / f'library-{index}')
            self.edit(1)
            yield engine

    @contextmanager
    def observer(self, engine, mode):
        with subprocess.Popen([self.desktop, 'observe', engine, self.project, mode],
                              env=self.env, cwd=self.root, bufsize=0, stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE) as process:
            stream = EventStream(process)

            def command(key):
                if key:
                    process.stdin.write(key)
                stream.deadline = time.monotonic() + 75
                row = stream.read()
                self.assertNotIn('error', row)
                return row

            try:
                yield process, command
            finally:
                try:
                    output, err = process.communicate(timeout=20)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                    raise
            self.assertEqual((process.returncode, output, stream.pending), (0, b'', b''), err[-2000:])

    def test_passive_reconnect_and_pinned_reload(self):
        extra = self.project / 'extra'
        extra.mkdir()
        (extra / 'tsconfig.json').write_bytes(self.config.read_bytes())
        (extra / 'main.ts').write_text('export function added(): number { return 7; }\n')
        for engine in self.projects():
            original = self.serve(self.base)[-1]['digest']
            with self.subTest(engine=engine), self.observer(engine, 'passive') as (process, command):
                first = command(b'I')
                self.assertEqual((first['loaded'], first['observed']), (original, original))
                self.assertFalse(first['enabled'])
                self.assertFalse(first['selected'] or first['newer'])
                # Only the external SDK is unmapped. Rune hides that lone
                # condition without certifying a fully matched input scope.
                self.assertEqual(first['title'], 'Graph ready')
                self.assertFalse(first['validity'])
                self.assertFalse(first['copy'])
                # Force loss of just the passive observer belonging to this probe.
                processes = subprocess.check_output(
                    ['/bin/ps', '-Aww', '-o', 'pid=,ppid=,command='], timeout=5)
                observer, = [int(cols[0]) for row in processes.splitlines()
                             if len(cols := row.split(None, 2)) == 3 and int(cols[1]) == process.pid
                             and cols[2].rstrip().endswith(b' observe')]
                os.kill(observer, signal.SIGTERM)
                self.assertTrue(command(b'X')['can_retry'])
                self.assertEqual(command(b'R')['observed'], original)
                focused = command(b'G')
                snapshot = self.once(engine, self.request(dict(kind='snapshot'), original))
                self.assertIsNone(snapshot['error'])
                leaf, = (n['id'] for n in snapshot['result']['nodes'] if n['label'] == 'leaf')
                nav = focused['navigation']
                self.assertEqual((nav['focus'], nav['selected'], nav['focus_target']),
                                 (leaf, leaf, {'Method': leaf}))
                self.assertTrue(focused['focused'])
                self.assertAlmostEqual(nav['camera']['zoom'], 1.5)
                self.edit(2)
                stale = command(b'S')
                self.assertFalse(stale['enabled'])
                self.assertEqual(stale['title'], 'Graph out of date')
                self.assertIn('Source files changed', stale['validity'])
                self.assertIn('main.ts', stale['copy'])
                self.assertIn(f"verify --project '{self.project}'", stale['copy'])
                self.assertEqual(self.query()['generation'], original)
                changed = self.serve(self.base)[-1]['digest']
                self.assertNotEqual(changed, original)
                notice = command(b'N')
                self.assertEqual((notice['observed'], notice['loaded']), (changed, original))
                self.assertEqual(notice['title'], 'New graph available')
                self.assertIn('A newer saved graph is available', notice['validity'])
                self.assertTrue(notice['newer'])
                reloaded = command(b'L')
                self.assertEqual(reloaded['loaded'], changed)
                self.assertTrue(reloaded['focused'])
                self.assertEqual(reloaded['navigation'], nav)
                self.check_saved_consent(command, changed, nav['camera'])

    def check_saved_consent(self, command, generation, camera):
        # A saved observer watches its recorded inputs. The desktop must
        # retire it before a newly selected build can acquire authorization.
        watching = command(b'W')
        self.assertTrue(watching['enabled'])
        self.assertFalse(watching['selected'] or watching['newer'])
        self.assertEqual((watching['loaded'], watching['runs']), (generation, 0))
        self.edit(3)
        published = command(b'P')
        self.assertTrue(published['enabled'] and published['metrics'])
        self.assertNotEqual(published['loaded'], generation)
        self.assertEqual(published['loaded'], self.query()['generation'])
        self.assertFalse(published['focused'])
        for key in ('focus', 'focus_target', 'selected'):
            self.assertIsNone(published['navigation'][key])
        self.assertEqual(published['navigation']['camera'], camera)
        changed = command(b'T')
        self.assertFalse(changed['enabled'] or changed['can_cancel'])
        self.assertTrue(changed['selected'])
        self.edit(4)
        stale = command(b'S')
        self.assertFalse(stale['enabled'])
        self.assertEqual(stale['runs'], 0)
        self.assertEqual(stale['loaded'], published['loaded'])
        self.assertEqual(self.query()['generation'], published['loaded'])
        # The second opt-in binds both targets, which a full graph read proves.
        combined = command(b'E')
        self.assertTrue(combined['enabled'] and combined['metrics'])
        self.assertNotEqual(combined['loaded'], published['loaded'])
        snapshot = self.once(self.reference, self.request(dict(kind='snapshot'), combined['loaded']))
        self.assertIsNone(snapshot['error'])
        self.assertTrue({'run', 'added'} <= {node['label'] for node in snapshot['result']['nodes']})
        self.assertFalse(command(b'D')['enabled'])

    def test_opt_in_cancel_failure_recovery_and_disable(self):
        for engine in self.projects():
            with self.subTest(engine=engine), self.observer(engine, 'selected') as (_, command):
                initial = command(b'I')
                self.assertFalse(initial['enabled'])
                self.assertTrue(initial['selected'])
                self.assertEqual(self.query()['error']['code'], 'graph_missing')
                # Queue cancellation before the first full compiler pass can complete.
                self.assertTrue(command(b'AC')['can_cancel'])
                cancelled = command(None)
                self.assertTrue(cancelled['enabled'])
                self.assertEqual(cancelled['code'], 'user_cancelled')
                self.assertEqual(self.query()['error']['code'], 'graph_missing')
                self.edit(2)
                publication = command(b'P')
                original = self.query(executable=self.reference)['generation']
                self.assertEqual(publication['loaded'], original)
                self.assertTrue(publication['metrics'])
                self.edit('"invalid"')
                failure = command(b'F')
                self.assertTrue(failure['code'] and failure['message'])
                self.assertTrue(failure['compiler'])
                self.assertEqual(failure['loaded'], original)
                self.assertEqual(self.query()['generation'], original)
                self.edit(3)
                recovered = command(b'P')
                self.assertGreater(recovered['runs'], publication['runs'])
                self.assertNotEqual(recovered['loaded'], original)
                self.assertFalse(command(b'D')['enabled'])
                self.edit(4)
                self.assertEqual(command(b'S')['loaded'], recovered['loaded'])
                self.assertEqual(self.query()['generation'], recovered['loaded'])
