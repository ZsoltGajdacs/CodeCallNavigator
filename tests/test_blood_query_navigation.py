"""Pair real saved generations to verify symbol IDs, offsets and filter effects on the wire."""
import unittest

from blood_saved_query import SavedQuery


class NavigationQueries(SavedQuery, unittest.TestCase):
    def test_complete_render_and_inspection_above_edge_limit(self):
        # Two nodes isolate the wire edge cap. A filtered first saved edge
        # distinguishes true snapshot offsets from renumbered result indices.
        graph = self.graph()
        edge = graph['edges'][0]
        graph['edges'] = [dict(edge, certainty='possible', provenance=f'site-{i:04}') for i in range(6002)]
        graph['edges'][3000]['certainty'] = 'direct'
        generation = self.publish(graph)
        settings = dict(version=2, relationship_kinds=['call'], target_resolutions=['possible'])
        saved = self.compare(dict(kind='snapshot'), generation)['result']['edges']
        offsets = [i for i, row in enumerate(saved) if row['certainty'] == 'possible']
        self.assertEqual(offsets, list(range(1, 6002)))
        sites = [saved[i]['provenance'] for i in offsets]
        overview = dict(kind='overview')
        bounded = self.compare(dict(kind='selection', selection=overview, filter=settings), generation)['result']
        self.assertTrue(bounded['truncated'])
        self.assertEqual((bounded['omitted_nodes'], bounded['omitted_edges']), (0, 1))
        self.assertEqual([row['provenance'] for row in bounded['edges']], sites[:6000])
        del bounded
        rendered = self.compare(dict(kind='render_selection', selection=overview, filter=settings), generation)['result']
        self.assertFalse(rendered['truncated'])
        self.assertEqual(rendered['summary']['hidden_edges'], 1)
        self.assertEqual(rendered['snapshot_nodes'], [0, 1])
        self.assertEqual(rendered['snapshot_edges'], offsets)
        self.assertEqual([row['provenance'] for row in rendered['edges']], sites)
        del rendered
        inspected = self.compare(dict(kind='inspect', symbol='a', filter=settings), generation)['result']
        self.assertEqual(inspected['snapshot_edges'], offsets)
        self.assertEqual([row['provenance'] for row in inspected['relationships']], sites)

    def test_selection_shapes_and_limits(self):
        graph = self.graph()
        graph['diagnostics'] = ['é' * 1025] * 9
        graph['edges'].append(dict(graph['edges'][0], kind='reference', certainty='possible'))
        generation = self.publish(graph)
        choices = [
            dict(kind='overview'),
            dict(kind='class', build=str(self.project / 'Cargo.toml'), project='demo', container='Demo'),
            dict(kind='file', file=str(self.project / 'main.rs')),
            dict(kind='path', **{'from': 'a', 'to': 'b'}),
            dict(kind='path', **{'from': 'b', 'to': 'a'}),
            dict(kind='entry_points', direction='Outgoing', depth=1),
            dict(kind='neighborhood', symbols=['b', 'b'], direction='Incoming', depth=1),
            dict(kind='neighborhood', symbols=['b', 'a'], direction='Both', depth=0),
        ]
        for selection in choices:
            with self.subTest(selection=selection):
                selected = self.compare(dict(kind='selection', selection=selection))['result']
                rendered = self.compare(dict(kind='render_selection', selection=selection), expected=generation)['result']
                self.assertEqual(selected['nodes'], rendered['nodes'])
                if selection['kind'] in ('class', 'file'):
                    self.assertEqual(len(selected['nodes']), 2)
        limited = self.compare(dict(kind='neighbors', symbol='a', limits=dict(nodes=1, edges=1)))['result']
        self.assertTrue(limited['truncated'])
        self.assertEqual((limited['omitted_nodes'], limited['omitted_edges']), (1, 2))
        self.assertEqual((limited['shortened_diagnostics'], limited['omitted_diagnostics']), (8, 1))
        self.assertEqual(limited['diagnostics'][0], 'é' * 1023 + '…')
        one = self.compare(dict(kind='selection', selection=choices[0], limits=dict(nodes=2, edges=1)))['result']
        self.assertEqual(one['omitted_edges'], 1)

    def test_render_filter_and_inspector(self):
        graph = self.graph()
        graph['nodes'][1].update(is_test=True, is_generated=True, body_unavailable=True)
        graph['diagnostics'] = [str(i) for i in range(55)]
        edge = graph['edges'][0]
        graph['edges'].extend([
            dict(edge, kind='reference', certainty='dispatch', evidence=[dict(
                rule='reference', version=1, semantics='reference', supporting_symbols=['b'],
                invocation=dict(file=graph['nodes'][0]['file'], line=1))]),
            dict(edge, kind='http', certainty='possible'),
            dict(edge, kind='spring-event', certainty='unknown'),
            dict(edge, kind='unknown', certainty='proven-direct', to='a'),
            dict(edge, **{'from': 'b', 'to': 'a'}),
        ])
        generation = self.publish(graph)
        include = dict(version=2, include_tests=True, include_generated=True, include_unavailable=True,
                       relationship_kinds=['call', 'framework_lifecycle', 'http_navigation', 'function_reference', 'other'],
                       target_resolutions=['possible', 'direct', 'virtual_dispatch', 'other'])
        render = dict(kind='render_selection', selection=dict(kind='overview'))
        hidden = self.compare(render, expected=generation)['result']
        self.assertEqual(hidden['summary']['hidden_nodes'], 1)
        self.assertEqual(hidden['omitted_diagnostics'], 5)
        for settings in (include, dict(include, target_resolutions=[]),
                         dict(include, relationship_kinds=['function_reference', 'function_reference']),
                         dict(include, target_resolutions=['possible'])):
            with self.subTest(settings=settings):
                shown = self.compare(dict(render, filter=settings), expected=generation)['result']
                inspected = self.compare(dict(kind='inspect', symbol='a', filter=settings),
                                         expected=generation)['result']
                self.assertEqual(inspected['snapshot_edges'], shown['snapshot_edges'])
                self.assertEqual(inspected['relationships'], shown['edges'])
        all_edges = self.compare(dict(render, filter=include), expected=generation)['result']
        self.assertEqual(len(all_edges['edges']), 6)
        self.assertEqual(set(all_edges['summary']['cyclic_symbols']), {'a', 'b'})

    def test_navigation_errors(self):
        generation = self.publish(self.graph())
        for query, code in (
            (dict(kind='neighbors', symbol='missing'), 'symbol_missing'),
            (dict(kind='inspect', symbol='missing'), 'symbol_missing'),
            (dict(kind='selection', selection=dict(kind='neighborhood', direction='Both',
                                                   symbols=['a', 'missing'], depth=1)), 'symbol_missing'),
            (dict(kind='selection', selection=dict(kind='entry_points', direction='Both', depth=65)), 'invalid_request'),
            (dict(kind='neighbors', symbol='a', limits=dict(nodes=1, edges=6001)), 'invalid_request'),
            (dict(kind='neighbors', symbol='a', filter=dict(version=2)), 'invalid_request'),
        ):
            with self.subTest(query=query):
                self.assertEqual(self.compare(query, expected=generation)['error']['code'], code)
        for query in (dict(kind='inspect', symbol='a'), dict(kind='render_selection', selection=dict(kind='overview'))):
            self.assertEqual(self.compare(query)['error']['code'], 'invalid_request')
            self.assertEqual(self.compare(query, expected='stale')['error']['code'], 'generation_mismatch')
