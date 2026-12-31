"""Only saved graphs exercise CLI evidence offsets and Rust desktop layout together."""
import json
import unittest

from blood_inference import InferenceFixture
from blood_saved_query import SavedQuery
import test_blood_desktop_projection as projection
import test_blood_query_boundaries as boundaries


def entries(**kwargs):
    return dict(navigation=dict(view='EntryPoints', **kwargs))


def calls(**kwargs):
    return dict(navigation=dict(view='Boundaries', boundary_style=dict(kind='calls'), **kwargs))


class DesktopConnections(SavedQuery, unittest.TestCase):
    reports = projection.DesktopProjection.reports
    region_graph = boundaries.BoundaryQueries.region_graph

    def raw(self, op):
        reply = self.once(self.reference, self.request(op, self.generation))
        self.assertIsNone(reply['error'])
        return reply['result']

    def pages(self, *requests):
        results = []
        for engine in (self.reference, self.engine):
            command = [self.probe.with_name('desktop-probe'), 'projection', engine,
                       self.project, self.generation]
            rows = self.reports(command, requests)
            self.assertEqual(len(rows), len(requests))
            for request, row in zip(requests, rows, strict=True):
                self.assertNotIn('error', row, (request, row.get('error')))
            results.append(rows)
        self.assertEqual(*results)
        return results[0]

    def compare_geometry(self, actual, rust):
        for field in ('bundles', 'routes', 'totals'):
            self.assertEqual(actual[field], rust[field])
        for field in ('endpoints', 'points', 'labels'):
            self.compare_coordinates(field, actual[field], rust[field])

    def compare_coordinates(self, field, actual, expected):
        if isinstance(expected, list):
            self.assertEqual(len(actual), len(expected), (field, actual, expected))
            for a, b in zip(actual, expected, strict=True):
                self.compare_coordinates(field, a, b)
        elif isinstance(expected, str):
            self.assertEqual(actual, expected, field)
        else:
            self.assertAlmostEqual(actual, expected, delta=0.01, msg=(field, actual, expected))

    def test_complete_canvases(self):
        self.generation = self.publish(self.region_graph())
        snapshot = self.raw(dict(kind='snapshot'))
        queries = [self.raw(dict(kind=op, selection=dict(kind='overview')))
                   for op in ('entry_points', 'invocation_boundaries')]
        rust = self.probe.parents[1] / 'release/examples/desktop_projection_reference'
        expected = self.reports([rust], [snapshot, dict(entries=queries[0]), dict(invocation=queries[1])])
        entry, invocation, selected, automatic = self.pages(
            entries(), calls(), dict(calls(), selected='route-0'), dict(navigation=dict(view='Boundaries')))
        self.assertEqual({e['symbol']: e['start'] for e in entry['entries']}, {'jobs': True, 'web': False})
        self.assertEqual(invocation['template'], 'map')
        self.assertEqual(invocation['endpoints'], automatic['endpoints'])
        self.assertTrue(automatic['report'] or automatic['details'])
        self.assertTrue(selected['inspector'])
        self.assertEqual(selected['selected_pairs'], expected[1]['routes'][0])
        self.assertIn('isolated', [e[0] for e in invocation['endpoints']])
        for page, oracle in zip((entry, invocation), expected, strict=True):
            self.assertEqual(page['areas'], oracle['areas'])
            view = page['projection']
            self.assertEqual(view['nodes'], oracle['projection']['nodes'])
            self.assertEqual([edge[5] for edge in view['edges']], oracle['offsets'])
            self.assertEqual([edge[:5] for edge in view['edges']], oracle['projection']['edges'])
        self.compare_geometry(invocation, expected[1])

    def test_catalog_witness_and_gateway(self):
        self.generation = self.publish(self.region_graph())
        gateway = dict(build=str(self.project / 'Cargo.toml'), project='demo', container='gateway')
        listing = ['Listing', 'Listing']
        matches, roots, regions, detail = self.pages(
            dict(entries(), search='store'), dict(entries(connection_modes=listing), count=1),
            calls(connection_modes=listing), calls(boundary_gateway=gateway, depth=2))
        self.assertCountEqual(matches['hits'], [
            ['web', ['web', 'gateway', 'store'], False],
            ['jobs', ['jobs', 'gateway', 'store'], True],
        ])
        symbol, witness, _ = matches['hits'][0]
        self.assertEqual(witness[0], symbol)
        focus, = self.pages(entries(entry_point=symbol, entry_witness=witness, depth=2))
        self.assertIn(symbol, [row[0] for row in focus['projection']['nodes']])
        self.assertEqual(len(roots['rows']), 2)
        self.assertEqual(sum(row[1] for row in roots['rows']), 1)
        self.assertTrue(any(row[1] for row in regions['rows']))
        self.assertEqual(len(detail['areas']), 1)
        self.assertIn('gateway', detail['areas'][0][0])

    def test_large_catalog_and_neighborhood(self):
        graph = self.graph()
        roots = [f'root-{i:02}' for i in range(52)]
        leaves = [f'leaf-{i:02}' for i in range(14)]
        graph['nodes'] = [dict(graph['nodes'][0], id=k, label=k, signature=k+'()', container=k)
                          for k in roots + ['hub'] + leaves]
        graph['edges'] = [dict(graph['edges'][0], **{'from': a, 'to': b})
                          for a, b in [(roots[0], 'hub')] + [('hub', k) for k in leaves]]
        graph['entry_points'] = dict(framework_entries=roots, application_starts=[], candidates=roots)
        self.generation = self.publish(graph)
        gateway = dict(build=str(self.project / 'Cargo.toml'), project='demo', container='hub')
        listing, first, last = self.pages(
            dict(entries(connection_modes=['Listing', 'Overview']), first=49, count=2),
            calls(boundary_gateway=gateway), calls(boundary_gateway=gateway, page=12))
        self.assertEqual(len(listing['rows']), len(roots))
        self.assertEqual([i for i, row in enumerate(listing['rows']) if row[1]], [49, 50])
        self.assertEqual(first['projection']['pages'], 2)
        self.assertEqual(last['page'], 1)
        self.assertEqual(len(first['areas'][0][2]), 13)
        self.assertEqual(len(last['areas'][0][2]), 3)

    def test_saved_architecture_roles(self):
        graph = self.graph()
        graph['nodes'][0].update(file='@repo/shell/main.rs', container='Controller')
        graph['nodes'][1].update(file='@repo/core/domain.rs', container='Domain')
        target = dict(path='@repo/Cargo.toml', kind='cargo', language='rust')
        graph['analysis'] = dict(version=1, roots=['repo'], inputs=[], limitations=[],
                                 engine_versions='{}', targets=[target['path']],
                                 selection=dict(version=1, complete=True, targets=[target]),
                                 functional_core=dict(status='declared', core=['core'], shell=['shell']))
        self.generation = self.publish(graph)
        style = dict(kind='explicit', style='functional_core_imperative_shell')
        nav = dict(view='Boundaries', boundary_style=style)
        canvas, listing = self.pages(dict(navigation=nav), dict(navigation=dict(
            nav, connection_modes=['Overview', 'Listing'])))
        self.assertEqual(canvas['template'], 'shell')
        self.assertEqual(len(canvas['areas']), 2)
        self.assertEqual(len(canvas['roles']), 2)
        self.assertTrue(all(role[0] for role in canvas['roles']))
        self.assertEqual(len(listing['rows']), 2)
        group = listing['rows'][0][0].removeprefix('architecture-group-')
        detail, = self.pages(dict(navigation=dict(nav, architecture_group=group)))
        self.assertTrue(detail['projection']['nodes'])


