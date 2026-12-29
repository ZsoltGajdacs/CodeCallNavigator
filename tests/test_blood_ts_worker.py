"""Worker reuse, compiler replacement and unexpected death need an actual Node process."""
import os
from pathlib import Path
import shlex
import shutil
import signal
import subprocess
import time
import unittest

from test_blood_analysis import AnalysisFixture
from test_blood_analysis_lifecycle import EventStream


class TypeScriptWorker(AnalysisFixture, unittest.TestCase):
    def test_worker_epochs(self):
        node = shutil.which('node')
        launches = self.root / 'launches'
        wrapper = self.root / 'node'
        wrapper.write_text('#!/bin/sh\n' + f'echo "$$" >> {shlex.quote(str(launches))}\n'
                           + f'exec {shlex.quote(node)} "$@"\n')
        wrapper.chmod(0o755)
        env = dict(self.env, CCN_TS_SESSION_CONFIG=str(self.config),
                   PATH=str(self.root) + os.pathsep + self.env['PATH'])
        with subprocess.Popen([self.probe], cwd=self.root, env=env, stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0) as process:
            stream = EventStream(process)
            stream.deadline = time.monotonic() + 180

            def step(command):
                process.stdin.write(command.encode() + b'\n')
                return stream.read()

            def pids():
                return [int(pid) for pid in launches.read_text().splitlines()]

            try:
                self.assertEqual(step('prepare'), {'prepared': True})
                first, = pids()
                self.assertIn('leaf', step('analyze')['names'])
                self.assertEqual(step('verify'), {'verified': True})
                source = self.source.read_text()
                self.source.write_text(source.replace('return 7', 'return "wrong"'))
                self.assertEqual(step('verify')['code'], 'inputs_changed')
                failure = step('prepare')
                self.assertEqual(failure['details']['origin'], 'project_typescript')
                self.source.write_text(source.replace('leaf', 'fresh'))
                self.assertEqual(step('prepare'), {'prepared': True})
                names = step('analyze')['names']
                self.assertIn('fresh', names)
                self.assertNotIn('leaf', names)
                self.assertEqual(pids(), [first])

                older = Path(os.environ.get('CODECALLNAVIGATOR_TS59_NODE_MODULES',
                             Path(__file__).resolve().parents[1] / 'target/verification/sdks/ts59/node_modules'))
                compiler = self.project / 'node_modules/typescript'
                replacement = (older / 'typescript').resolve()
                if replacement == compiler.resolve():
                    replacement = Path(shutil.copytree(replacement, self.root / 'second-compiler'))
                compiler.unlink()
                compiler.symlink_to(replacement, target_is_directory=True)
                self.assertEqual(step('prepare'), {'prepared': True})
                self.assertIn('fresh', step('analyze')['names'])
                previous, second = pids()
                self.assertNotEqual(second, previous)
                # The wrapper execs Node in place. Its PID stays owned by the
                # probe until the next exchange observes and reaps this exit.
                os.kill(second, signal.SIGKILL)
                self.assertEqual(step('verify')['details']['origin'], 'analysis_engine')
                self.assertEqual(step('prepare'), {'prepared': True})
                self.assertIn('fresh', step('analyze')['names'])
                self.assertEqual(len(pids()), 3)
                stream.finish(0)
            finally:
                if process.poll() is None:
                    process.stdin.close()
                    process.wait(timeout=30)
        self.assertFalse(list(self.root.glob('ccn-ts-*')))
