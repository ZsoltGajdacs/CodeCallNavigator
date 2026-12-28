"""Saved role paths, automatic selection and evidence pages must survive the CLI boundary."""
import json
import subprocess

import unittest

from blood_saved_query import SavedQuery


class StyleQueries(SavedQuery, unittest.TestCase):
    def overview(self, generation, mode=None, **extra):
        query = dict(kind='architecture_boundaries', selection=dict(kind='overview'), **extra)
        if mode is not None:
            query['mode'] = mode
        return self.compare(query, generation)['result']

    def test_style_modes_and_saved_roles(self):
        graph = self.graph()
        graph['nodes'][0].update(file='@repo/shell/main.rs', container='Controller')
        graph['nodes'][1].update(file='@repo/core/domain.rs', container='Domain')
        generation = self.publish(graph)
        self.assertFalse(self.overview(generation)['auto_available'])
        target = dict(path='@repo/Cargo.toml', kind='cargo', language='rust')
        graph['analysis'] = dict(version=1, roots=['repo'], inputs=[], limitations=[],
                                 engine_versions='{}', targets=[target['path']],
                                 selection=dict(version=1, complete=True, targets=[target]),
                                 functional_core=dict(status='declared', core=['core'], shell=['shell']))
        generation = self.publish(graph)
        automatic = self.overview(generation, dict(kind='auto'))
        self.assertTrue(automatic['auto_available'])
        self.assertTrue(any('auto_assessment' in row for row in automatic['candidates']))
        self.assertFalse(self.overview(generation, dict(kind='calls'))['groups'])
        for style in ('hexagonal', 'clean_onion', 'layered', 'vertical_slice', 'bounded_context',
                      'modular_monolith', 'functional_core_imperative_shell'):
            with self.subTest(style=style):
                report = self.overview(generation, dict(kind='explicit', style=style))
                self.assertEqual(report['selected'], style)
                if style == 'functional_core_imperative_shell':
                    self.assertEqual(len(report['groups']), 2)
                    self.assertEqual(report['evidence'][0]['assessment'], 'supporting')

    def test_module_evidence_and_detail_pages(self):
        graph = self.graph()
        graph['nodes'][1].update(is_test=True, container='DemoTests')
        for index in range(52):
            key = f'node-{index:02}'
            graph['nodes'].append(dict(graph['nodes'][0], id=key, container=key, label=key))
            graph['edges'].append(dict(graph['edges'][0], to=key))
        graph['edges'].append(dict(graph['edges'][1], certainty='possible', provenance='derived'))
        generation = self.publish(graph)
        mode = dict(kind='explicit', style='build_modules')
        report = self.overview(generation, mode)
        self.assertEqual(report['total_evidence'], 52)
        self.assertEqual(len(report['evidence']), 50)
        self.assertEqual(report['evidence'][0]['resolutions'], ['direct', 'possible'])
        group = report['groups'][0]['id']
        # Only node toggles affect the Build Modules projection.
        include = dict(version=2, include_tests=True, relationship_kinds=[], target_resolutions=[])
        visible = self.overview(generation, mode, filter=include)
        self.assertEqual(len(visible['groups'][0]['members']), 54)
        requests = []
        expected = []
        for selection in (
            dict(kind='detail', group=group, offset=0, limit=1),
            dict(kind='detail', group=group, offset=52, limit=2),
            dict(kind='detail', group='unknown', offset=0, limit=1),
            dict(kind='evidence', offset=50, limit=1),
            dict(kind='evidence', offset=2**64 - 1, limit=200),
        ):
            with self.subTest(selection=selection):
                query = dict(kind='architecture_boundaries', mode=mode, selection=selection)
                response = self.compare(query, generation)
                self.assertIsNone(response['error'])
                requests.append(self.request(query, generation))
                expected.append(response['result'])
        # A resident process must reuse the generation's page source and
        # invalidate the cached report when the node visibility changes.
        for options, result in ((dict(filter=include), visible), ({}, report)):
            query = dict(kind='architecture_boundaries', mode=mode, selection=dict(kind='overview'), **options)
            requests.append(self.request(query, generation))
            expected.append(result)
        frames = ''.join(json.dumps(request) + '\n' for request in requests)
        output = subprocess.run([self.engine, 'query-session'], input=frames.encode(), cwd=self.root,
                                env=self.env, capture_output=True, timeout=30)
        self.assertEqual(output.returncode, 0, output.stderr)
        self.assertEqual([json.loads(line)['result'] for line in output.stdout.splitlines()], expected)

    def test_style_contract_errors(self):
        generation = self.publish(self.graph())
        query = dict(kind='architecture_boundaries', selection=dict(kind='overview'))
        self.assertEqual(self.compare(query)['error']['code'], 'invalid_request')
        for bad in (dict(mode=dict(kind='explicit', style='unsupported')),
                    dict(selection=dict(kind='detail', group='x', offset=0, limit=0)),
                    dict(selection=dict(kind='evidence', offset=0, limit=201))):
            self.assertEqual(self.compare(dict(query, **bad), generation)['error']['code'], 'invalid_request')
