"""Only the two real executables can prove ordered graph results and exit behavior."""
import os
from pathlib import Path
import subprocess
import unittest

from verification.blood_parity import Observation, compare


GRAPH = b"""3
1 0 2 possible
0 1 1 direct
1 2 3 direct
0 1 4 dispatch
0 0 1 direct
"""
RESULT = (b'0 1 0 2 possible\n', b'1 0 1 1 direct\n',
          b'3 0 1 4 dispatch\n', b'4 0 0 1 direct\n')


class MutationChecks(unittest.TestCase):
    def test_detects_certainty_loss_link_loss_order_and_exit_changes(self):
        original = Observation(0, b''.join(RESULT))
        mutations = [Observation(0, original.output.replace(b'possible', b'direct')),
                     Observation(0, b''.join(RESULT[1:])),
                     Observation(0, b''.join(reversed(RESULT))),
                     Observation(0, b'')]
        for changed in mutations:
            with self.subTest(changed=changed), self.assertRaises(AssertionError):
                compare(original, changed)
        with self.assertRaises(AssertionError):
            compare(Observation(2, b''), Observation(0, b''))


def observe(executable, data):
    process = subprocess.run([executable], input=data, capture_output=True, timeout=30)
    if process.returncode not in (0, 2):
        raise AssertionError((process.returncode, process.stderr))
    return Observation(process.returncode, process.stdout)


class GraphParity(unittest.TestCase):
    def compare_graph(self, data, expected):
        build = Path(os.environ['CARGO_TARGET_DIR'])
        rust = observe(build / 'debug/examples/incident', data)
        self.assertEqual(expected, rust)
        for temperature in ('cold', 'warm'):
            with self.subTest(build=temperature):
                compare(rust, observe(build / temperature / 'probe', data))

    def test_incident_edges(self):
        self.compare_graph(GRAPH, Observation(0, b''.join(RESULT)))
        self.compare_graph(b'3\n1 2 1 direct\n', Observation(0, b''))

    def test_invalid_graph_never_emits_a_prefix(self):
        for invalid in (b'3 2 1 direct\n', b'1 2 0 possible\n', b'0 1 1 unknown\n'):
            with self.subTest(edge=invalid):
                self.compare_graph(GRAPH + invalid, Observation(2, b''))

    def test_probe_transport(self):
        build = Path(os.environ['TMPDIR'])
        env = dict(os.environ, XDG_CACHE_HOME=str(build / 'transport-cache'),
                   BLOOD_DB=str(build / 'transport-cache/store'), BLOOD_NO_VERDICT_CACHE='1')
        env.pop('BLOOD_DAEMON', None)
        subprocess.run(['blood', 'test', 'differential', '--frozen'],
                       cwd=build / 'probe-workspace', env=env, check=True)
