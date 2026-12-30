"""Only the CLI sessions, real dot and desktop workers together exercise flow residency and late replies."""
from copy import deepcopy
import subprocess
import unittest

from blood_saved_query import SavedQuery
import test_blood_query_flows as flows


class DesktopFlow(SavedQuery, unittest.TestCase):
    def test_flow_history_expansion_and_residency(self):
        graph = flows.FlowQueries.flow_graph(self)
        # B calls back into A, and C is a known graph method without a saved body.
        a, b = graph['flow_inventory']['functions']
        callback = deepcopy(a['body'][0])
        callback['value']['text'] = 'done()'
        site = callback['value']['calls'][0]
        site['label'] = 'done()'
        site['targets'][0]['symbol'] = 'a'
        b['body'] = [callback]
        graph['edges'].append(dict(graph['edges'][0], **{'from': 'b', 'to': 'a'}))
        graph['nodes'].append(dict(graph['nodes'][1], id='c', file='@repo/c.rs',
                                   label='Gamma', signature='Gamma()'))
        self.publish(graph)
        manifest = self.manifest.read_bytes()
        for name in ('a.rs', 'b.rs'):
            (self.project / name).write_text('different live contents')
        for engine in (self.reference, self.engine):
            with self.subTest(engine=engine.name):
                result = subprocess.run(
                    [self.probe.with_name('desktop-probe'), 'flow', engine, self.project],
                    env=self.env, cwd=self.root, capture_output=True, timeout=180)
                self.assertEqual((result.returncode, result.stdout), (0, b'ok'),
                                 (result.stdout, result.stderr))
                self.assertEqual(self.manifest.read_bytes(), manifest)
