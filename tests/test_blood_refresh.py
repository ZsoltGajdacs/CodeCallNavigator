"""Only a real observer, compiler and catalog can prove live refresh and last-good retention."""
from contextlib import contextmanager
import fcntl
import os
from pathlib import Path
import signal
import subprocess
import sys
import time
import unittest

from test_blood_analysis import AnalysisFixture, wire
from test_blood_analysis_lifecycle import EventStream


def cpu_rss(pid):
    # The passive observer owns no compiler. Sample its process directly.
    if sys.platform.startswith('linux'):
        stat = Path(f'/proc/{pid}/stat').read_text().rsplit(')', 1)[1].split()
        return ((int(stat[11]) + int(stat[12])) / os.sysconf('SC_CLK_TCK'),
                int(stat[21]) * os.sysconf('SC_PAGE_SIZE') // 1024)
    duration, rss = subprocess.check_output(
        ['ps', '-p', str(pid), '-o', 'time=,rss='], text=True, timeout=5).split()
    return sum(float(v) * 60 ** i for i, v in enumerate(reversed(duration.split(':')))), int(rss)


class Monitor(EventStream):
    def __init__(self, process):
        super().__init__(process)
        self.sequence = 0

    def until(self, state):
        self.deadline = time.monotonic() + 60
        while True:
            event = self.read()
            if event['version'] != 1 or event['sequence'] <= self.sequence:
                raise AssertionError(event)
            self.sequence = event['sequence']
            kind = event['kind']
            if kind == state and kind != 'failed':
                return event
            if kind == 'activity':
                activity = event['activity']
                if activity['state'] == state:
                    return activity
                if activity['state'] in ('failed', 'unavailable', 'cancelled'):
                    raise AssertionError(activity)
            if kind == 'failed' or time.monotonic() >= self.deadline:
                raise AssertionError((state, event))


class Refresh(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(Path(__file__).resolve().parents[1])

    def unchanged(self, report):
        # The fixture symlinks its SDK outside the only mapped root. Poll
        # recorded project bytes without certifying the external compiler.
        self.assertEqual(report['input_status'], 'unverifiable')
        self.assertEqual([item['code'] for item in report['reasons']], ['unmapped_input'])

    @contextmanager
    def monitor(self, binary, request, *args):
        with subprocess.Popen([binary, *args], env=self.env, cwd=self.root, bufsize=0,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
            try:
                if request:
                    p.stdin.write(wire(request))
                yield Monitor(p)
            finally:
                if args[0] == 'watch' and p.poll() is None:
                    p.send_signal(signal.SIGTERM)
                try:
                    _, err = p.communicate(timeout=20)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait()
                    raise
                if p.returncode and sys.exc_info()[0] is None:
                    raise AssertionError((p.returncode, err[-2000:]))

    def selection(self):
        return dict(version=1, project=str(self.project), targets=[self.target], roots=[], infer_linked_roots=False)

    def update(self, n):
        saved = self.source.stat()
        sibling = self.root / 'incoming.ts'
        sibling.write_text(f'export function run(): number {{ return {n}; }}\n')
        os.utime(sibling, ns=(saved.st_atime_ns, saved.st_mtime_ns))
        sibling.replace(self.source)

    def test_idle_and_detection(self):
        # Heartbeat establishes an idle interval spanning multiple real polls.
        # Timings describe this fixture and machine, never a pass/fail budget.
        self.update(1)
        self.serve(self.base)
        request = self.request(dict(kind='freshness', observation_version=1))
        for name, binary in [('Rust', self.reference), ('Blood', self.engine)]:
            started = time.monotonic()
            with self.monitor(binary, request, 'observe') as stream:
                initial = stream.until('initial')['observation']
                cold = time.monotonic() - started
                self.unchanged(initial)
                before, _ = cpu_rss(stream.process.pid)
                idle_start = time.monotonic()
                heartbeat = stream.until('heartbeat')['observation']
                after, rss = cpu_rss(stream.process.pid)
                idle = time.monotonic() - idle_start
                self.assertEqual(heartbeat['input_revision'], initial['input_revision'])
                self.update(2)
                started = time.monotonic()
                changed = stream.until('change')['observation']
                warm = time.monotonic() - started
                self.assertEqual(changed['input_status'], 'stale')
                self.assertNotEqual(initial['input_revision'], changed['input_revision'])
                print(f'REFRESH {name} initial_ms={cold*1000:.2f} edit_detection_ms={warm*1000:.2f} '
                      f'idle_seconds={idle:.2f} cpu_ms={(after-before)*1000:.1f} rss_kib={rss}', flush=True)
                self.update(1)
                self.unchanged(stream.until('change')['observation'])

    def test_saved_opt_in(self):
        request = self.request(dict(kind='freshness', observation_version=1))
        for name, binary in [('Rust', self.reference), ('Blood', self.engine)]:
            self.update(1)
            generation = self.serve(self.base)[-1]['digest']
            with self.monitor(binary, request, 'observe', '--auto-refresh') as stream:
                self.assertEqual(stream.until('initial')['observation']['generation'], generation)
                self.assertEqual(stream.until('watching')['runs_started'], 0)
                for n in (2, 3, 4):
                    self.update(n)
                started = time.monotonic()
                published = stream.until('published')
                elapsed = time.monotonic() - started
                self.assertEqual(published['runs_started'], 1)
                self.assertNotEqual(published['generation'], generation)
                self.assertEqual(self.query()['generation'], published['generation'])
                self.unchanged(self.query()['freshness'])
                print(f'REFRESH {name} edit_to_ready_ms={elapsed*1000:.2f}', flush=True)
                self.source.write_text('export const invalid: number = "broken"')
                failed = stream.until('failed')
                self.assertEqual(failed['runs_started'], 2)
                self.assertEqual(self.query()['generation'], published['generation'])
                self.update(5)
                ready = stream.until('published')
                self.assertEqual(ready['runs_started'], 3)
                self.assertEqual(ready['metrics']['counters'].get('worker_processes', 0), 0)
                self.assertEqual(self.query()['generation'], ready['generation'])

    def test_initial_session_and_watch(self):
        # Explicit opt-in before a graph exists exercises a different binding
        # from a saved-graph monitor. Cancellation must leave the session live.
        with self.monitor(self.engine, dict(version=1, session=self.selection()), 'observe', '--auto-refresh') as stream:
            stream.until('running')
            stream.process.stdin.write(wire(dict(version=1, command='cancel_refresh')))
            self.assertEqual(stream.until('cancelled')['reason'], 'user_cancelled')
            self.update(6)
            first = stream.until('initial')['observation']
            result = stream.until('published')
            self.assertEqual(result['runs_started'], 2)
            self.assertEqual(first['generation'], result['generation'])
        with self.monitor(self.engine, None, 'watch', '--project', str(self.project), str(self.config)) as stream:
            first = stream.until('published')
            self.update(7)
            second = stream.until('published')
            self.assertNotEqual(second['generation'], first['generation'])
            self.assertEqual(second['runs_started'], 2)
        self.assertFalse(list(self.root.glob('ccn-ts-*')))

    def test_waiting_coordinator_detaches(self):
        # A latched cancellation cannot mask EOF during a contended lease.
        generation = self.serve(self.base)[-1]['digest']
        state, = (self.library / 'state').iterdir()
        with (state / 'refresh.lock').open('ab') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            with self.monitor(self.engine, self.selection(), 'analysis-session') as stream:
                self.assertEqual(stream.until('unavailable')['error']['code'], 'coordinator_busy')
                stream.process.stdin.write(wire(dict(version=1, command='cancel_refresh')))
                stream.process.stdin.close()
                self.assertEqual(stream.process.wait(timeout=5), 0)
                stream.process.stdin = None
        self.assertEqual(self.query()['generation'], generation)
