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
        replacement.write_text(f'export function run(): number {{ return {value}; }}\n')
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
        for engine in self.projects():
            original = self.serve(self.base)[-1]['digest']
            with self.subTest(engine=engine), self.observer(engine, 'passive') as (process, command):
                first = command(b'I')
                self.assertEqual((first['loaded'], first['observed']), (original, original))
                self.assertFalse(first['enabled'])
                # Force loss of just the passive observer belonging to this probe.
                processes = subprocess.check_output(
                    ['/bin/ps', '-Aww', '-o', 'pid=,ppid=,command='], timeout=5)
                observer, = [int(cols[0]) for row in processes.splitlines()
                             if len(cols := row.split(None, 2)) == 3 and int(cols[1]) == process.pid
                             and cols[2].rstrip().endswith(b' observe')]
                os.kill(observer, signal.SIGTERM)
                self.assertTrue(command(b'X')['can_retry'])
                self.assertEqual(command(b'R')['observed'], original)
                self.edit(2)
                stale = command(b'S')
                self.assertFalse(stale['enabled'])
                self.assertEqual(self.query()['generation'], original)
                changed = self.serve(self.base)[-1]['digest']
                self.assertNotEqual(changed, original)
                notice = command(b'N')
                self.assertEqual((notice['observed'], notice['loaded']), (changed, original))
                self.assertEqual(command(b'L')['loaded'], changed)

    def test_opt_in_cancel_failure_recovery_and_disable(self):
        for engine in self.projects():
            with self.subTest(engine=engine), self.observer(engine, 'selected') as (_, command):
                self.assertFalse(command(b'I')['enabled'])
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
