"""Only a separately linked client can prove public desktop access and child shutdown without a toolkit."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
import json
import shutil
import sqlite3
import subprocess
import threading
import time
import unittest

from test_blood_analysis import AnalysisFixture
from verification.blood_linkage import inspect_binary


def process_tree(pid, done):
    # CLI workers start their own process groups. Sample parent relationships
    # instead of assuming they share the consumer's session or process group.
    observed = set()
    while not done.is_set():
        rows = subprocess.check_output(['/bin/ps', '-A', '-o', 'pid=,ppid='], timeout=5)
        children = {}
        for row in rows.splitlines():
            child, parent = map(int, row.split())
            children.setdefault(parent, []).append(child)
        pending = [pid]
        while pending:
            family = children.get(pending.pop(), ())
            observed.update(family)
            pending.extend(family)
        done.wait(0.01)
    return observed


def still_running(observed):
    # Allow for a brief OS reaping delay. Never signal a sampled PID.
    deadline = time.monotonic() + 5
    while True:
        live = subprocess.check_output(['/bin/ps', '-A', '-o', 'pid='], timeout=5)
        remaining = observed.intersection(map(int, live.split()))
        if not remaining or time.monotonic() >= deadline:
            return remaining
        time.sleep(0.02)


class DesktopConsumer(AnalysisFixture, unittest.TestCase):
    def launch(self, args):
        done = threading.Event()
        with ThreadPoolExecutor(max_workers=1) as pool:
            start = time.monotonic_ns()
            with subprocess.Popen(args, env=self.env, cwd=self.root, stdin=subprocess.DEVNULL,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
                observations = pool.submit(process_tree, proc.pid, done)
                try:
                    output, err = proc.communicate(timeout=180)
                    elapsed = time.monotonic_ns() - start
                finally:
                    done.set()
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
        observed = observations.result()
        self.assertFalse(still_running(observed), 'Consumer left a descendant running')
        self.assertEqual(proc.returncode, 0, (output[:1000], err[:1000]))
        self.assertTrue(observed, 'No CLI descendant observed during navigation')
        line, = output.splitlines()
        report = json.loads(line)
        self.assertIs(report['switched'], True)
        repeats = report['repeat_ns']
        self.assertEqual(len(repeats), 3)
        for sample in [report['first_ns'], *repeats]:
            self.assertIs(type(sample), int)
            self.assertGreater(sample, 0)
            self.assertLessEqual(sample, elapsed)
        print('BLOOD_DESKTOP_CONSUMER ' + json.dumps(dict(
            launch_to_exit_ns=elapsed, first_ns=report['first_ns'], repeat_ns=repeats,
            observed_descendants=len(observed)), sort_keys=True), flush=True)

    def test_external_consumer_navigation_and_shutdown(self):
        self.use_packaged_engine()
        consumer = self.probe.with_name('desktop-consumer')
        inspect_binary(consumer)
        other = self.root / 'second workspace'
        shutil.copytree(self.project, other, symlinks=True)
        (other / self.source.name).write_text('function other(): number { return 73; }\n'
                                            'export function start(): number { return other(); }\n')
        target = dict(self.target, path=str(other / self.config.name))
        first = self.serve(self.base)[-1]['digest']
        second = self.serve(dict(self.base, project=str(other), targets=[target]))[-1]['digest']
        self.assertNotEqual(first, second)
        snapshot = self.once(self.engine, self.request(dict(kind='snapshot'), first))
        self.assertIsNone(snapshot['error'])
        symbol, = (node['id'] for node in snapshot['result']['nodes'] if node['label'] == 'run')

        path = self.root / 'desktop data' / 'ccn-blood-v1.sqlite3'
        path.parent.mkdir()
        self.launch([consumer, self.engine, path, self.project, other, symbol])
        self.assertTrue(path.is_file())
        with closing(sqlite3.connect(path.as_uri() + '?mode=ro', uri=True)) as db:
            self.assertEqual(db.execute('PRAGMA quick_check').fetchall(), [('ok',)])
            (saved,), = db.execute('SELECT session FROM workspace').fetchall()
            context = json.loads(saved)['graph_context']
            self.assertEqual((context['project'], context['generation']), (str(self.project), first))
        for project, expected in ((self.project, first), (other, second)):
            request = dict(self.request(dict(kind='status')), project=str(project))
            reply = self.once(self.engine, request)
            self.assertIsNone(reply['error'])
            self.assertEqual(reply['generation'], expected)
