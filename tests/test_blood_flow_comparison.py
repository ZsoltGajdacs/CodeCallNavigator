"""Only two real query engines can prove paging and source ownership across saved endpoints."""
import unittest

import test_blood_query_flows as flows
from test_blood_snapshots import SnapshotFixture


class FlowComparison(SnapshotFixture, unittest.TestCase):
    def flow_request(self, kind, expected=None, **fields):
        return dict(kind='flow_comparison', base='HEAD', expected_comparison=expected,
                    selection=dict(kind=kind, **fields))

    def test_catalog_manual_detail_and_failures(self):
        # A real verified commit provides one side, then successive working
        # publications test manual correspondence and stale comparison IDs.
        # The publication probe uses project/library. Compile in the detached
        # checkout so this catalog stays outside the compiler's watched tree.
        self.library = self.project / 'library'
        self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(self.library)
        self.prepare_machine(self.engine, self.snapshot_request(targets=[self.config.name]), True)
        initial = self.compare(dict(self.flow_request('catalog'), head='HEAD'))['result']
        self.assertEqual(initial['limit'], 50)
        self.assertTrue(initial['complete'])
        self.assertTrue(all(row['membership'] == 'both' for row in initial['records']))
        before = next(row['symbol'] for row in initial['records']
                      if row['before']['flow']['status'] == 'recorded')
        exact = self.compare(dict(self.flow_request('detail', symbol=before), head='HEAD'))['result']
        self.assertEqual(exact['correspondence']['kind'], 'exact')
        self.assertEqual(exact['before'], exact['after'])
        self.assertEqual(exact['before']['status'], 'ready')

        graph = flows.FlowQueries.flow_graph(self)
        graph['nodes'][0]['visibility'] = 'public'
        generation = self.publish(graph)
        self.source.write_text('different live contents')
        result = self.compare(self.flow_request('catalog', limit=1))
        self.assertEqual(result['generation'], generation)
        page = result['result']
        self.assertEqual((page['returned'], page['next_offset'], page['more']), (1, 1, True))
        key = page['comparison_id']
        rest = self.compare(self.flow_request('catalog', key, offset=1))['result']
        rows = page['records'] + rest['records']
        self.assertEqual(len(rows), page['total'])
        self.assertEqual({row['membership'] for row in rows}, {'added', 'removed'})
        self.assertIsNone(rest['next_offset'])
        filtered = self.compare(self.flow_request('catalog', text='ALPHA()'))['result']
        self.assertEqual([row['symbol'] for row in filtered['records']], ['a'])
        manual = self.compare(self.flow_request('detail', key, symbol=before, head_symbol='a'))['result']
        self.assertEqual(manual['correspondence'], dict(kind='manual', symbol=before, head_symbol='a'))
        self.assertEqual(manual['before'], exact['before'])
        self.assertEqual(manual['after']['source']['file'], '@repo/a.rs')
        self.assertEqual(manual['after']['source']['content'], 'beta() // café')
        self.assertEqual([t['symbol'] for t in manual['after']['targets']], ['b'])
        self.assertEqual(self.compare(self.flow_request('catalog'))['result']['records'], rows)
        missing = self.compare(self.flow_request('detail', symbol=before))['result']
        self.assertEqual(missing['after'], {'status': 'missing'})

        graph['architecture']['files'].pop()
        self.publish(graph)
        stale = self.compare(self.flow_request('catalog', key, offset=1))
        self.assertEqual(stale['error']['code'], 'comparison_mismatch')
        unavailable = self.compare(self.flow_request('detail', symbol=before, head_symbol='b'))['result']
        self.assertEqual(unavailable['after']['membership'], 'present')
        self.assertEqual(unavailable['after']['reason'], 'missing_source')
        self.assertEqual(unavailable['before'], exact['before'])

        # Missing content makes the entire flow view unavailable. A failed
        # endpoint is not evidence that every method was removed.
        graph['architecture']['files'][0].pop('content')
        self.publish(graph)
        unknown = self.compare(self.flow_request('catalog'))['result']
        self.assertFalse(unknown['complete'])
        self.assertEqual(unknown['endpoints']['after']['reason'], 'missing_source')
        self.assertEqual({row['membership'] for row in unknown['records']}, {'unknown'})
        side = self.compare(self.flow_request('detail', symbol=before))['result']['after']
        self.assertEqual((side['membership'], side['status']), ('unknown', 'unavailable'))

    def test_invalid_selection_before_capture(self):
        # A missing snapshot must not mask contract errors.
        for request in [self.flow_request('catalog', offset=1), self.flow_request('catalog', limit=501),
                        self.flow_request('catalog', text='é' * 513),
                        self.flow_request('detail', symbol='x', head_symbol='\n')]:
            with self.subTest(request=request):
                self.assertEqual(self.compare(request)['error']['code'], 'invalid_request')
