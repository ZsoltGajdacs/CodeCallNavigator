"""Only a resident process can expose stale indexes and lost catalog updates."""
import json
import subprocess

import unittest

from blood_saved_query import SavedQuery


class GraphQueries(SavedQuery, unittest.TestCase):
    def test_graph_queries(self):
        graph = self.graph()
        graph['diagnostics'] = ['é' * 1100 + str(n) for n in range(55)]
        generation = self.publish(graph)
        for query in [
            dict(kind='status'), dict(kind='snapshot'), dict(kind='symbol', symbol='a'),
            dict(kind='search', text='a'), dict(kind='search', text='', category='classes'),
            dict(kind='search', text='a', category='methods', offset=1, limit=1)
        ]:
            with self.subTest(query=query):
                result = self.compare(query, generation)
                self.assertIsNone(result['error'])
                self.assertEqual(result['generation'], generation)
        for query in [dict(kind='symbol', symbol='missing'), dict(kind='search', text='', limit=201)]:
            result = self.compare(query)
            self.assertTrue(result['error'])
            self.assertEqual(result['generation'], generation)

    def test_session_replacement(self):
        graph = self.graph()
        first = self.publish(graph)
        with subprocess.Popen([self.engine, 'query-session'], cwd=self.root, env=self.env,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
            def check(query, expected=None, roots=None):
                request = self.request(query, expected, roots)
                p.stdin.write(json.dumps(request).encode() + b'\n')
                p.stdin.flush()
                actual = self.read_response(p)
                self.equivalent(actual, self.once(self.reference, request))
                self.equivalent(actual, self.once(self.engine, request))
                return actual

            try:
                status = dict(kind='status')
                search = dict(kind='search', text='Alpha')
                for _ in range(3):
                    self.assertTrue(check(search, first)['result']['hits'])
                self.assertEqual(first, self.publish(graph, {'source': 'second'}))
                self.assertEqual(check(status)['result']['effective_analysis'], {'source': 'second'})
                saved = self.manifest.read_bytes()
                self.manifest.write_bytes(b'broken')
                self.assertEqual(check(status)['error']['code'], 'invalid_graph')
                self.manifest.write_bytes(saved)
                self.assertEqual(check(status)['generation'], first)
                graph['nodes'][0].update(label='Gamma', signature='Gamma()')
                # A replacement must invalidate old symbols and search entries.
                second = self.publish(graph)
                self.assertNotEqual(first, second)
                self.assertEqual(check(status, first)['error']['code'], 'generation_mismatch')
                self.assertEqual(check(search, second)['result']['hits'], [])
                self.assertEqual(check(dict(kind='symbol', symbol='a'))['result']['label'], 'Gamma')
                path = self.project / 'main.rs'
                path.write_bytes(b'abc')
                digest = '6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85'
                graph['analysis'] = dict(version=1, roots=['repo'], limitations=[], targets=[],
                                         engine_versions='{}', observation_policy='scoped_v1',
                                         inputs=[dict(path='@repo/main.rs', kind='file', hash=digest)])
                third = self.publish(graph)
                self.assertEqual(check(status, third)['freshness']['input_status'], 'match')
                path.write_bytes(b'changed')
                self.assertEqual(check(status, third)['freshness']['input_status'], 'stale')

                del graph['analysis']
                graph['nodes'][0]['file'] = '@lib/main.rs'
                one, two = self.root / 'one', self.root / 'two'
                one.mkdir()
                two.mkdir()
                fourth = self.publish(graph, roots=[['lib', str(one)]])
                for owner in [one, two, one]:
                    result = check(dict(kind='symbol', symbol='a'), fourth, [['lib', str(owner)]])
                    self.assertEqual(result['result']['file'], str(owner / 'main.rs'))
                self.assertEqual(p.communicate(timeout=10), (b'', b''))
                self.assertEqual(p.returncode, 0)
            finally:
                if p.poll() is None:
                    p.kill()
