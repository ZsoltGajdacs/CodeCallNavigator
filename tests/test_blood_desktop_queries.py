"""Only real persistent desktop sessions can detect cross-request binding mistakes.

Use the independent one-shot CLI as the wire oracle, including results too
large for the ordinary selection cap. Neither fixture reads the graph store.
"""
from contextlib import contextmanager, ExitStack
import json
import subprocess
import tempfile
import unittest

from blood_saved_query import SavedQuery
from test_blood_snapshots import SnapshotFixture


class DesktopSessions:
    @contextmanager
    def desktop_sessions(self, roots=()):
        self.expected = None
        self.roots = list(roots)
        self.successes = set()
        self.sessions = []
        with ExitStack() as stack:
            for engine in (self.reference, self.engine):
                errors = stack.enter_context(tempfile.TemporaryFile())
                command = [self.probe.with_name('desktop-probe'), engine, self.project]
                if roots:
                    command.append(json.dumps(roots))
                process = stack.enter_context(subprocess.Popen(
                    command, cwd=self.root, env=self.env, stdin=subprocess.PIPE,
                    stdout=subprocess.PIPE, stderr=errors))
                self.sessions.append((engine, process))
                stack.callback(self.close_desktop, process, errors)
            yield

    def close_desktop(self, process, errors):
        try:
            output, _ = process.communicate(timeout=15)
        except subprocess.TimeoutExpired:
            process.kill()
            process.communicate()
            raise
        errors.seek(0)
        self.assertEqual((process.returncode, output), (0, b''), errors.read(4096))

    def checked_result(self, kind, value):
        if kind == 'freshness':
            value = value.copy()
            self.assertGreaterEqual(value.pop('verification_milliseconds'), 0)
        return value

    def desktop_query(self, kind, *, error=None, **fields):
        query = dict(kind=kind, **fields)
        request = self.request(query, self.expected, self.roots)
        line = json.dumps(query).encode() + b'\n'
        replies = []
        for engine, process in self.sessions:
            context = (str(engine), query)
            oracle = self.once(engine, request)
            process.stdin.write(line)
            process.stdin.flush()
            actual = self.read_response(process)
            if error:
                self.assertEqual(oracle['error']['code'], error, context)
                self.assertEqual(actual['error']['code'], error, context)
                self.assertTrue(actual['error']['message'].strip(), context)
                self.assertIsNone(actual['result'], context)
                continue
            self.assertIsNone(oracle['error'], context)
            self.assertIsNone(actual['error'], context)
            self.assertEqual(actual['generation'], oracle['generation'], context)
            result = self.checked_result(kind, actual['result'])
            self.assertEqual(result, self.checked_result(kind, oracle['result']), context)
            replies.append((actual['generation'], result))
        if error:
            return
        self.assertEqual(*replies, msg=kind)
        generation, result = replies[0]
        self.successes.add(kind)
        if kind == 'snapshot':
            self.assertIsNotNone(generation)
            self.expected = generation
        return result


class DesktopQueries(DesktopSessions, SavedQuery, unittest.TestCase):
    def test_complete_render_inspection_and_generation_replacement(self):
        # One filtered edge distinguishes true snapshot indices from result
        # positions. The remaining 6,001 cross the CLI's bounded selection cap.
        graph = self.graph()
        edge, = graph['edges']
        graph['edges'] = [dict(edge, certainty='possible', provenance=f'site-{i:04}') for i in range(6002)]
        graph['edges'][3000]['certainty'] = 'direct'
        generation = self.publish(graph)
        linked = self.root / 'linked'
        linked.mkdir()
        file = linked / 'helper.rs'
        file.write_text('fn helper() {}\n')
        with self.desktop_sessions([['lib', str(linked)]]):
            self.assertEqual(self.desktop_query('live_source', path=str(file))['content'], file.read_text())
            snapshot = self.desktop_query('snapshot')
            self.assertEqual(self.expected, generation)
            offsets = [i for i, row in enumerate(snapshot['edges']) if row['certainty'] == 'possible']
            self.assertEqual(offsets, list(range(1, 6002)))
            settings = dict(version=2, relationship_kinds=['call'], target_resolutions=['possible'])
            selection = dict(kind='overview')
            bounded = self.desktop_query('selection', selection=selection, filter=settings)
            self.assertTrue(bounded['truncated'])
            self.assertEqual((len(bounded['edges']), bounded['omitted_edges']), (6000, 1))
            complete = self.desktop_query('render_selection', selection=selection, filter=settings)
            self.assertFalse(complete['truncated'])
            self.assertEqual(complete['snapshot_nodes'], [0, 1])
            inspected = self.desktop_query('inspect', symbol='a', filter=settings)
            for view, key in ((complete, 'edges'), (inspected, 'relationships')):
                self.assertEqual(view['snapshot_edges'], offsets)
                self.assertEqual([row['provenance'] for row in view[key]],
                                 [snapshot['edges'][i]['provenance'] for i in offsets])
            self.desktop_query('symbol', symbol='absent', error='symbol_missing')
            self.assertEqual(self.desktop_query('symbol', symbol='a')['label'], 'Alpha')
            graph['diagnostics'].append('replaced')
            replacement = self.publish(graph)
            self.assertNotEqual(replacement, generation)
            self.desktop_query('status', error='generation_mismatch')
        with self.desktop_sessions():
            self.desktop_query('snapshot')
            self.assertEqual(self.expected, replacement)
            self.desktop_query('live_source', path=str(file), error='outside_project')


