"""Compare complete Rust desktop projections with Blood over real CLI snapshots.

Only saved, canonicalized graph inputs expose mismatches between original
edge offsets, CLI membership, grouped identities and post-group page limits.
"""
import json
import subprocess
import unittest

from blood_saved_query import SavedQuery


def compact(value):
    return json.dumps(value, separators=(',', ':'), ensure_ascii=False)


def node(index, container, project='demo', **extra):
    name = f'm{index:04}'
    return dict(id=name, project=project, build='@repo/Cargo.toml', language='rust',
                kind='method', label=name, signature=f'{container}.{name}()', namespace='demo',
                container=container, file=f'@repo/src/{container}.rs', line=index + 1,
                is_test=False, is_generated=False) | extra


def link(source, target, certainty='direct', count=1, site='compiler'):
    return {'from': f'm{source:04}', 'to': f'm{target:04}', 'kind': 'call',
            'certainty': certainty, 'count': count, 'provenance': site}


class DesktopProjection(SavedQuery, unittest.TestCase):
    def load(self, nodes, edges, **facts):
        self.generation = self.publish(dict(nodes=nodes, edges=edges, roots=['@repo/'], diagnostics=[], **facts))
        reply = self.once(self.reference, self.request({'kind': 'snapshot'}, self.generation))
        self.assertIsNone(reply['error'])
        self.snapshot = reply['result']
        self.by_id = {n['id']: n for n in self.snapshot['nodes']}

    def group(self, symbol, kind):
        item = self.by_id[symbol]
        fields = [kind, item['build'], item['project']]
        if kind == 'class':
            fields.append(item['container'])
        return compact(fields)

    def reports(self, command, records):
        data = ''.join(compact(record) + '\n' for record in records)
        result = subprocess.run(command, input=data.encode(), capture_output=True,
                                env=self.env, cwd=self.root, timeout=120)
        self.assertEqual(result.returncode, 0, (result.stderr[:1200], result.stdout[-800:]))
        return [json.loads(row) for row in result.stdout.splitlines()]

    def compare_views(self, cases):
        rust = self.probe.parents[1] / 'release/examples/desktop_projection_reference'
        expected = self.reports([rust], [self.snapshot, *cases.values()])
        self.assertEqual(len(expected), len(cases))
        requests = [dict(navigation=nav, grouping='hierarchy') for nav in cases.values()]
        for engine in (self.reference, self.engine):
            command = [self.probe.with_name('desktop-probe'), 'projection', engine,
                       self.project, self.generation]
            actual = self.reports(command, requests)
            self.assertEqual(len(actual), len(expected))
            for name, view, oracle in zip(cases, actual, expected, strict=True):
                with self.subTest(case=name, engine=engine):
                    self.check_offsets(view)
                    # Rust desktop aggregation does not retain original offsets.
                    view['edges'] = [edge[:5] for edge in view['edges']]
                    for field, value in oracle.items():
                        if isinstance(value, list):
                            self.assertEqual(len(view[field]), len(value), field)
                            for i, row in enumerate(value):
                                self.assertEqual(view[field][i], row, (field, i))
                        else:
                            self.assertEqual(view[field], value, field)
        return dict(zip(cases, expected, strict=True))

    def check_offsets(self, view):
        used = set()
        snapshot = self.snapshot
        for source, target, total, kind, resolution, indices in view['edges']:
            self.assertTrue(indices)
            self.assertEqual(kind, 'call')
            represented = 0
            for index in indices:
                self.assertGreaterEqual(index, 0)
                self.assertNotIn(index, used)
                used.add(index)
                edge = snapshot['edges'][index]
                represented += edge['count']
                self.assertEqual(resolution, {'dispatch': 'virtual_dispatch'}.get(edge['certainty'], edge['certainty']))
                for endpoint, card in (('from', source), ('to', target)):
                    member = snapshot['nodes'][edge[endpoint]]['id']
                    key = view['nodes'][card][0]
                    if key != member:
                        self.assertIn(key, (self.group(member, 'project'), self.group(member, 'class')))
            self.assertEqual(represented, total)

    def test_graphviz_geometry_and_timeout(self):
        import math
        nodes = [node(i, f'C{i}') for i in range(5)]
        nodes.append(node(5, 'Generated', is_generated=True))
        files = []
        for item in nodes:
            item.update(language='java', build='@repo/service', file=f"@repo/service/src/{item['container']}.java")
            files.append({key: item[key] for key in ('language', 'build', 'project', 'file')})
        config = self.project / '.codecallnavigator/layers.yml'
        config.parent.mkdir(exist_ok=True)
        config.write_text('version: 1\nlanguages:\n  java:\n    layers:\n'
                          '      - name: Entry\n        matchers: [{suffix: C0}]\n')
        self.load(nodes, [link(0, 0), link(0, 1), link(0, 1, 'possible'), link(1, 2), link(2, 0)],
                  architecture=dict(version=1, files=files))
        expanded = [self.group('m0000', 'project')] + [self.group(n['id'], 'class') for n in nodes]
        nav = dict(expanded=expanded, filter=dict(version=2, include_tests=True,
                   relationship_kinds=['call'], target_resolutions=['direct', 'possible']))
        rust = self.probe.parents[1] / 'release/examples/desktop_projection_reference'
        expected, = self.reports([rust], [self.snapshot, dict(nav, geometry=True)])
        self.assertEqual(len(expected[1]), 5)
        self.assertEqual(len(expected[2]), 5)

        def compare(a, b):
            if isinstance(a, list):
                self.assertEqual(len(a), len(b), (a, b))
                for x, y in zip(a, b, strict=True):
                    compare(x, y)
            else:
                self.assertTrue(math.isclose(a, b, abs_tol=0.01), (a, b))

        for engine in (self.reference, self.engine):
            command = [self.probe.with_name('desktop-probe'), 'projection', engine,
                       self.project, self.generation]
            request = dict(navigation=nav, grouping='hierarchy', deadline=15000)
            normal, failed, recovered = self.reports(command, [request, dict(request, deadline=0), request])
            self.assertIsInstance(normal, list, normal)
            with self.subTest(engine=engine, geometry=(normal, expected)):
                compare(normal, expected)
            self.assertEqual(failed['error']['code'], 'timeout')
            self.assertEqual(normal, recovered)
            with self.subTest(engine=engine, scenario='navigation'):
                self.check_project_journey(command, rust)

    def check_project_journey(self, command, rust):
        # Replay against real layouts. A pure navigation test cannot catch a
        # stale hit index or a replaced camera after async projection adoption.
        project = self.group('m0000', 'project')
        first = self.group('m0000', 'class')
        steps = dict(
            loaded=['open'], panned=['pan'], children=['double', project],
            within=['double', first], classes=['back'], focused=['method', 'm0000'],
            deeper=['depth'], prior=['back'], restored=['forward'], start=['start'],
            next_method=['click', 'm0002'], end=['end'], path=['path'],
            reverse=['callers'], overview=['overview'], expanded=['expand', project],
            row=['method', 'm0000'], returned=['overview'], collapsed=['collapse'],
            generated=['include'], hidden_focus=['double', project],
            selected=['method', 'm0005'], filtered=['exclude'],
        )
        modes = ['Project', 'Class', 'Method', 'Namespace', 'Folder', 'File', 'Layer', 'Hierarchy']
        sequence = list(steps.values()) + [['group', mode] for mode in modes]
        states, = self.reports(command, [dict(journey=sequence)])
        self.assertIsInstance(states, list, states)
        actual = dict(zip(steps, states[:len(steps)], strict=True))
        # These extra grouping choices are Blood-only. Check their concrete
        # identities and membership against each engine's loaded snapshot.
        groups = dict(zip(modes, states[len(steps):], strict=True))
        self.assertEqual(groups['Hierarchy']['view'], actual['filtered']['view'])
        self.assertEqual(groups['Project']['view'], groups['Hierarchy']['view'])
        labels = {mode: {n[1]: n[2] for n in group['view']['nodes']} for mode, group in groups.items()}
        self.assertEqual(labels['Project'], {'demo': 5})
        self.assertEqual(labels['Class'], {f'C{i}': 1 for i in range(5)})
        self.assertEqual(labels['Method'], {f'm{i:04}': 1 for i in range(5)})
        self.assertEqual(labels['Namespace'], {'demo': 5})
        self.assertEqual(labels['Folder'], {'src': 5})
        self.assertEqual(labels['File'], {f'src/C{i}.java': 1 for i in range(5)})
        self.assertEqual(labels['Layer'], {'Entry': 1, 'Other': 4})
        navigation = {name: state['navigation'] for name, state in actual.items()}
        oracle = self.reports([rust], [self.snapshot, *navigation.values()])
        for name, expected in zip(steps, oracle, strict=True):
            view = actual[name]['view']
            self.check_offsets(view)
            view['edges'] = [edge[:5] for edge in view['edges']]
            self.assertEqual(view, expected, name)
        self.assertNotEqual(navigation['loaded']['camera'], navigation['panned']['camera'])
        self.assertEqual(navigation['children']['focus_target'], {'GroupChildren': project})
        self.assertEqual(navigation['within']['focus_target'], {'ClassMethods': first})
        self.assertEqual(actual['within']['back'], 2)
        self.assertEqual(navigation['children'], navigation['classes'])
        self.assertEqual(navigation['focused']['focus'], 'm0000')
        self.assertEqual(navigation['focused'], navigation['prior'])
        self.assertEqual(navigation['deeper'], navigation['restored'])
        self.assertEqual(navigation['deeper']['depth'], 2)
        self.assertEqual(navigation['focused']['camera']['zoom'], navigation['deeper']['camera']['zoom'])
        for name in ('children', 'within', 'focused', 'deeper', 'next_method'):
            x, y = actual[name]['center']
            self.assertAlmostEqual(x, 1200, places=3, msg=name)
            self.assertAlmostEqual(y, 750, places=3, msg=name)
        self.assertEqual(actual['start']['back'], actual['restored']['back'])
        self.assertEqual(actual['end']['back'], actual['next_method']['back'])
        self.assertEqual(navigation['next_method']['selected'], 'm0002')
        self.assertTrue(navigation['path']['show_path'])
        self.assertEqual([row[0] for row in actual['path']['view']['nodes']], ['m0000', 'm0001', 'm0002'])
        self.assertFalse(navigation['reverse']['show_path'])
        self.assertEqual(navigation['reverse']['direction'], 'Callers')
        self.assertEqual(navigation['returned']['expanded'], [project])
        self.assertEqual(navigation['collapsed']['expanded'], [])
        self.assertEqual(navigation['selected']['focus'], 'm0005')
        self.assertIsNone(navigation['filtered']['focus'])
        self.assertIsNone(navigation['filtered']['focus_target'])
        self.assertEqual(actual['filtered']['view']['hidden_nodes'], 1)

    def test_directed_focus_paths_and_group_expansion(self):
        # 1 is equidistant on both sides of 0. 2 is nearer on the outgoing
        # side. 5 is only reachable by reversing direction halfway through.
        nodes = [node(0, 'Client', visibility='public', container_visibility='internal'),
                 node(1, 'Client', visibility='private'), node(2, 'Service'),
                 node(3, 'Store', 'other'), node(4, 'Store', 'other'), node(5, 'Detached'),
                 node(6, 'Tests', is_test=True), node(7, 'Generated', is_generated=True)]
        edges = [link(0, 1, count=3), link(1, 0, count=4), link(0, 2), link(2, 1),
                 link(0, 2, count=6, site='second'), link(1, 2, 'dispatch'),
                 link(2, 3, 'possible'), link(3, 4), link(5, 3), link(6, 0), link(0, 7)]
        self.load(nodes, edges)
        first = self.group('m0000', 'project')
        second = self.group('m0003', 'project')
        client = self.group('m0000', 'class')
        classes = [first, second]
        expanded = classes + [self.group(f'm{i:04}', 'class') for i in (0, 2, 3, 5)]
        path = dict(show_path=True, path_from='m0000', path_to='m0004')
        direct = dict(version=2, relationship_kinds=['call'], target_resolutions=['direct'])
        cases = dict(
            projects={}, classes=dict(expanded=classes), methods=dict(expanded=expanded),
            callers=dict(expanded=expanded, direction='Callers'),
            visible=dict(expanded=expanded, filter=dict(include_tests=True, include_generated=True)),
            tied=dict(focus='m0000', depth=3), reverse=dict(focus='m0000', direction='Callers', depth=3),
            level=dict(focus_target={'Group': client}, depth=1),
            children=dict(focus_target={'GroupChildren': first}, depth=1),
            within=dict(focus_target={'ClassMethods': client}, depth=2),
            file=dict(focus_target={'FileClasses': self.by_id['m0000']['file']}, depth=1),
            path=path, absent=dict(path, filter=direct),
        )
        views = self.compare_views(cases)
        focus = views['tied']
        ranks = {n[0]: order[0] for n, order in zip(focus['nodes'], focus['ordering'], strict=True)}
        self.assertEqual((ranks['m0001'], ranks['m0002']), (-1, 1))
        self.assertNotIn('m0005', ranks)
        self.assertEqual(views['reverse'], focus)
        client_row = next(card for card in views['classes']['nodes'] if card[0] == client)
        self.assertEqual(client_row[6:], [['m0000', 'm0001'], 7])
        self.assertTrue(views['path']['nodes'])
        self.assertFalse(views['absent']['nodes'])

    def test_complete_aggregation_before_node_and_edge_pages(self):
        # Exactly 1,500 visible nodes and 6,000 distinct direct connectors.
        # Extra low-index links and one test-only leaf exceed both budgets.
        nodes = [node(i, 'Wide', is_test=i == 1500) for i in range(1501)]
        edges = []
        for i in range(1, 1500):
            edges.extend((link(0, i), link(i, 0), link(i, 1 + i % 1499), link(i, 1 + (i + 1) % 1499)))
        edges.extend(link(i, i + 3) for i in range(1, 5))
        edges.extend(link(i, i + 4, 'possible') for i in range(1, 12))
        edges.append(link(0, 1500))
        self.load(nodes, edges)
        project = self.group('m0000', 'project')
        expanded = [project, self.group('m0000', 'class')]
        all_nodes = dict(include_tests=True)
        direct = dict(version=2, relationship_kinds=['call'], target_resolutions=['direct'])
        overview = dict(expanded=expanded, filter=all_nodes)
        focus = dict(focus='m0000', filter=all_nodes, depth=1)
        views = self.compare_views(dict(
            exact=dict(expanded=expanded, filter=direct),
            grouped=dict(expanded=[project], filter=all_nodes),
            first=overview, next=dict(overview, page=1), centered=focus, pinned=dict(focus, page=1)))
        exact = views['exact']
        self.assertEqual((len(exact['nodes']), len(exact['edges']), exact['pages']), (1500, 6000, 1))
        self.assertEqual((exact['omitted_nodes'], exact['omitted_edges']), (0, 0))
        self.assertEqual(views['grouped']['collapsed_edges'], len(edges))
        self.assertEqual(views['grouped']['nodes'][0][2], len(nodes))
        self.assertEqual(len(views['first']['edges']), 6000)
        self.assertEqual(views['first']['omitted_edges'], len(edges) - 6000)
        self.assertEqual(len(views['next']['nodes']), 1)
        self.assertEqual(views['centered']['pages'], 2)
        self.assertEqual(len(views['pinned']['nodes']), 2)
        self.assertIn('m0000', [card[0] for card in views['pinned']['nodes']])
