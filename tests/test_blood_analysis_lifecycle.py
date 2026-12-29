"""A live compiler, lease contention and in-flight filesystem edits require real processes."""
import fcntl
import json
import os
import select
import subprocess
import time
import unittest

from test_blood_analysis import AnalysisFixture, wire


class EventStream:
    """One deadline covers the attempt, including a stalled partial frame."""

    def __init__(self, process):
        self.process = process
        self.pending = bytearray()
        self.deadline = time.monotonic() + 90

    def read(self):
        # Progress can arrive in the same pipe read as the previous event.
        while b'\n' not in self.pending:
            remaining = self.deadline - time.monotonic()
            stdout = self.process.stdout
            if remaining <= 0 or not select.select([stdout], [], [], remaining)[0]:
                raise TimeoutError('Timed out waiting for an analysis event')
            data = os.read(stdout.fileno(), 65536)
            if not data:
                raise AssertionError(f'Unexpected analysis EOF after {len(self.pending)} partial bytes')
            self.pending.extend(data)
        line, _, self.pending = self.pending.partition(b'\n')
        return json.loads(line)

    def finish(self, expected):
        tail, error = self.process.communicate(timeout=15)
        if self.pending or tail:
            raise AssertionError(f'Output after terminal event: {(self.pending + tail)[:500]!r}')
        if self.process.returncode != expected:
            raise AssertionError(f'Expected exit {expected}, got {self.process.returncode}: {error[:2000]!r}')


class AnalysisLifecycle(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()

    def test_lock_and_generation_precede_preparation(self):
        stale = dict(self.base, expected_generation='stale')
        self.assertEqual(self.serve(stale, 2)[-1]['code'], 'generation_changed')
        generation = self.serve(self.base)[-1]['digest']
        state, = (self.library / 'state').iterdir()
        self.config.write_text('{')
        with (state / 'graph.lock').open('rb') as guard:
            fcntl.flock(guard, fcntl.LOCK_EX | fcntl.LOCK_NB)
            events = self.serve(stale, 2)
            self.assertEqual(len(events), 2)
            self.assertEqual(events[-1]['code'], 'busy')
        events = self.serve(stale, 2)
        self.assertEqual(len(events), 2)
        self.assertEqual(events[-1]['code'], 'generation_changed')
        self.assertEqual(self.query()['generation'], generation)

    def test_edits_and_cancellation_during_build(self):
        generation = self.serve(self.base)[-1]['digest']
        original = self.source.read_text()
        for code in ('inputs_changed', 'cancelled'):
            with self.subTest(code=code), subprocess.Popen(
                [self.engine, 'serve-once'], cwd=self.root, env=self.env, bufsize=0,
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            ) as p:
                try:
                    stream = EventStream(p)
                    p.stdin.write(wire(dict(self.base, expected_generation=generation)))
                    self.assertEqual(stream.read(), dict(event='hello', version=2))
                    for message in ('Preparing analysis inputs…', 'Preparing TypeScript project tsconfig.json…', 'Extracting tsconfig.json'):
                        self.assertEqual(stream.read(), dict(event='progress', message=message))
                    if code == 'cancelled':
                        p.stdin.write(wire(dict(command='cancel', version=2)))
                    else:
                        self.source.write_text(original.replace('7', '9'))
                    terminal = stream.read()
                    self.assertEqual(terminal['event'], 'failed', terminal)
                    self.assertEqual(terminal['code'], code)
                    self.assertNotIn('target', terminal)
                    stream.finish(2)
                finally:
                    if p.poll() is None:
                        p.kill()
                    self.source.write_text(original)
                self.assertEqual(self.query()['generation'], generation)
                self.assertFalse(list(self.root.glob('ccn-ts-*')))
        self.assertEqual(self.serve(dict(self.base, expected_generation=generation))[-1]['digest'], generation)

    def session_attempt(self, request, cancel=False):
        with subprocess.Popen([self.engine, 'analysis-session'], cwd=self.root, env=self.env, bufsize=0,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
            try:
                stream = EventStream(p)
                p.stdin.write(wire(request))
                seq = 0
                progress = []
                while True:
                    event = stream.read()
                    seq += 1
                    self.assertEqual((event['version'], event['sequence'], event['kind']), (1, seq, 'activity'))
                    activity = event['activity']
                    if activity['state'] in ('watching', 'debouncing'):
                        self.assertEqual(activity['runs_started'], 0)
                        continue
                    self.assertEqual((activity['version'], activity['run'], activity['runs_started']), (1, 1, 1))
                    if activity['state'] != 'running':
                        break
                    if 'progress_message' not in activity:
                        continue
                    message = activity['progress_message']
                    progress.append(message)
                    # A split control must neither block preparation nor cancel
                    # the attempt until the complete command has arrived.
                    if cancel and message == 'Preparing TypeScript project tsconfig.json…':
                        p.stdin.write(b'{"command":"cancel_refresh",')
                    if cancel and message == 'Extracting tsconfig.json':
                        p.stdin.write(b'"version":1}\n')
                self.assertEqual(progress[:3], ['Preparing analysis inputs…', 'Preparing TypeScript project tsconfig.json…',
                                                'Extracting tsconfig.json'])
                if cancel:
                    self.assertEqual(len(progress), 3)
                stream.finish(0)
                return activity
            finally:
                if p.poll() is None:
                    p.kill()

    def test_session_first_attempt(self):
        request = dict(self.base, version=1, infer_linked_roots=False)
        del request['command'], request['failure_version']
        activity = self.session_attempt(request)
        self.assertEqual(activity['state'], 'published', activity)
        generation = self.query()['generation']
        self.assertEqual(activity['generation'], generation)
        self.assertTrue(activity['metrics']['complete'])

        # A changed source makes an accidental publication observable.
        self.source.write_text(self.source.read_text().replace('return 7', 'return 8'))
        activity = self.session_attempt(dict(request, expected_generation=generation), cancel=True)
        self.assertEqual((activity['state'], activity['reason']), ('cancelled', 'user_cancelled'))
        self.assertGreaterEqual(activity['analysis_milliseconds'], 0)
        self.assertNotIn('generation', activity)
        self.assertEqual(self.query()['generation'], generation)
        self.assertFalse(list(self.root.glob('ccn-ts-*')))
