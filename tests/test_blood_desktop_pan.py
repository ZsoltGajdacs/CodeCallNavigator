"""Measure CPU publication from saved CLI data. A real desktop worker must own the dot layout and its readers."""
import json
import statistics
import subprocess
import unittest

from blood_saved_query import SavedQuery


class DesktopPan(SavedQuery, unittest.TestCase):
    def workload(self):
        # Match src/canvas_fixture.rs including the resolution of every edge.
        graph = self.graph()
        node = graph['nodes'][0]
        graph['nodes'] = [dict(node, id=f'canvas-benchmark-{i}', label=f'Method{i}',
                               signature=f'Method{i}()', container='Benchmark fixture')
                          for i in range(300)]
        edge = graph['edges'][0]
        graph['edges'] = [
            {**edge, 'from': f'canvas-benchmark-{i % 300}',
             'to': f'canvas-benchmark-{(i % 300 + 1 + (i // 300) * 13) % 300}',
             'certainty': 'direct' if i % 4 else 'dispatch'} for i in range(6000)]
        return graph

    def test_pan_reuses_prepared_graph_and_world(self):
        self.publish(self.workload())
        result = subprocess.run([self.probe.with_name('desktop-probe'), 'pan', self.engine, self.project],
                                cwd=self.root, env=self.env, capture_output=True, timeout=180)
        self.assertEqual(result.returncode, 0, (result.stderr, result.stdout[:512]))
        rows = json.loads(result.stdout)
        self.assertEqual(len(rows), 7)
        self.assertEqual([(r['scale'], r['zoom']) for r in rows[1:]],
                         [(s, z) for s in (1, 2) for z in (.16, .20, .24)])
        for i, row in enumerate(rows):
            self.assertEqual((row['nodes'], row['edges']), (300, 6000) if i else (2, 1))
            self.assertEqual(row['index_builds'], 0)
            self.assertGreater(row['strokes'], 0)
            self.assertEqual(row['checks'], 72)
            self.assertEqual(len(row['frames']), 60)
            report = {key: value for key, value in row.items() if key != 'frames'}
            for stage in ('pan', 'cold', 'hot'):
                samples = [frame[stage] for frame in row['frames']]
                ms = sorted(sample['ns'] / 1e6 for sample in samples)
                report[stage] = dict(median_ms=ms[30], p95_ms=ms[57], **{
                    key: statistics.mean(sample[key] for sample in samples)
                    for key in ('allocs', 'heap_bytes', 'buffer_copies')})
            report['frames'] = 60
            report['layout'] = 'grid' if i else 'graphviz'
            print('BLOOD_DESKTOP_PAN ' + json.dumps(report, sort_keys=True), flush=True)