class DesktopOperations(DesktopSessions, SnapshotFixture, unittest.TestCase):
    def revision_queries(self, baseline):
        self.desktop_query('snapshot_status', revision='HEAD')
        self.desktop_query('git_comparison_changes', base='HEAD', head='WORKTREE', selection=dict(kind='list'))
        preview = self.desktop_query('impact_preview', base='HEAD', base_snapshot=baseline)
        self.assertTrue(preview['records'])

    def graph_queries(self):
        self.desktop_query('status')
        self.desktop_query('freshness', observation_version=1)
        self.desktop_query('explorer', path=str(self.project), limit=2)
        self.desktop_query('live_source', path=str(self.source))
        self.desktop_query('architecture', selection='React')
        for operation in ('entry_points', 'invocation_boundaries', 'architecture_boundaries'):
            self.desktop_query(operation, selection=dict(kind='overview'))
        for operation in ('selection', 'render_selection'):
            self.desktop_query(operation, selection=dict(kind='overview'))
        hits = self.desktop_query('search', text='run', category='methods')['hits']
        hit, = hits
        symbol = hit['target']['symbol']
        for operation in ('symbol', 'neighbors', 'inspect'):
            self.desktop_query(operation, symbol=symbol)
        source = self.desktop_query('source', symbol=symbol, origin='analyzed')
        self.assertIn('+ 42', source['content'])
        self.assertFalse(self.desktop_query('flow_resources', action='status')['loaded'])
        self.desktop_query('flow', symbol=symbol)
        self.desktop_query('flow_expansion', symbol=symbol, expansion_version=1, selections=[])
        released = self.desktop_query('flow_resources', action='unload')
        self.assertEqual((released['loaded'], released['retained_bytes']), (False, 0))

    def comparison_queries(self, baseline):
        endpoints = dict(base='HEAD', head='WORKTREE', base_snapshot=baseline)
        comparison = self.desktop_query('compare', **endpoints)
        self.assertFalse(comparison['graph_equal'])
        self.desktop_query('flow_comparison', **endpoints, selection=dict(kind='catalog'))
        listing = self.desktop_query('comparison_changes', **endpoints, selection=dict(kind='list'))
        owner = next(row for row in listing['changes'] if row['kind'] == 'class' and row['name'] == 'Entry')
        detail = dict(endpoints, id=owner['id'], expected_comparison=listing['comparison_id'])
        graph = self.desktop_query('class_flow_comparison', **detail)['graph']
        entry = next(node for node in graph['nodes'] if node['name'] == 'Entry')
        preview = self.desktop_query('class_comparison_source', **detail, node=entry['id'], side='after')
        self.assertIn('+ 42', json.dumps(preview['source']))

    def test_all_capability_operations_on_compiler_snapshots(self):
        # Two real publications provide matching symbols, class evidence,
        # source, flow ownership and exact comparison addresses in one library.
        original = ('class Leaf { static value(): number { return 7; } }\n'
                    'export class Entry { static run(): number { return Leaf.value(); } }\n'
                    'export class Caller { static start(): number { return Entry.run(); } }\n')
        self.source.write_text(original)
        (self.project / '.git/info/exclude').write_text('node_modules/\n')
        self.git('commit', '-qam', 'Desktop calls')
        baseline = self.serve(self.base)[-1]['retention']['snapshot']
        self.source.write_text(original.replace('return Leaf.value();', 'return Leaf.value() + 42;'))
        generation = self.serve(self.base)[-1]['digest']
        with self.desktop_sessions():
            self.revision_queries(baseline)
            self.desktop_query('snapshot')
            self.assertEqual(self.expected, generation)
            self.graph_queries()
            self.comparison_queries(baseline)
        for engine in (self.reference, self.engine):
            caps = json.loads(subprocess.check_output([engine, 'capabilities'], cwd=self.root,
                                                      env=self.env, timeout=20))
            self.assertEqual(self.successes, set(caps['operations']))
