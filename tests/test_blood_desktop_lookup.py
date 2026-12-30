"""Exercise lookup against real pinned desktop sessions and the one-shot Rust CLI.

The wire boundary is necessary to distinguish a complete search from the
filtered rendered page, verify root rebinding, and keep parallel edge offsets.
"""
import json
import subprocess
import unittest

from blood_saved_query import SavedQuery


class DesktopLookup(SavedQuery, unittest.TestCase):
    def lookup_graph(self):
        graph = self.graph()
        root, linked = graph['nodes']
        root.update(label='RootEntry', signature='RootEntry()', container='Root')
        linked.update(label='LinkedMethod', signature='LinkedMethod()', container='External',
                      file='@lib/linked.rs', line=1)
        graph['entry_points'] = dict(framework_entries=['a'], candidates=['a'], application_starts=[])
        edge, = graph['edges']
        fact = dict(rule='reference', version=1, semantics='reference', supporting_symbols=['b'],
                    invocation=dict(file=root['file'], line=1), registration=dict(file=linked['file'], line=1),
                    qualifiers={'source': 'linked'})
        graph['edges'].append(dict(edge, kind='reference', certainty='possible', provenance='alias',
                                   evidence=[fact]))
        # Deliberately reverse input identities. Every page includes equal
        # labels and signatures from distinct owners, with one hidden method.
        for i in reversed(range(64)):
            key = f'clone-{i:02}'
            graph['nodes'].append(dict(root, id=key, label='Clone', signature='Clone()',
                                       container=f'Owner{i:02}', is_test=(i == 42)))
            graph['edges'].append(dict(edge, to=key))
            graph['edges'].append(dict(edge, **{'from': key, 'to': 'a'}))
        graph['nodes'].extend([
            dict(root, id='hidden', file='@repo/hidden.rs', label='HiddenMethod',
                 signature='HiddenMethod()', container='HiddenContainer', is_test=True),
            dict(root, id='generated', file='@repo/hidden.rs', label='Generated',
                 signature='Generated()', container='HiddenContainer', is_generated=True),
        ])
        return graph

    def test_paged_search_reveal_and_inspect_linked_snapshot(self):
        linked = self.root / 'linked ü'
        linked.mkdir()
        (linked / 'linked.rs').write_text('fn LinkedMethod() {}\n')
        (self.project / 'main.rs').write_text('fn RootEntry() {}\n')
        (self.project / 'hidden.rs').write_text('fn HiddenMethod() {}\n')
        roots = [['lib', str(linked)]]
        generation = self.publish(self.lookup_graph(), roots=roots)

        def oracle(kind, **fields):
            request = self.request(dict(kind=kind, **fields), generation, roots)
            response = self.once(self.reference, request)
            self.assertIsNone(response['error'])
            return response['result']

        matches = oracle('search', text='clone', category='methods', limit=200)
        symbols = [hit['target']['symbol'] for hit in matches['hits']]
        self.assertEqual(len(symbols), 64)
        facts = oracle('inspect', symbol='a')
        self.assertGreater(len(facts['incoming']), 60)
        self.assertGreater(len(facts['outgoing']), 60)
        for engine in (self.reference, self.engine):
            with self.subTest(engine=engine.name):
                result = subprocess.run(
                    [self.probe.with_name('desktop-probe'), 'lookup', engine, self.project, linked],
                    env=self.env, cwd=self.root, stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
                self.assertEqual(result.returncode, 0, (result.stderr[:1000], result.stdout[:1000]))
                report = json.loads(result.stdout)
                self.assertEqual(report['generation'], generation)
                self.assertEqual(report['symbols'], symbols)
                self.assertEqual(report['hidden'], ['clone-42'])
                self.assertEqual(report['pages'], [30, 30, 4])
                self.assertEqual(report['entry'], ['a', 'b'])
                self.assertEqual(report['linked'], str(linked / 'linked.rs'))
                self.assertEqual(report['incoming'], facts['incoming'])
                self.assertEqual(report['outgoing'], facts['outgoing'])
                self.assertEqual(report['offsets'], facts['snapshot_edges'])
                self.assertEqual(report['sites'], [r['provenance'] for r in facts['relationships']])
                self.assertEqual([r['to'] for r in report['parallel']], ['b', 'b'])
                relation, = [r for r in report['parallel'] if r['provenance'] == 'alias']
                expected, = [r for r in facts['relationships'] if r['provenance'] == 'alias']
                self.assertEqual(relation['classification'], expected['classification'])
                self.assertEqual(relation['certainty'], 'possible')
                evidence, = relation['evidence']
                self.assertEqual(evidence['registration']['file'], report['linked'])
                self.assertEqual(evidence['invocation']['file'], str(self.project / 'main.rs'))
                self.assertEqual(evidence['supporting_symbols'], ['b'])
                self.assertEqual(evidence['qualifiers'], {'source': 'linked'})
