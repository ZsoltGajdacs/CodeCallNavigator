"""Paired wire tests cover joined identities, catalog pages and snapshot offsets."""
import unittest

from blood_saved_query import SavedQuery


class BoundaryQueries(SavedQuery, unittest.TestCase):
    def region_graph(self):
        graph = self.graph()
        keys = ['web', 'jobs', 'gateway', 'store', 'mapper', 'shared', 'isolated']
        graph['nodes'] = [dict(graph['nodes'][0], id=k, label=k, signature=k+'()', container=k)
                          for k in keys]
        graph['nodes'][3]['build'] = '@repo/db/Cargo.toml'
        graph['edges'] = [dict(graph['edges'][0], **{'from': keys[a], 'to': keys[b]})
                          for a, b in [(0, 2), (1, 2), (2, 3), (2, 4), (3, 5), (0, 5), (3, 3)]]
        graph['edges'][1]['certainty'] = 'possible'
        graph['entry_points'] = dict(framework_entries=['web'], application_starts=['jobs'],
                                     candidates=['web', 'jobs'])
        return graph

    def test_entry_points(self):
        gen = self.publish(self.region_graph())
        for choice in [dict(kind='overview'), dict(kind='overview', depth=1),
                       dict(kind='catalog', offset=0, limit=1),
                       dict(kind='focus', symbol='web', depth=2),
                       dict(kind='focus', symbol='absent', depth=2),
                       dict(kind='search', text='store', offset=0, limit=10)]:
            with self.subTest(choice=choice):
                result = self.compare(dict(kind='entry_points', selection=choice), gen)
                self.assertIsNone(result['error'])
        invalid = dict(kind='entry_points', selection=dict(kind='overview', depth=65))
        self.assertEqual(self.compare(invalid, gen)['error']['code'], 'invalid_request')

    def test_invocation_boundaries(self):
        gen = self.publish(self.region_graph())
        gateway = dict(build=str(self.project / 'Cargo.toml'), project='demo', container='gateway')
        detail = dict(kind='detail', gateway=gateway, offset=0, limit=5)
        for choice in [dict(kind='overview'), dict(kind='catalog', offset=0, limit=1),
                       detail, dict(detail, kind='neighborhood', depth=1, limit=1),
                       dict(detail, gateway=dict(gateway, container='missing'))]:
            with self.subTest(choice=choice):
                request = dict(kind='invocation_boundaries', selection=choice)
                result = self.compare(request, gen)
                self.assertIsNone(result['error'])
                if choice == detail:
                    self.assertEqual(result['result']['region']['gateway'], gateway)
                selected = dict(version=2, relationship_kinds=['call'], target_resolutions=['direct'])
                self.assertIsNone(self.compare(dict(request, filter=selected), gen)['error'])