class CompilerEntries(InferenceFixture, unittest.TestCase):
    reports = projection.DesktopProjection.reports
    pages = DesktopConnections.pages

    def next_project(self, path):
        target = self.web('export function uncalledHelper() { return 7; }')
        self.write('web/src/app/about/page.tsx', 'export default function About(){return null}')
        self.write('web/src/destination.ts', 'export function finish(): number { return 9; }')
        # TypeScript uses file containers. The route has 14 distinct direct
        # callees, only one of which reaches destination beyond the witness cap.
        chain = ["import {finish} from './destination';"]
        chain.extend(f'function step{i}(): number {{ return step{i+1}(); }}' for i in range(65))
        chain.append('function step65(): number { return finish(); }')
        imports, calls = [], []
        prefix = '../' * (1 + len(path.split('/')))
        for i in range(14):
            name = f'leaf{i:02}'
            value = 'step0()' if i == 0 else str(i)
            body = [f'export function {name}(): number {{ return {value}; }}']
            self.write(f'web/src/{name}.ts', '\n'.join(chain + body if i == 0 else body))
            imports.append(f"import {{{name}}} from '{prefix}{name}';")
            calls.append(f'{name}()')
        imports.append('export function GET(): number { return ' + ' + '.join(calls) + '; }')
        self.write(f'web/src/app/{path}/route.ts', '\n'.join(imports))
        return target

    def test_next_routes_and_witnesses(self):
        # A compiler-backed publication is needed to exercise actual route
        # aliases, method identities and file containers through both readers.
        path = 'api/' + 'long-segment-' * 8 + 'reports/monthly'
        self.analyze([self.next_project(path)])
        graph = self.paired(dict(kind='snapshot'))
        self.generation = self.events[1]['digest']
        ids = {n['label']: n['id'] for n in graph['nodes']}
        self.assertIn(ids['uncalledHelper'], graph['entry_points']['candidates'])
        listing = entries(connection_modes=['Listing', 'Overview'])
        label = f'GET/HEAD /{path}'
        queries = (label, 'GET', 'leaf13.ts', 'destination.ts', 'uncalledHelper')
        overview, catalog, route, handler, leaf, deep, empty = self.pages(
            entries(), listing, *(dict(entries(), search=text) for text in queries))
        self.assertEqual({row['symbol'] for row in overview['entries']}, {ids['GET'], ids['About']})
        self.assertCountEqual(catalog['entries'], overview['entries'])
        http, = [e for e in catalog['entries'] if e['routes']]
        self.assertEqual((http['label'], http['routes']), (label, [label]))
        self.assertFalse(http['start'])
        framework, = [e for e in catalog['entries'] if not e['routes']]
        self.assertTrue(framework['detail'].startswith('Framework · '))
        self.assertFalse(framework['start'])
        preview = catalog['previews'][ids['GET']]
        view = preview['projection']
        self.assertEqual((view['omitted_nodes'], view['omitted_edges']), (2, 2))
        self.assertEqual(len(view['nodes']), 13)
        self.assertEqual(len(view['edges']), 12)
        self.assertEqual(preview['cards'], 13)
        self.assertEqual(preview['links'], 12)
        self.assertGreater(preview['height'], preview['width'])
        for page in (route, handler):
            self.assertEqual(page['hits'], [[ids['GET'], [], False]])
        self.assertEqual(empty['hits'], [])
        self.assertTrue(empty['complete'])
        self.assertEqual(leaf['hits'], [[ids['GET'], [ids['GET'], ids['leaf13']], False]])
        self.assertTrue(leaf['complete'])
        (symbol, witness, possible), = deep['hits']
        self.assertFalse(possible)
        self.assertFalse(deep['complete'])
        self.assertEqual(deep['truncated'], [True])
        self.assertEqual(witness, [ids['GET'], ids['leaf00']] + [ids[f'step{i}'] for i in range(63)])
        focused, = self.pages(entries(entry_point=symbol, entry_witness=witness, depth=1))
        self.assertEqual(focused['projection']['focus_keys'], [ids['GET']])
        counts = {n[1]: n[2] for n in focused['projection']['nodes']}
        self.assertEqual(counts['src/leaf13.ts'], 1)
        self.assertEqual(counts['src/leaf00.ts'], len(witness) - 1)
        self.assertNotIn('src/destination.ts', counts)
        self.check_legacy_graph(graph, listing)

    def check_legacy_graph(self, graph, listing):
        # Current compilers always emit entry metadata. Round-trip a structural
        # copy of the real graph as a legacy artifact without either metadata source.
        nodes = graph['nodes']
        edges = [dict(edge, **{k: nodes[edge[k]]['id'] for k in ('from', 'to')})
                 for edge in graph['edges']]
        self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(self.library)
        structural = dict(nodes=nodes, edges=edges, roots=['@repo/'], diagnostics=[])
        portable = json.dumps(structural, ensure_ascii=False).replace(str(self.project) + '/', '@repo/')
        self.generation = self.publish(json.loads(portable))
        overview, catalog, search = self.pages(entries(), listing, dict(entries(), search='GET'))
        for page in (overview, catalog, search):
            self.assertEqual(page['message'], 'Refresh the graph to collect entry-point metadata.')
            self.assertFalse(page['rows'] or page['hits'] or page['projection']['nodes'])
