"""Only live CLI sessions can prove lazy flow ownership, retry and release across publications."""
from contextlib import ExitStack, contextmanager
import json
import math
from pathlib import Path
import subprocess
import unittest

from blood_saved_query import SavedQuery


def resources(action):
    return dict(kind='flow_resources', action=action)


def expansion(**changes):
    site = dict(path=[dict(field='body'), dict(index=0), dict(field='value')], call_slot=0, cleanup=[])
    target = dict(kind='call', symbol='b', certainty='direct', provenance='compiler')
    choice = dict(caller=[], choice=dict(site=site, target=target))
    query = dict(kind='flow_expansion', expansion_version=1, symbol='a', selections=[choice])
    query.update(changes)
    return query


class FlowQueries(SavedQuery, unittest.TestCase):
    def flow_graph(self):
        graph = self.graph()
        files, functions = [], []
        for node, content in zip(graph['nodes'], ('beta() // café', 'done() // λ')):
            node.update(file=f"@repo/{node['id']}.rs", line=1)
            owner = {key: node[key] for key in ('file', 'build', 'language', 'project')}
            files.append(dict(owner, content=content))
            span = dict(start=0, end=len(content.encode()))
            functions.append(dict(owner, symbol=node['id'], span=span, execution='synchronous',
                                  body=[dict(kind='action', text='done()')]))
        span = dict(start=0, end=6)
        target = dict(kind='call', symbol='b', certainty='direct', provenance='compiler')
        call = dict(label='beta()', span=span, targets=[target],
                    invocation=dict(timing='synchronous', dispatch='direct', isolated_ordered=True))
        value = dict(kind='value', text='beta()', span=span, calls=[call])
        functions[0]['body'] = [dict(kind='evaluate', value=value), dict(kind='action', text='after')]
        graph['architecture'] = dict(version=1, files=files)
        graph['flow_inventory'] = dict(version=1, functions=functions)
        return graph

    @contextmanager
    def paired_sessions(self):
        with ExitStack() as stack:
            sessions = []
            try:
                for binary in (self.reference, self.engine):
                    sessions.append(stack.enter_context(subprocess.Popen(
                        [binary, 'query-session'], cwd=self.root, env=self.env, stdin=subprocess.PIPE,
                        stdout=subprocess.PIPE, stderr=subprocess.PIPE)))
                yield sessions
                for process in sessions:
                    self.assertEqual(process.communicate(timeout=10), (b'', b''))
                    self.assertEqual(process.returncode, 0)
            finally:
                for process in sessions:
                    if process.poll() is None:
                        process.kill()

    def exchange(self, sessions, query, generation, error=None):
        frame = json.dumps(self.request(query, generation)).encode() + b'\n'
        responses = []
        for process in sessions:
            process.stdin.write(frame)
            process.stdin.flush()
            responses.append(self.read_response(process))
        expected, actual = responses
        if error:
            self.equivalent(actual, expected)
            self.assertEqual(actual['error']['code'], error)
            return
        for response in responses:
            self.assertIsNone(response['error'])
            self.assertEqual(response['generation'], generation)
        if query['kind'] != 'flow_resources':
            self.equivalent(actual, expected)
            return actual['result']
        # The estimate includes language-specific container capacity. Timing
        # and allocation differ, but both must be stable for the loaded copy.
        metrics = []
        for response in responses:
            result = response['result']
            size = result.pop('retained_bytes')
            elapsed = result.pop('load_milliseconds')
            self.assertTrue(math.isfinite(elapsed) and elapsed >= 0)
            if result['loaded']:
                self.assertGreater(size, 0)
            else:
                self.assertEqual((size, elapsed, result['functions']), (0, 0, 0))
            metrics.append((size, elapsed))
        self.equivalent(actual, expected)
        return actual['result'], metrics

    def test_saved_flow_and_source_ownership(self):
        path = Path(__file__).resolve().parents[1] / 'crates/codecallnavigator-core/tests/fixtures/invocation-facts/artifact.json'
        saved = json.loads(path.read_bytes())['graph']
        symbol = saved['flow_inventory']['functions'][0]['symbol']
        generation = self.publish(saved)
        reply = self.compare(dict(kind='flow', symbol=symbol), generation)['result']
        self.assertEqual(reply['source']['content'], 'f()')
        self.assertEqual(reply['function']['symbol'], symbol)

        graph = self.flow_graph()
        graph['flow_inventory']['functions'][0]['diagnostics'] = ['saved diagnostic']
        generation = self.publish(graph)
        (self.project / 'a.rs').write_text('different live contents')
        query = dict(kind='flow', symbol='a')
        ordinary = self.compare(query)['result']
        self.assertEqual(ordinary['chart']['diagnostics'], ['saved diagnostic'])
        self.assertTrue(ordinary['chart']['partial'])
        for key in ('function', 'source', 'chart'):
            self.assertEqual(ordinary[key]['file'], str(self.project / 'a.rs'))
        self.assertEqual(ordinary['source']['content'], graph['architecture']['files'][0]['content'])
        self.assertEqual(self.compare(query, generation)['result'], ordinary)
        self.assertEqual(self.compare(query, 'stale')['error']['code'], 'generation_mismatch')

    def test_expansion_choices_and_limits(self):
        graph = self.flow_graph()
        generation = self.publish(graph)
        manifest = self.manifest.read_bytes()
        ordinary = self.compare(dict(kind='flow', symbol='a'), generation)
        collapsed = self.compare(expansion(selections=[]), generation)['result']
        self.assertEqual(collapsed['chart']['file'], '@repo/a.rs')
        expanded = self.compare(expansion(), generation)['result']
        self.assertEqual(expanded['occurrences'][1]['outcome']['kind'], 'expanded')
        self.assertEqual([row['owner']['file'] for row in expanded['sources']], ['@repo/a.rs', '@repo/b.rs'])
        contents = [row['content'] for row in graph['architecture']['files']]
        self.assertEqual([row['content'] for row in expanded['sources']], contents)
        budgets = dict(depth=1, requests=1, steps=len(expanded['chart']['steps']),
                       links=len(expanded['chart']['links']), source_bytes=sum(len(s.encode()) for s in contents))
        self.assertEqual(self.compare(expansion(limits=budgets), generation)['result'], expanded)
        for key, value in budgets.items():
            with self.subTest(budget=key):
                limited = self.compare(expansion(limits={key: value - 1}), generation)['result']
                self.assertEqual(limited['occurrences'][1]['outcome']['reason'], dict(kind='limit', limit=key))
                self.assertEqual(limited['sources'], collapsed['sources'])
        stale = expansion()
        stale['selections'][0]['choice']['target']['provenance'] = 'changed'
        invalid = expansion()
        invalid['selections'][0]['choice']['site']['call_slot'] = 999
        for query, expected, code in (
            (expansion(), None, 'invalid_request'),
            (expansion(), 'stale', 'generation_mismatch'),
            (expansion(expansion_version=2), generation, 'unsupported_expansion_version'),
            (expansion(limits=dict(steps=0)), generation, 'invalid_request'),
            (expansion(limits=dict(depth=33)), generation, 'invalid_request'),
            (invalid, generation, 'invalid_request'), (stale, generation, 'invalid_request'),
        ):
            with self.subTest(query=query, expected=expected):
                self.assertEqual(self.compare(query, expected)['error']['code'], code)
        self.assertEqual(self.manifest.read_bytes(), manifest)
        self.assertEqual(self.compare(dict(kind='flow', symbol='a'), generation), ordinary)

    def test_residency_and_publication(self):
        graph = self.flow_graph()
        generation = self.publish(graph)
        self.assertEqual(self.compare(resources('load'))['error']['code'], 'invalid_request')
        with self.paired_sessions() as sessions:
            def action(name, expected=generation):
                return self.exchange(sessions, resources(name), expected)

            self.assertFalse(action('status')[0]['loaded'])
            self.assertIsNone(self.exchange(sessions, dict(kind='snapshot'), generation).get('flow_inventory'))
            self.assertFalse(action('status')[0]['loaded'])
            self.exchange(sessions, dict(kind='flow', symbol='a'), generation)
            loaded = action('status')
            self.assertEqual(loaded[0], dict(loaded=True, functions=2))
            self.assertEqual(action('load'), loaded)
            self.exchange(sessions, expansion(), generation)
            self.assertEqual(action('status'), loaded)
            self.assertFalse(action('unload')[0]['loaded'])
            self.assertFalse(action('unload')[0]['loaded'])
            self.assertTrue(action('load')[0]['loaded'])
            graph['diagnostics'].append('replacement')
            replacement = self.publish(graph)
            self.assertNotEqual(generation, replacement)
            self.assertFalse(action('unload')[0]['loaded'])
            self.exchange(sessions, resources('status'), generation, 'generation_mismatch')
            self.assertFalse(action('status', replacement)[0]['loaded'])
            self.assertTrue(action('load', replacement)[0]['loaded'])

    def test_corrupt_flow_retry(self):
        generation = self.publish(self.flow_graph())
        digest = json.loads(self.manifest.read_bytes())['flows']['digest']
        path = self.library / 'objects' / f'{digest}.flows.json.zst'
        original = path.read_bytes()
        damaged = bytes([original[0] ^ 1]) + original[1:]
        path.write_bytes(damaged)
        with self.paired_sessions() as sessions:
            status = self.exchange(sessions, dict(kind='status'), generation)
            self.assertEqual(status['nodes'], 2)
            self.exchange(sessions, resources('load'), generation, 'flows_unavailable')
            self.assertFalse(self.exchange(sessions, resources('status'), generation)[0]['loaded'])
            self.exchange(sessions, dict(kind='neighbors', symbol='a'), generation)
            path.write_bytes(original)
            self.assertTrue(self.exchange(sessions, resources('load'), generation)[0]['loaded'])
            # After loading, only an explicit release should make corruption
            # visible to a second flow read in the same generation.
            path.write_bytes(damaged)
            self.exchange(sessions, dict(kind='flow', symbol='a'), generation)
            self.exchange(sessions, resources('unload'), generation)
            self.exchange(sessions, expansion(), generation, 'flows_unavailable')
            self.assertFalse(self.exchange(sessions, resources('status'), generation)[0]['loaded'])
            replacement = path.with_suffix('.repaired')
            replacement.write_bytes(original)
            replacement.replace(path)
            self.exchange(sessions, expansion(), generation)
            self.assertTrue(self.exchange(sessions, resources('status'), generation)[0]['loaded'])

    def test_portable_flow_without_secondary_checkout(self):
        graph = self.flow_graph()
        other = self.root / 'secondary'
        other.mkdir()
        graph['nodes'][1]['file'] = '@lib/b.rs'
        graph['architecture']['files'][1]['file'] = '@lib/b.rs'
        graph['flow_inventory']['functions'][1]['file'] = '@lib/b.rs'
        generation = self.publish(graph, roots=[['lib', str(other)]])
        with self.paired_sessions() as sessions:
            self.assertTrue(self.exchange(sessions, resources('load'), generation)[0]['loaded'])
            self.exchange(sessions, dict(kind='flow', symbol='a'), generation)
            self.exchange(sessions, dict(kind='flow', symbol='b'), generation, 'invalid_flows')
            self.exchange(sessions, dict(kind='snapshot'), generation, 'invalid_graph')
            expanded = self.exchange(sessions, expansion(), generation)
            self.assertEqual(expanded['sources'][1]['owner']['file'], '@lib/b.rs')

    def test_unavailable_flows(self):
        generation = self.publish(self.graph())
        for symbol in ('a', 'unknown'):
            self.assertEqual(self.compare(dict(kind='flow', symbol=symbol), generation)['error']['code'],
                             'flow_unavailable')
        graph = self.flow_graph()
        graph['architecture']['files'].pop()
        generation = self.publish(graph)
        for query in (dict(kind='flow', symbol='b'), expansion(symbol='b', selections=[])):
            self.assertEqual(self.compare(query, generation)['error']['code'], 'source_unavailable')
        stopped = self.compare(expansion(), generation)['result']
        self.assertEqual(stopped['occurrences'][1]['outcome']['reason']['kind'], 'unavailable')
        self.assertEqual(len(stopped['sources']), 1)

    def test_escaped_response_budget(self):
        # The source fits 16 MiB, but each control character needs six JSON
        # bytes. Only real response encoding can prove the 24 MiB wire cap.
        graph = self.flow_graph()
        graph['architecture']['files'][0]['content'] += '\x01' * (4 * 1024 * 1024)
        generation = self.publish(graph)
        reply = self.compare(expansion(selections=[]), generation)
        self.assertEqual(reply['error']['code'], 'response_too_large')
        self.assertLess(len(json.dumps(reply).encode()), 1024)
