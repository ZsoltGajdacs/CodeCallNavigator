"""A real TS compiler, Graphviz and two projects in an isolated graph library.

Pure job transitions cannot show a worker outliving its compiler descendants,
or a cancelled session racing with publication from another desktop lane.
"""
import json
import os
import shutil
import subprocess
import time
import unittest

from test_blood_analysis import AnalysisFixture


def is_node(pid, name):
    if name in (b'node', b'nodejs'):
        return True
    # Linux comm can be the thread name (MainThread) on newer Node builds.
    # Check only descendants and tolerate a process exiting between samples.
    if name != b'MainThread':
        return False
    try:
        return os.path.basename(os.readlink(f'/proc/{pid}/exe')) in ('node', 'nodejs')
    except OSError:
        return False


def compiler_family(probe):
    # Walk PPIDs across process groups. Restrict assertions to descendants
    # actually observed under this invocation of the desktop probe.
    rows = subprocess.check_output(['/bin/ps', '-A', '-o', 'pid=,ppid=,comm='], timeout=5)
    children = {}
    for row in rows.splitlines():
        fields = row.split(None, 2)
        if len(fields) == 3:
            pid, parent, command = fields
            children.setdefault(int(parent), []).append((int(pid), command.rsplit(b'/', 1)[-1]))
    family = {}
    stack = [probe.pid]
    while stack:
        for pid, command in children.get(stack.pop(), []):
            if pid not in family:
                family[pid] = command
                stack.append(pid)
    return family if any(is_node(pid, name) for pid, name in family.items()) else None


class DesktopJobs(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.engine.parents[1] / 'Resources')
        self.desktop = self.probe.with_name('desktop-probe')
        self.second = self.root / 'second workspace'

    def seed(self, project):
        target = dict(self.target, path=str(project / self.config.name))
        request = dict(self.base, project=str(project), targets=[target])
        blood = self.engine
        try:
            self.engine = self.reference
            return self.serve(request)[-1]['digest']
        finally:
            self.engine = blood

    def command(self, case, engine):
        return [self.desktop, 'jobs', case, engine, self.project, self.second]

    def test_project_swaps_and_concurrent_refresh(self):
        shutil.copytree(self.project, self.second, symlinks=True)
        (self.second / self.source.name).write_text('export function other() { return 73; }\n')
        second = self.seed(self.second)
        previous = self.seed(self.project)
        for engine, value in ((self.reference, 19), (self.engine, 23)):
            with self.subTest(engine=engine.name):
                self.source.write_text(f'function leaf(): number {{ return {value}; }}\n'
                                       'export function run(): number { return leaf(); }\n')
                result = subprocess.run(self.command('swap', engine), env=self.env, cwd=self.root,
                                        stdin=subprocess.DEVNULL, capture_output=True, timeout=180)
                self.assertEqual(result.returncode, 0, (result.stderr[:1000], result.stdout[:1000]))
                report = json.loads(result.stdout)
                self.assertEqual(report['initial'], previous)
                self.assertEqual(report['second'], second)
                self.assertNotEqual(report['generation'], previous)
                saved = self.query('snapshot', executable=self.reference)
                self.assertIsNone(saved['error'])
                self.assertEqual(saved['generation'], report['generation'])
                self.assertEqual({node['label'] for node in saved['result']['nodes']},
                                 {'run', 'leaf', '<module:main.ts>'})
                previous = report['generation']

    def test_shutdown_cancels_active_workers(self):
        generation = self.seed(self.project)
        self.source.write_text(self.source.read_text().replace('return 7', 'return 51'))
        for engine in (self.reference, self.engine):
            with self.subTest(engine=engine.name), subprocess.Popen(
                self.command('shutdown', engine), env=self.env, cwd=self.root,
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            ) as probe:
                try:
                    deadline = time.monotonic() + 60
                    family = None
                    while probe.poll() is None and time.monotonic() < deadline:
                        family = compiler_family(probe)
                        if family:
                            break
                        time.sleep(0.01)
                    # Only allow shutdown after observing a real Node child.
                    out, err = probe.communicate(input=b'Q', timeout=30)
                    self.assertTrue(family, (out[:1000], err[:1000]))
                    self.assertEqual(probe.returncode, 0, (err[:1000], out[:1000]))
                    self.assertEqual(json.loads(out), {'cancelled': True})
                finally:
                    if probe.poll() is None:
                        probe.kill()
                        probe.wait()
                self.assertFalse(self.remaining_children(family), 'Analysis descendants outlived desktop shutdown')
                self.assertEqual(self.query(executable=self.reference)['generation'], generation)

    def remaining_children(self, family):
        # A reparented child may still be awaiting OS reaping just after the
        # probe joined. Give it a bounded grace period, without sending signals.
        deadline = time.monotonic() + 5
        while True:
            live = set(map(int, subprocess.check_output(
                ['/bin/ps', '-A', '-o', 'pid='], timeout=5).split()))
            remaining = live.intersection(family)
            if not remaining or time.monotonic() >= deadline:
                return remaining
            time.sleep(0.02)
