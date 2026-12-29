"""Measure four serial desktop/CLI bindings against the same isolated saved graph.

Only a real child can exhibit reusable session state or release its retained flows.
Numbers are observations, never pass/fail timing or memory budgets.
"""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import json
import statistics
import subprocess
import tempfile
import threading
import time
import unittest

from blood_saved_query import SavedQuery
from test_blood_mcp_memory import tree_sample
import test_blood_query_flows as flows


def sample_children(pid, stop):
    # The PPID walk excludes the desktop probe and the sampler. Short spikes
    # can be missed and RSS may count shared pages more than once.
    peak = samples = 0
    while True:
        sample = tree_sample(pid)
        peak = max(peak, sample['descendants_kib'])
        samples += 1
        if stop.wait(0.01):
            return dict(child_peak_kib=peak, samples=samples)


class DesktopCost(SavedQuery, unittest.TestCase):
    def workload(self):
        graph = flows.FlowQueries.flow_graph(self)
        nodes = graph['nodes']
        for index in range(2, 300):
            label = f'Card{index:03}'
            nodes.append(dict(nodes[0], id=label, label=label, signature=label + '()',
                              file=f'@repo/{label}.rs'))
        for node in nodes:
            node['container'] = node['label']
        edge, = graph['edges']
        graph['edges'] = [
            dict(edge, **{'from': node['id'], 'to': nodes[(index + step) % len(nodes)]['id']})
            for index, node in enumerate(nodes) for step in range(1, 21)
        ]
        return graph

    def exchange(self, probe, kind, **fields):
        line = json.dumps(dict(kind=kind, **fields)).encode() + b'\n'
        start = time.monotonic_ns()
        probe.stdin.write(line)
        probe.stdin.flush()
        reply = self.read_response(probe)
        elapsed = (time.monotonic_ns() - start) / 1e6
        if kind != 'idle':
            self.assertIsNone(reply['error'], kind)
            self.assertEqual(reply['generation'], self.generation, kind)
        return reply['result'], elapsed

    def journey(self, probe, once):
        snapshot, first = self.exchange(probe, 'snapshot')
        self.assertEqual((len(snapshot['nodes']), len(snapshot['edges'])), (300, 6000))
        search, refocus = [], []
        for symbol in ('Card207', 'Card143', 'Card207', 'Card143', 'Card207'):
            hits, elapsed = self.exchange(probe, 'search', text=symbol, category='methods')
            self.assertEqual(hits['hits'][0]['target']['symbol'], symbol)
            search.append(elapsed)
            focus = dict(kind='neighborhood', symbols=[symbol], direction='Outgoing', depth=1)
            section, elapsed = self.exchange(probe, 'render_selection', selection=focus)
            self.assertIn(symbol, section['roots'])
            self.assertEqual(len(section['snapshot_nodes']), 21)
            refocus.append(elapsed)
        flow, _ = self.exchange(probe, 'flow', symbol='a')
        self.assertTrue(flow['chart']['steps'])
        resident, _ = self.exchange(probe, 'flow_resources', action='status')
        self.assertEqual(resident['loaded'], not once)
        if not once:
            self.assertGreater(resident['retained_bytes'], 0)
        idle, release = self.exchange(probe, 'idle')
        self.assertEqual(idle['released'], not once)
        after, _ = self.exchange(probe, 'flow_resources', action='status')
        self.assertEqual((after['loaded'], after['retained_bytes']), (False, 0))
        return dict(first_graph_ms=round(first, 3), repeats=len(search),
                    median_search_ms=round(statistics.median(search), 3),
                    median_refocus_ms=round(statistics.median(refocus), 3),
                    idle_ms=round(release, 3), released=idle['released'],
                    retained_before=resident['retained_bytes'], retained_after=after['retained_bytes'])

    @contextmanager
    def open_probe(self, engine, once):
        command = [self.probe.with_name('desktop-probe'), engine, self.project, '[]']
        if once:
            command.append('once')
        with tempfile.TemporaryFile() as errors:
            with subprocess.Popen(command, cwd=self.root, env=self.env, stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=errors) as probe:
                try:
                    yield probe
                finally:
                    try:
                        extra, _ = probe.communicate(timeout=15)
                    except subprocess.TimeoutExpired:
                        probe.kill()
                        probe.communicate()
                        raise
                errors.seek(0)
                self.assertEqual((probe.returncode, extra), (0, b''), errors.read(4096))

    def measure(self, name, engine, once):
        with self.open_probe(engine, once) as probe, ThreadPoolExecutor(max_workers=1) as pool:
            stop = threading.Event()
            observations = pool.submit(sample_children, probe.pid, stop)
            try:
                record = self.journey(probe, once)
            finally:
                stop.set()
            metrics = observations.result()
        self.assertGreater(metrics['child_peak_kib'], 0, metrics)
        record.update(metrics, engine=name, mode='once' if once else 'session', nodes=300, edges=6000)
        print('DESKTOP_QUERY_COST ' + json.dumps(record, sort_keys=True), flush=True)

    def test_session_and_one_shot_costs(self):
        self.generation = self.publish(self.workload())
        for name, engine in [('rust', self.reference), ('blood', self.engine)]:
            for once in (False, True):
                with self.subTest(engine=name, once=once):
                    self.measure(name, engine, once)
