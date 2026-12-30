"""Only saved graphs exercise CLI evidence offsets and Rust desktop layout together."""
import unittest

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
        self.assertTrue(matches['hits'])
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
