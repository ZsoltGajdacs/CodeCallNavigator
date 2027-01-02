"""Only the two real executables can prove ordered graph results and exit behavior."""
import json
import os
from statistics import median
from pathlib import Path
import subprocess
import sys
import unittest

from verification.blood_build import blood_environment, compiler_cache

from verification.blood_parity import Observation, compare


GRAPH = b"""3
1 0 2 possible
0 1 1 direct
1 2 3 direct
0 1 4 dispatch
0 0 1 direct
"""
RESULT = (b'0 1 0 2 possible\n', b'1 0 1 1 direct\n',
          b'3 0 1 4 dispatch\n', b'4 0 0 1 direct\n')


class MutationChecks(unittest.TestCase):
    def test_detects_certainty_loss_link_loss_order_and_exit_changes(self):
        original = Observation(0, b''.join(RESULT))
        mutations = [Observation(0, original.output.replace(b'possible', b'direct')),
                     Observation(0, b''.join(RESULT[1:])),
                     Observation(0, b''.join(reversed(RESULT))),
                     Observation(0, b'')]
        for changed in mutations:
            with self.subTest(changed=changed), self.assertRaises(AssertionError):
                compare(original, changed)
        with self.assertRaises(AssertionError):
            compare(Observation(2, b''), Observation(0, b''))


def observe(executable, data):
    process = subprocess.run([executable], input=data, capture_output=True, timeout=30)
    if process.returncode not in (0, 2):
        raise AssertionError((process.returncode, process.stderr))
    return Observation(process.returncode, process.stdout)


class GraphParity(unittest.TestCase):
    def compare_graph(self, data, expected=None):
        build = Path(os.environ['CARGO_TARGET_DIR'])
        rust = observe(build / 'release/examples/incident', data)
        if expected is not None:
            self.assertEqual(expected, rust)
        for temperature in ('cold', 'warm'):
            with self.subTest(build=temperature):
                compare(rust, observe(build / temperature / 'probe', data))
        return rust

    def test_incident_edges(self):
        self.compare_graph(GRAPH, Observation(0, b''.join(RESULT)))
        self.compare_graph(b'3\n1 2 1 direct\n', Observation(0, b''))

    def test_invalid_graph_never_emits_a_prefix(self):
        for invalid in (b'3 2 1 direct\n', b'1 2 0 possible\n', b'0 1 1 unknown\n'):
            with self.subTest(edge=invalid):
                self.compare_graph(GRAPH + invalid, Observation(2, b''))

    def test_probe_transport(self):
        build = Path(os.environ['TMPDIR'])
        env = blood_environment(compiler_cache('test-transport'))
        subprocess.run(['blood', 'test', 'differential', '--frozen'],
                       cwd=build / 'probe-workspace', env=env, check=True)

    def test_symbol_owners_are_portable_and_order_independent(self):
        before = self.compare_graph(symbol_input('/first', symbols('/first')))
        self.assertEqual(before.status, 0)
        after = self.compare_graph(symbol_input('/second', reversed(symbols('/second'))))
        self.assertEqual(before, after)
        ids = json.loads(before.output)
        self.assertEqual(len(set(ids)), len(symbols('/first')))
        self.assertNotIn('/first', before.output.decode())
        self.assertIn(['csharp', '@repo/App.csproj', '@repo/Program.cs',
                       '@repo/App.csproj|[App]::Program::Start()'], [json.loads(i) for i in ids])

    def test_invalid_symbol_ownership(self):
        rows = symbols('/repo')
        missing = rows[-1][:-1] + ['']
        outside = rows[0].copy()
        outside[3] = '/other/Program.cs'
        collision = rows[0].copy()
        collision[1] = 'other-native'
        collision[8] = rows[0][1]
        for case in ([missing], [outside], [rows[0], collision], [rows[0], rows[0]]):
            with self.subTest(case=case):
                self.compare_graph(symbol_input('/repo', case), Observation(2, b''))


def symbol_input(root, rows):
    return json.dumps([[root], *rows], ensure_ascii=False).encode()


def symbols(root):
    return [
        ['csharp', root + '/App.csproj|[App]::Program::Start()', root + '/App.csproj',
         root + '/Program.cs', 'Program', 'method', 'Start', 'Start()', ''],
        ['rust', 'crate::entry', root + '/Cargo.toml', root + '/src/main.rs',
         'crate', 'function', 'entry', 'fn entry()', ''],
        ['java', 'Parser.parse(I)V', root + '/pom.xml', root + '/Parser.java',
         'Parser', 'method', 'parse', 'parse(int)', ''],
        ['java', 'Parser.parse(J)V', root + '/pom.xml', root + '/Parser.java',
         'Parser', 'method', 'parse', 'parse(long)', ''],
        ['typescript', 'source:10', root + '/tsconfig.json', root + '/app.ts',
         'App', 'method', 'parse', 'parse(x: "å")', ''],
        ['typescript', 'source:20', root + '/tsconfig.json', root + '/app.ts',
         'App', 'method', '<callback:1>', '() => void', 'owner:handler#1'],
        ['typescript', 'source:21', root + '/tsconfig.json', root + '/app.ts',
         'App', 'method', '<callback:2>', '() => void', 'owner:handler#2'],
    ]


def request(op, ids, links, **options):
    payload = dict(op=op, ids=ids, links=links, depth=2, node_limit=1500, edge_limit=6000,
                   render=False, direction='Both', start='z', target='c')
    payload.update(options)
    return json.dumps(payload, separators=(',', ':')).encode()


class SelectionParity(unittest.TestCase):
    def assert_selection(self, data, status=0):
        build = Path(os.environ['CARGO_TARGET_DIR'])
        rust = observe(build / 'release/examples/incident', data)
        self.assertEqual(rust.status, status)
        self.assertTrue(rust.output or status)
        compare(rust, observe(build / 'warm/probe', data))
        return json.loads(rust.output) if not status else None

    def test_graph_queries_match_rust(self):
        names = ['z', 'b', 'a', 'c', 'test', 'isolated']
        edges = [[0, 1], [1, 3], [0, 2], [2, 3], [2, 0], [3, 3], [0, 1], [1, 4], [1, 2]]
        for op in ('overview', 'file', 'class', 'path', 'neighbors', 'inspect', 'cycles', 'walk', 'entries'):
            with self.subTest(op=op):
                self.assert_selection(request(op, names, edges))
        for direction in ('Incoming', 'Outgoing', 'Both'):
            for depth in (0, 1, 3):
                with self.subTest(direction=direction, depth=depth):
                    self.assert_selection(request('walk', names, edges, direction=direction,
                                                  depth=depth, node_limit=3, edge_limit=2))
        self.assert_selection(request('overview', [], []))
        self.assert_selection(request('walk', names, edges, depth=65), 2)
        self.assert_selection(request('path', names, edges, start='missing'), 2)
        self.assert_selection(request('overview', names, edges, node_limit=0), 2)

    def test_complete_render_and_intrinsic_neighborhood_bounds(self):
        names = ['z'] + [f'n{i:04}' for i in range(1502)]
        edges = [[0, i] for i in range(1, len(names))] + [[0, 1]] * 6010
        complete = self.assert_selection(request('overview', names, edges, render=True))
        self.assertEqual((len(complete[0]), len(complete[1])), (1503, 7512))
        self.assert_selection(request('walk', names, edges, render=True))
        self.assert_selection(request('overview', names, edges, node_limit=15, edge_limit=10))

    def test_sparse_and_dense_traversal(self):
        # Whole-process peak memory and compiled traversal timings require the real binary.
        names = [str(i) for i in range(300)]
        for degree in (1, 20):
            links = [[i, (i + j + 1) % 300] for i in range(300) for j in range(degree)]
            result = self.assert_selection(request('walk', names, links, start='0'))
            expected = 30 * (len(result[0]) + len(result[1]))
            data = request('benchmark', names, links)
            for name, samples in paired_samples(data):
                for _, _, digest, peak in samples:
                    self.assertEqual(digest, expected)  # Every rotation has the same neighborhood.
                    self.assertGreater(peak, 0)
                index_ns, walk_ns, _, peak = map(median, zip(*samples))
                print(f'{name} nodes=300 edges={len(links)} index_ns={index_ns} '
                      f'walks=30 total_ns={walk_ns} peak_bytes={peak}', flush=True)


def paired_samples(data):
    # Alternate which executable runs first. No samples share a child process.
    root = Path(os.environ['CARGO_TARGET_DIR'])
    binaries = [('Rust', root / 'release/examples/incident'), ('Blood', root / 'warm/probe')]
    samples = {name: [] for name, _ in binaries}
    for _ in range(5):
        for name, executable in binaries:
            samples[name].append(measure(executable, data))
        binaries.reverse()
    return samples.items()


def measure(probe, data):
    # A fresh parent isolates RUSAGE_CHILDREN from previously completed probes.
    worker = """
import json, resource, subprocess, sys
p = subprocess.run([sys.argv[1]], input=sys.stdin.buffer.read(), capture_output=True,
                   timeout=30, check=True)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(json.dumps([*json.loads(p.stdout), rss if sys.platform == 'darwin' else rss * 1024]))
"""
    return json.loads(subprocess.check_output([sys.executable, '-c', worker, probe], input=data))


def search_fixture(op, text, **options):
    rows = [
        ['main', 'main', 'main()', 'Example.Program', 'app', 'rust'],
        ['handler', 'handle', 'handle()', 'web.ts', 'web', 'typescript'],
        ['save', 'Save', 'Save(int)', 'Data.Store', 'app', 'csharp'],
        ['overload', 'Save', 'Save(string)', 'Data.Store', 'app', 'csharp'],
        ['hidden', 'Été', 'Été()', 'Data.Store', 'test', 'csharp'],
        ['unused', 'İΟΣ', 'alias::unused()', 'Example.Other', 'app', 'rust'],
    ]
    values = dict(op=op, text=text, offset=0, limit=20, metadata=True, rows=rows,
                  links=[[0, 1], [1, 2], [1, 3], [3, 0], [1, 4]], depth=1, witness=[])
    values.update(options)
    return b'search:' + json.dumps(values, ensure_ascii=False).encode()


class SearchParity(unittest.TestCase):
    def compare_search(self, op, text='', **options):
        data = search_fixture(op, text, **options)
        build = Path(os.environ['CARGO_TARGET_DIR'])
        rust = observe(build / 'release/examples/incident', data)
        self.assertEqual(rust.status, 0)
        compare(rust, observe(build / 'warm/probe', data))
        return json.loads(rust.output)

    def test_ranked_names(self):
        for text in ('Save', 'store', 'web.ts', 'unused', 'ÉTÉ', 'i\u0307ος', 'absent', '  '):
            with self.subTest(text=text):
                self.compare_search('names', text)
        self.assertEqual(self.compare_search('methods', 'été')[1][0][-1], [4])
        self.assertEqual(self.compare_search('methods', 'save', limit=1, offset=1)[1][0][-1], [2])
        self.assertTrue(self.compare_search('classes', 'Store', limit=1)[0])

    def test_entries_and_witnesses(self):
        for op in ('catalog', 'overview', 'entry'):
            for metadata in (True, False):
                with self.subTest(op=op, metadata=metadata):
                    self.compare_search(op, 'store', metadata=metadata, limit=1)
        for text in ('/orders', 'handler', 'main', 'unused', 'Store', 'absent'):
            with self.subTest(text=text):
                self.compare_search('entry', text)
        self.compare_search('focus', 'main', witness=['main', 'handler', 'save'])
        self.compare_search('focus', 'main', witness=['main', 'missing', 'save'])
        self.assertIsNone(self.compare_search('focus', 'unused'))
        self.assertFalse(self.compare_search('entry', 'Store', links=[[0, 2]] * 2049)[2])


class PairedQueries(unittest.TestCase):
    def paired(self, prefix, payload, status=0):
        # Object field order is immaterial. Array order and multiplicity are contractual.
        data = prefix + json.dumps(payload, separators=(',', ':')).encode()
        build = Path(os.environ['CARGO_TARGET_DIR'])
        rust = observe(build / 'release/examples/incident', data)
        blood = observe(build / 'warm/probe', data)
        self.assertEqual((rust.status, blood.status), (status, status))
        if status:
            self.assertEqual((rust.output, blood.output), (b'', b''))
            return None
        reference = json.loads(rust.output)
        self.assertEqual(json.loads(blood.output), reference)
        return reference


class InputParity(PairedQueries):
    """Use actual directory listings and link spellings as Blood inputs and Rust's filesystem as oracle."""

    def inspect(self, root, *, status=0, **changes):
        entries = []
        for path in [root, *root.rglob('*')]:
            row = dict(path=str(path), kind='directory', bytes=[], target='')
            if path.is_symlink():
                row.update(kind='link', target=os.readlink(path))
            elif path.is_file():
                row.update(kind='file', bytes=list(path.read_bytes()))
            entries.append(row)
        request_data = dict(root=str(root), entries=list(reversed(entries)), broad=[str(root)],
                            explicit=None, required=[], outputs=[], probes=[], sources_only=False, cargo=None)
        request_data.update(changes)
        return self.paired(b'inputs:', request_data, status)

    def test_mixed_discovery_and_ordered_input_hashes(self):
        import tempfile
        files = {
            'app.slnx': '', 'c/App.csproj': '<Project><PropertyGroup><AssemblyName>Test</AssemblyName></PropertyGroup></Project>',
            'c/Main.cs': 'class Main {}', 'c/bin/ignore.cs': 'generated',
            'api/pom.xml': '<project><name>Test &amp; Tools</name></project>', 'api/sub/pom.xml': '<project/>',
            'j/settings.gradle.kts': 'rootProject.name = "Service"', 'j/build.gradle': '',
            'j/sub/build.gradle': '', 'j/child/settings.gradle': 'rootProject.name = build()',
            'web/tsconfig.app.json': '{}', 'web/tsconfig.json': '{}', 'web/dist/tsconfig.json': '{}',
            'web/src/a.ts': 'const π = 3', 'rs/Cargo.toml': '[package]\nname = "a"',
            '.codecallnavigator/graph.json': '{}', '.codecallnavigator/layers.yml': 'version: 1',
            '.hidden/x.csproj': '', 'out/classes/skip.bin': '', '.env': 'synthetic',
        }
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            for name, value in files.items():
                file = root / name
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text(value)
            options = dict(features=['b', 'a', 'a'], no_default_features=True, target_triple='x86_64-unknown-linux-gnu')
            for only in (False, True):
                result, paths, observations = self.inspect(root, sources_only=only, cargo=options,
                    outputs=[str(root / 'out')], probes=[str(root / 'missing')],
                    required=[str(root / '.codecallnavigator/layers.yml')])
                self.assertGreater(len(result['targets']), len(result['default_selection']))
                self.assertNotIn(str(root / 'out/classes/skip.bin'), paths)
                self.assertTrue(any(row[-1] for row in observations))
            self.inspect(root, explicit=str(root / '.hidden/x.csproj'))
            options['features'] = ['bad feature']
            self.inspect(root, cargo=options, status=2)

    def test_explicit_links_bind_literal_target_and_missing_inputs(self):
        import tempfile
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            for name in ('one', 'two'):
                (root / name).mkdir()
                (root / name / 'Main.java').write_bytes(b'abc')
            link = root / 'selected'
            digests = []
            for name in ('one', 'two'):
                link.symlink_to(name, target_is_directory=True)
                path = str(link / 'Main.java')
                _, _, items = self.inspect(root, required=[path])
                digests.append(next(item[2] for item in items if item[0] == path))
                link.unlink()
            self.assertNotEqual(*digests)
            link.symlink_to('selected')
            self.inspect(root, required=[str(link)], status=2)


class RegionParity(PairedQueries):
    ids = ['web', 'jobs', 'gateway', 'store', 'mapper', 'shared', 'isolated']
    links = [[0, 2], [1, 2], [2, 3], [2, 4], [3, 5], [0, 5], [2, 2], [2, 2], [0, 2]]

    def query(self, op, status=0, **options):
        request_data = dict(op=op, ids=self.ids, links=self.links,
                            gateway='gateway', depth=0, offset=0, limit=1)
        request_data.update(options)
        return self.paired(b'region:', request_data, status)

    def test_gateway_pages_and_directed_crossings(self):
        page = self.query('catalog')
        self.assertEqual(page[0], 1)
        self.assertEqual(page[2][0][2][:4], [['jobs', 'gateway'], ['web', 'gateway'],
                                          ['web', 'gateway'], ['store', 'shared']])
        for offset in range(4):
            self.query('detail', offset=offset)
            self.query('neighborhood', depth=1, offset=offset)
        self.query('detail', gateway='shared')
        self.query('neighborhood', status=2, depth=65)
        self.query('catalog', status=2, limit=51)

    def test_legacy_and_standalone_overviews(self):
        view = self.query('overview')
        self.assertEqual(view['standalone']['snapshot_edges'], [5])
        self.assertIn('isolated', [c['container'] for c in view['standalone']['classes']])
        self.assertIsNotNone(self.paired(b'legacy:', view)[2])
        del view['standalone']  # cd964c4 response, before the additive TASK-146 field.
        self.assertEqual(self.paired(b'legacy:', view), [view['regions'], view['snapshot_edges'], None])
        empty = self.query('overview', ids=[], links=[])
        self.assertEqual(empty['standalone'], dict(classes=[], snapshot_edges=[]))
        none = self.query('overview', links=[[0, 1], [1, 0]])
        self.assertEqual(none['regions'], [])
        self.assertEqual(none['standalone']['snapshot_edges'], [0, 1])
        self.query('overview', links=[[0, 2], [1, 2], [2, 3], [3, 4]], depth=1)

    def test_inference_blockers_and_provenance(self):
        for framework in ('spring', 'axum', 'aspnet', 'actix_web', 'next'):
            for extra in ([], [None], ['/items/new'], ['/items/{id}']):
                with self.subTest(framework=framework, extra=extra):
                    payload = dict(kind='http', framework=framework, path='/items/new?q=1',
                                   templates=['/items/new', *extra], method='GET', mapped=True)
                    links, diagnostics = self.paired(b'routes:', payload)
                    self.assertEqual(bool(links), not extra or (extra == ['/items/{id}'] and framework != 'actix_web'))
                    self.assertNotEqual(bool(links), bool(diagnostics))
        navigation = dict(kind='navigation', framework='next', path='/orders',
                          templates=['/orders'], method=None, mapped=False)
        self.paired(b'routes:', navigation)
        self.paired(b'routes:', dict(navigation, path='/orders/%2f'))


class ArchitectureParity(PairedQueries):
    def test_architecture_layer_signatures_and_assignments(self):
        # The real read-only Rust loader owns filesystem discovery. Comparing the complete
        # wire tuple catches signature drift invisible in standalone matcher tests.
        from tempfile import TemporaryDirectory

        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            native = root / '.codecallnavigator/layers.yml'
            review = root / '.interactive-review/layers.yml'

            def source(language, build, path, **facts):
                row = dict(language=language, build=str(root / build), project='app',
                           file=str(root / path), annotations=[], namespaces=[],
                           content='', is_test=False)
                row.update(facts)
                return row

            files = [
                source('java', 'billing.service', 'billing.service/src/Invoice.java',
                       annotations=['org.springframework.stereotype.Service']),
                source('java', 'billing.service', 'billing.service/src/Receipt.java',
                       namespaces=['billing.domain']),
                source('typescript', 'ui/tsconfig.json', 'ui/src/components/Card.tsx'),
                source('typescript', 'ui/tsconfig.json', 'ui/src/pages/Card.test.tsx'),
                source('csharp', 'app.csproj', 'src/Job.cs',
                       annotations=['global::Jobs.WorkerAttribute'], content='run task'),
                source('csharp', 'tests.csproj', 'src/Job.cs', is_test=True),
            ]

            def resolve(selection, status=0):
                sources = {str(p): p.read_text() for p in (native, review) if p.is_file()}
                payload = dict(root=str(root), selection=selection, sources=sources, files=files)
                value = self.paired(b'layers:', payload, status)
                self.assertEqual({str(p): p.read_text() for p in (native, review) if p.is_file()}, sources)
                if status:
                    return None
                signature, assignments = value
                self.assertEqual(json.loads(signature)[0], selection)
                self.assertEqual(len(assignments['files']), len(files))
                return sorted(item['layer'] for item in assignments['files'].values())

            self.assertIn('Service', resolve('Spring'))
            self.assertIn('Component', resolve('React'))
            review.parent.mkdir()
            review.write_text('extends: [spring, react]\n')
            self.assertEqual(resolve('Repository'), ['Component', 'Entities', 'Other', 'Service', 'Tests', 'Tests'])
            native.parent.mkdir()
            native.write_text("""version: 1
languages:
  csharp:
    layers:
      - name: Jobs
        matchers:
          - path: 'src/*.cs'
            annotation: Worker
            content: 'run (job|task)'
  java:
    other: [{namespace: 'billing.*'}]
""")
            self.assertIn('Jobs', resolve('Repository'))
            native.write_text('version: 1\nlanguages: {java: {tests: [{content: "(?!x)"}]}}\n')
            resolve('Repository', status=2)

    def test_explicit_and_automatic_architecture(self):
        names = ['web.OrderController', 'services.OrderService', 'persistence.OrderRepository',
                 'web.CustomerController', 'services.CustomerService', 'persistence.CustomerRepository']
        values = dict(classes=names, links=[[0, 1], [1, 2], [3, 4], [4, 5]],
                      possible=False, sources=1, split=False, language='java')
        for mode in ('auto', 'calls', 'hexagonal', 'clean_onion', 'layered', 'vertical_slice',
                     'bounded_context', 'modular_monolith', 'build_modules',
                     'functional_core_imperative_shell'):
            with self.subTest(mode=mode):
                self.paired(b'styles:', dict(values, mode=mode))
        for change in (dict(possible=True), dict(sources=2), dict(language='csharp'),
                       dict(split=True, possible=True), dict(links=[*values['links'], [2, 0]])):
            with self.subTest(options=change):
                self.paired(b'styles:', dict(values, mode='auto', **change))


def flow_value(text, **fields):
    return dict(kind='value', text=text, **fields)


def flow_action(text):
    return dict(kind='action', text=text)


def flow_body(language, source, body):
    return dict(language=language, file={'rust': 'main.rs', 'csharp': 'Main.cs'}[language],
                symbol=language + ':run', execution='synchronous', body=body,
                span=dict(start=0, end=len(source.encode())))


class FlowParity(PairedQueries):
    """Both production codecs and checked builders must preserve the same ordered charts."""

    def check_flows(self, functions, sources, status=0):
        payload = dict(inventory=dict(version=1, functions=functions), sources=sources)
        return self.paired(b'flows:', payload, status)

    def test_saved_java_and_typescript_inventory(self):
        path = Path(__file__).resolve().parents[1] / 'fixtures' / 'graph.semantic.json'
        graph = json.loads(path.read_bytes())['graph']
        functions = graph['flow_inventory']['functions']
        self.assertEqual(len(functions), 104)
        self.assertEqual({f['language'] for f in functions}, {'java', 'typescript'})

        def owner(item):
            return item['file'], item['build'], item['project']

        files = {owner(f): f['content'] for f in graph['architecture']['files']}
        sources = [files[owner(f)] for f in functions]
        inventory, charts = self.paired(b'flows:', dict(inventory=graph['flow_inventory'], sources=sources))
        self.assertEqual(inventory, graph['flow_inventory'])
        self.assertEqual([chart['symbol'] for chart in charts], [f['symbol'] for f in functions])

    def test_csharp_cleanup_metadata_and_rust_branch_order(self):
        csharp = 'using var x = Open(); try { return Read(); } catch { throw error; } finally { Log(); }'
        start = csharp.index('Read()')
        span = dict(start=start, end=start + len('Read()'))
        site = dict(label='Read()', span=span, targets=[
            dict(symbol='Read(System.Int32)', certainty='direct', provenance='roslyn:call')],
            invocation=dict(dispatch='direct', isolated_ordered=True, timing='synchronous'))
        protected = {'kind': 'try', 'resources': [flow_action('Open()')],
                     'body': [dict(kind='return', value=flow_value('Read()', calls=[site], span=span))],
                     'cleanup': [flow_action('x.Dispose()')],
                     'catches': [dict(catch_all=True, body=[dict(kind='throw', value=flow_value('error'))])],
                     'finally': [flow_action('Log()')]}
        rust = 'loop { if a && b { continue; } break; } match n { 1 => ok, _ => todo!() }'
        condition = dict(kind='and', left=flow_value('a'), right=flow_value('b'))
        loop = dict(kind='loop', body=[
            dict(kind='if', condition=condition, then_branch=[dict(kind='continue')]),
            dict(kind='break'), flow_action('dead')])
        choice = dict(kind='switch', subject=flow_value('n'), cases=[
            dict(labels=['1'], body=[dict(kind='yield', value=flow_value('ok'))]),
            dict(is_default=True, body=[dict(kind='unsupported', text='todo!()', reason='opaque macro')])])
        functions = [flow_body('csharp', csharp, [protected]),
                     flow_body('rust', rust, [loop, dict(kind='evaluate', value=choice)])]
        _, charts = self.check_flows(functions, [csharp, rust])
        self.assertEqual([step['label'] for step in charts[0]['steps']].count('x.Dispose()'), 2)
        self.assertNotIn('dead', [step['label'] for step in charts[1]['steps']])
        self.assertIn('opaque macro', charts[1]['diagnostics'])

    def test_rejects_malformed_inventory_or_late_chart_failure_without_output(self):
        source = 'é😀run();'
        valid = flow_body('rust', source, [flow_action('run()')])
        cases = [
            dict(kind='evaluate', value=flow_value('run', span=dict(start=3, end=6))),
            dict(kind='loop', body='wrong shape'),
            dict(kind='switch', subject=flow_value('x'), cases=[dict(is_default=True)] * 2),
            dict(kind='try', resources=[flow_action('open')]),
            dict(kind='action', text='call', calls=[dict(targets=[dict(kind='invalid')])]),
            dict(kind='action', text='call', calls=[dict(invocation=dict(dispatch='direct'),
                                                        targets=[dict(symbol='a'), dict(symbol='b')])]),
            dict(kind='action', text='call', calls=[dict(invocation=dict(isolated_ordered=True))]),
            dict(kind='unknown'),
        ]
        for body in cases:
            with self.subTest(body=body):
                invalid = flow_body('csharp', source, [body])
                self.check_flows([valid, invalid], [source, source], status=2)


def ir_path(*parts):
    return [dict(index=item) if isinstance(item, int) else dict(field=item) for item in parts]


def expansion_target(symbol):
    return dict(kind='call', symbol=symbol, certainty='direct', provenance='fixture')


def expansion_call(symbol):
    span = dict(start=0, end=6)
    site = dict(label='call()', span=span, targets=[expansion_target(symbol)],
                invocation=dict(timing='synchronous', dispatch='direct', isolated_ordered=True))
    return dict(kind='evaluate', value=flow_value('call()', span=span, calls=[site]))


def expansion_choice(symbol, index=0, *, path=None, cleanup=(), slot=0):
    address = dict(path=path or ir_path('body', index, 'value'), call_slot=slot, cleanup=cleanup)
    return dict(site=address, target=expansion_target(symbol))


class ExpansionParity(PairedQueries):
    """Compare complete occurrence, source, address and boundary tables across real executables."""

    source = 'call() then() child() return throw cleanup leaf() // é'

    def expanded(self, bodies, selections, status=0, **options):
        functions = []
        for symbol, body in bodies.items():
            function = flow_body('csharp', self.source, body)
            function.update(symbol=symbol, file=f'{symbol}.cs', build='App.csproj', project='App')
            functions.append(function)
        limits = dict(depth=8, requests=64, steps=1500, links=6000, source_bytes=16 * 1024 * 1024)
        limits.update(options)
        request = dict(root='root', selections=selections, limits=limits)
        return self.paired(b'flows:', dict(inventory=dict(version=1, functions=functions),
                                          sources=[self.source] * len(functions), expansion=request), status)

    def test_equal_spans_repeated_siblings_nested_calls_and_stopped_ancestors(self):
        bodies = dict(root=[expansion_call('child'), expansion_call('child'), flow_action('after')],
                      child=[expansion_call('leaf'), dict(kind='return')], leaf=[flow_action('leaf body')])
        first, second = expansion_choice('child'), expansion_choice('child', 1)
        leaf = expansion_choice('leaf')
        paths = [[first], [first, leaf], [second], [second, leaf]]
        collapsed = self.expanded(bodies, [])
        self.assertEqual(len(collapsed['occurrences']), 1)
        result = self.expanded(bodies, paths)
        self.assertEqual(len(result['sources']), 3)
        self.assertEqual([o['symbol'] for o in result['occurrences']], ['root', 'child', 'leaf', 'child', 'leaf'])
        self.assertEqual(self.expanded(dict(reversed(list(bodies.items()))), paths[::-1]), result)
        stopped = self.expanded(bodies, paths, depth=0)
        self.assertEqual(len(stopped['blocked_selections']), 2)
        for field in ('steps', 'links', 'regions'):
            self.assertEqual(stopped['chart'][field], collapsed['chart'][field])
        self.assertTrue(stopped['chart']['partial'])
        for keep in (first, second):
            replay = self.expanded(bodies, [[keep], [keep, leaf]])
            self.assertEqual([o['symbol'] for o in replay['occurrences']], ['root', 'child', 'leaf'])
            self.assertEqual(replay['occurrences'][1]['path'][0]['site']['path'], keep['site']['path'])

    def test_recursion_unavailable_callee_and_ineligible_call_slot(self):
        direct = self.expanded(dict(root=[expansion_call('root')]), [[expansion_choice('root')]])
        self.assertEqual(direct['occurrences'][1]['outcome']['reason']['kind'], 'cycle')
        choice = expansion_choice('child')
        bodies = dict(root=[expansion_call('child')], child=[expansion_call('root')])
        mutual = self.expanded(bodies, [[choice], [choice, expansion_choice('root')]])
        self.assertEqual(mutual['occurrences'][2]['outcome']['reason']['kind'], 'cycle')
        missing = self.expanded(dict(root=bodies['root']), [[choice]])
        self.assertEqual(missing['occurrences'][1]['outcome']['reason']['kind'], 'unavailable')
        action = dict(kind='action', text='multiple', calls=[dict(label='one'),
                      dict(label='two', targets=[expansion_target('child')])])
        unproven = self.expanded(dict(root=[action], child=[]),
                                 [[expansion_choice('child', slot=1, path=ir_path('body', 0))]])
        self.assertEqual(unproven['occurrences'][1]['outcome']['reason']['kind'], 'ineligible')

    def test_cleanup_replay_selects_the_exact_pending_route(self):
        branch = dict(kind='if', condition=flow_value('flag'), then_branch=[dict(kind='return')])
        guarded = {'kind': 'try', 'body': [branch], 'finally': [expansion_call('close')]}
        copy = dict(site=dict(kind='finally', block=ir_path('body', 0, 'finally')), route=dict(kind='return'))
        close = expansion_choice('close', path=ir_path('body', 0, 'finally', 0, 'value'), cleanup=[copy])
        result = self.expanded(dict(root=[guarded], close=[flow_action('dispose')]), [[close]])
        self.assertEqual([step['label'] for step in result['chart']['steps']].count('dispose'), 1)
        protected = {'kind': 'try', 'body': [expansion_call('child')], 'finally': [flow_action('root cleanup')],
                     'catches': [dict(catch_all=True, body=[flow_action('handle')])]}
        child = {'kind': 'try', 'body': [dict(kind='throw', value=flow_value('error'))],
                 'finally': [flow_action('child cleanup')]}
        call = expansion_choice('child', path=ir_path('body', 0, 'body', 0, 'value'))
        thrown = self.expanded(dict(root=[protected], child=[child]), [[call]])
        self.assertTrue(thrown['occurrences'][1]['boundaries']['throws'])

    def test_independent_expansion_budgets_and_invalid_addresses(self):
        bodies = dict(root=[expansion_call('child'), flow_action('suffix')], child=[flow_action('child body')])
        choice = expansion_choice('child')
        full = self.expanded(bodies, [[choice]])
        limits = dict(steps=len(full['chart']['steps']), links=len(full['chart']['links']),
                      source_bytes=len(self.source.encode()) * 2)
        self.assertEqual(self.expanded(bodies, [[choice]], depth=1, requests=1, **limits), full)
        for key, value in dict(limits, requests=1, depth=1).items():
            with self.subTest(limit=key):
                limited = self.expanded(bodies, [[choice]], **{key: value - 1})
                self.assertEqual(limited['occurrences'][1]['outcome']['reason'], dict(kind='limit', limit=key))
                self.assertEqual(len(limited['sources']), 1)
        for paths in ([[choice], [choice]], [[choice, choice]], [[expansion_choice('missing')]],
                      [[expansion_choice('child', slot=2)]], [[expansion_choice('child', index=4)]]):
            with self.subTest(paths=paths):
                self.expanded(bodies, paths, status=2)
        self.expanded(bodies, [[choice]], status=2, steps=0)

    def test_explicit_dispatch_condition_and_deferred_activation(self):
        value = expansion_call('first')['value']
        site = value['calls'][0]
        site['invocation']['dispatch'] = 'candidate'
        site['targets'] = [dict(expansion_target(name), certainty='possible') for name in ('first', 'second')]
        branch = dict(kind='if', condition=value, then_branch=[flow_action('yes')], else_branch=[flow_action('no')])
        bodies = dict(root=[branch], first=[flow_action('one')], second=[flow_action('two')])
        for symbol in ('first', 'second'):
            choice = expansion_choice(symbol, path=ir_path('body', 0, 'condition'))
            choice['target']['certainty'] = 'possible'
            result = self.expanded(bodies, [[choice]])
            self.assertEqual(result['occurrences'][1]['symbol'], symbol)
            self.assertEqual(result['occurrences'][1]['outcome']['kind'], 'expanded')
            resumed = [step for step in result['chart']['steps'] if step['kind'] == 'decision']
            self.assertEqual(resumed[-1]['calls'], [])
        callback = dict(kind='region', label='later', deferred=True, body=[expansion_call('child')])
        deferred = expansion_choice('child', path=ir_path('body', 0, 'body', 0, 'value'))
        result = self.expanded(dict(root=[callback], child=[]), [[deferred]])
        self.assertEqual(result['occurrences'][1]['outcome']['reason']['kind'], 'ineligible')


class ArtifactParity(PairedQueries):
    """Use Rust publication and both real encoders, comparing every compressed byte."""

    @staticmethod
    def fixture():
        return Path(__file__).resolve().parents[1] / 'fixtures'

    def read(self, manifest, structure, flows, status=0):
        return self.paired(b'artifact:read:', dict(manifest=manifest, structure=structure, flows=flows), status)

    def test_exact_published_generation_and_both_read_directions(self):
        semantic = json.loads((self.fixture() / 'graph.semantic.json').read_bytes())
        minimal = dict(schema='codecallnavigator.graph.v2', graph=dict(nodes=[], edges=[], roots=[], diagnostics=[]))
        for value in (minimal, semantic):
            manifest, digest, structure, flows = self.paired(b'artifact:', value)
            self.assertEqual(len(digest), 64)
            self.assertTrue(manifest.endswith('\n'))
            restored = self.read(manifest, structure, flows)
            self.assertEqual(self.paired(b'artifact:', restored), [manifest, digest, structure, flows])

    def test_read_frozen_objects_and_reject_corruption(self):
        directory = self.fixture() / '.codecallnavigator'
        text = (directory / 'graph.json').read_text()
        parts = json.loads(text)

        def data(kind):
            name = parts[kind]['digest'] + '.' + kind + '.json.zst'
            return list((directory / 'objects' / name).read_bytes())

        structure, flows = data('structure'), data('flows')
        artifact = self.read(text, structure, flows)
        self.assertEqual(len(artifact['graph']['flow_inventory']['functions']), 104)
        self.read(text, structure[:-1], flows, 2)
        self.read(text, structure, flows[:-1], 2)
        self.read(text, structure, [flows[0] ^ 1, *flows[1:]], 2)
        self.read(text.replace('.v2', '.v9'), structure, flows, 2)
        self.read(text.replace('{', '{"extra":true,', 1), structure, flows, 2)
        parts['flows']['uncompressed_bytes'] -= 1
        self.read(json.dumps(parts), structure, flows, 2)

    def test_invalid_portable_references_are_never_published(self):
        for bad in ('duplicate', 'path', 'endpoint', 'version'):
            value = json.loads((self.fixture() / 'graph.semantic.json').read_bytes())
            graph = value['graph']
            if bad == 'duplicate':
                graph['nodes'].append(graph['nodes'][0])
            elif bad == 'path':
                graph['nodes'][0]['file'] = '@repo/../escape'
            elif bad == 'endpoint':
                graph['edges'][0]['from'] = 'absent-id'
            else:
                graph['flow_inventory']['version'] = 999
            with self.subTest(case=bad):
                self.paired(b'artifact:', value, 2)


class StorageParity(unittest.TestCase):
    # Only independent processes can exercise the OS file locks and prove
    # recovery after a writer dies without running destructors.
    def setUp(self):
        import tempfile

        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        build = Path(os.environ['CARGO_TARGET_DIR'])
        self.blood = build / 'warm/probe'
        self.rust = build / 'release/examples/incident'
        self.library = self.root / 'library'
        self.artifact = (ArtifactParity.fixture() / 'graph.semantic.json').read_text()
        self.small = json.dumps(dict(schema='codecallnavigator.graph.v2',
                                     graph=dict(nodes=[], edges=[], roots=[], diagnostics=[])))

    def request(self, op, artifact=None):
        data = dict(root=str(self.root), op=op, artifact=artifact or self.artifact,
                    second=self.small, metadata='{"writer":"blood","version":1}')
        return b'storage:' + json.dumps(data).encode()

    def invoke(self, op, artifact=None, status=0, rust=False):
        result = subprocess.run([self.rust if rust else self.blood], input=self.request(op, artifact),
                                capture_output=True, timeout=45,
                                env=dict(os.environ, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library)))
        self.assertEqual(result.returncode, status, result.stderr[:1000])
        if status:
            self.assertEqual(result.stdout, b'')
        return result.stdout

    def test_native_sqlite_and_retained_readers(self):
        self.assertEqual(self.invoke('database'), b'ok')
        self.assertEqual(self.invoke('history'), b'ok')

    def test_generation_interchange_and_cache_sidecars(self):
        self.assertTrue(json.loads(self.invoke('store-write', rust=True))['nodes'])
        self.assertEqual(self.invoke('generation'), b'ok')
        graph = json.loads(self.invoke('store-read', rust=True))
        self.assertEqual(graph['nodes'][0]['label'], 'Beta')
        self.assertEqual(graph['edges'][0]['provenance'], 'compiler')
        state, = (self.root / 'cache-library/state').iterdir()
        target = self.root / 'navigation'
        target.write_bytes(b'preserved')
        for suffix in ('', '-journal', '-shm', '-wal'):
            with self.subTest(suffix=suffix):
                path = state / ('inference.sqlite3' + suffix)
                path.symlink_to(target)
                self.invoke('clear', status=2)
                self.assertTrue(path.is_symlink())
                path.unlink()
                self.assertEqual(target.read_bytes(), b'preserved')

    def test_library_cross_reads_and_companions(self):
        published = json.loads(self.invoke('publish', rust=True))
        self.assertEqual(json.loads(self.invoke('read')), published['artifact'])
        self.assertEqual(self.invoke('publish', self.small), b'ok')
        current = json.loads(self.invoke('read', rust=True))
        self.assertEqual(current['metadata'], dict(writer='blood', version=1))
        self.assertEqual(current['artifact'], json.loads(self.invoke('read')))
        docs = ArtifactParity.fixture().parent / 'docs'
        for name in ('graph.manifest.schema.json', 'graph.schema.json', 'README.md'):
            source = 'graph-bundle.md' if name == 'README.md' else name
            self.assertEqual((self.library / name).read_bytes(), (docs / source).read_bytes())

    def test_retained_commit_variants_cross_read(self):
        (self.root / '.git').mkdir()
        first = json.loads(self.invoke('retain', rust=True))
        self.assertEqual(len(first), 1)
        self.assertEqual(json.loads(self.invoke('list')), first)
        both = json.loads(self.invoke('retain', self.small))
        self.assertEqual(len(both), 2)
        self.assertIn(first[0], both)
        self.assertEqual(json.loads(self.invoke('list', rust=True)), both)

    def test_blocked_commit_survives_killed_writer(self):
        import sqlite3
        import time
        from contextlib import closing

        self.invoke('publish', self.small)
        initial = self.invoke('read')
        catalog = self.library / 'catalog.sqlite3'
        with closing(sqlite3.connect(catalog)) as reader:
            reader.execute('BEGIN')
            reader.execute('SELECT * FROM working').fetchall()
            with subprocess.Popen([self.blood], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE) as writer:
                try:
                    writer.stdin.write(self.request('publish'))
                    writer.stdin.close()
                    deadline = time.monotonic() + 15
                    journal = catalog.with_name(catalog.name + '-journal')
                    while not journal.exists():
                        self.assertIsNone(writer.poll())
                        self.assertLess(time.monotonic(), deadline)
                        time.sleep(0.01)
                    self.invoke('publish', self.small, status=2)
                    self.assertIsNone(writer.poll())
                finally:
                    writer.kill()
                    writer.wait(timeout=10)
        self.assertEqual(self.invoke('read'), initial)
        self.invoke('publish')
        self.assertNotEqual(self.invoke('read'), initial)

    def test_unsafe_library_entries_are_refused(self):
        self.library.mkdir()
        target = self.root / 'protected'
        target.write_bytes(b'untouched')
        for child in ('library.lock', 'catalog.sqlite3', 'catalog.sqlite3-wal', 'objects', 'README.md'):
            with self.subTest(child=child):
                path = self.library / child
                path.symlink_to(target)
                self.invoke('publish', self.small, status=2)
                self.assertTrue(path.is_symlink())
                path.unlink()
                self.assertEqual(target.read_bytes(), b'untouched')
        os.link(target, self.library / 'README.md')
        self.invoke('publish', self.small, status=2)
        self.assertEqual(target.read_bytes(), b'untouched')


class ComparisonParity(PairedQueries):
    # The paired binaries exercise the actual serialized artifacts, including
    # stable identities, extension preservation and the pinned Rust diff engine.
    repo = Path(__file__).resolve().parents[1]

    def comparison(self, op, before, after='', changes=(), status=0):
        def wire(value):
            return value if isinstance(value, str) else json.dumps(value, separators=(',', ':'))

        return self.paired(b'comparison:', dict(op=op, before=wire(before), after=wire(after),
                                                changes=changes), status)

    def test_saved_endpoints_and_absent_sides(self):
        from copy import deepcopy

        endpoint = self.repo / 'crates/codecallnavigator-core/tests/fixtures/invocation-facts/artifact.json'
        before = json.loads(endpoint.read_text())
        after = deepcopy(before)
        graph = after['graph']
        graph['nodes'][0].update(label='Updated', visibility='private')
        graph['architecture']['files'][0]['content'] = 'g()'
        graph['flow_inventory']['functions'][0]['body'][0]['value']['text'] = 'g()'
        graph['entry_points'] = dict(application_starts=[graph['nodes'][0]['id']], candidates=[])
        edge = {'from': graph['nodes'][0]['id'], 'to': graph['nodes'][-1]['id'],
                'kind': 'call', 'certainty': 'direct', 'provenance': 'compiler', 'count': 1}
        graph['edges'] = [edge, dict(edge, certainty='possible', count=2)]
        empty = dict(schema=before['schema'], graph=dict(nodes=[], edges=[], roots=[], diagnostics=[]))
        for left, right in ((before, after), (empty, after), (after, empty)):
            with self.subTest(left_empty=left is empty, right_empty=right is empty):
                self.assertFalse(self.comparison('compare', left, right)['equal'])
                self.assertFalse(self.comparison('difference', left, right)['graph_equal'])
                self.assertTrue(self.comparison('rows', left, right)['changes'])
        absent = deepcopy(after)
        del absent['graph']['architecture']['files'][0]['content']
        self.comparison('rows', absent, after)
        metadata = dict(before, extension={'a/b~c': [None, 42]})
        diff = self.comparison('difference', before, metadata)
        self.assertTrue(diff['graph_equal'])
        self.assertFalse(diff['metadata_equal'])
        self.assertTrue(self.comparison('compare', before, metadata)['equal'])
        self.comparison('difference', metadata, dict(before, extension=None))

    def test_repository_comparison_and_baseline_impact(self):
        from copy import deepcopy

        before = json.loads((self.repo / 'fixtures/graph.semantic.json').read_text())
        after = deepcopy(before)
        after['graph']['edges'][0]['count'] += 1
        after['graph']['diagnostics'].append('paired comparison')
        self.assertFalse(self.comparison('compare', before, after)['equal'])
        self.assertFalse(self.comparison('difference', before, after)['graph_equal'])
        self.comparison('rows', before, after)
        changes = [
            dict(path='dotnet-collisions/EntryA/Program.cs', status='modified',
                 old_start=start, old_count=count, unresolved=None)
            for start, count in [(17, 1), (12, 14), (3, 0), (1, 200)]
        ]
        changes.extend([dict(changes[0], path='missing'), dict(changes[0], unresolved='binary')])
        impact = self.comparison('impact', before, changes=changes)
        self.assertGreater(impact['mapped_ranges'], 0)
        self.assertGreaterEqual(impact['unmapped_ranges'], 3)
        for start, count in ((0, 1), (4294967295, 2)):
            self.comparison('impact', before, changes=[dict(changes[0], old_start=start, old_count=count)], status=2)

    def test_source_hunks_match_diffy(self):
        middle = ''.join(f'line {i}\n' for i in range(20))
        for before, after in (
            ('a\nx\n', 'x\nx\n'), ('x\nx\n', 'a\nx\n'),
            ('x\n', middle), (middle, 'x\n'),
            ('}\n}\n}\nz\n', 'a\n}\nb\n}\n}\n}\n'),
            ('a\nb\nc\nb\na\n', 'b\nc\na\nc\nb\n'),
            ('', ''), ('', 'new\n'), ('removed\n', ''), ('last\n', 'last'),
            ('a\nb\na\nb\n', 'b\na\nb\na\n'), ('x\nx\nx\n', 'x\ny\nx\nx\n'),
            ('Å\r\nb\nc\r\n', 'Å\nb\r\nd'), ('a\n\nb\n\n', 'a\n\n\nb\n'),
        ):
            with self.subTest(before=before, after=after):
                self.comparison('hunks', before, after)
        hunks = self.comparison('hunks', f'old\n{middle}end\n', f'new\n{middle}done\n')
        self.assertEqual(len(hunks), 2)



class CoreQualification(unittest.TestCase):
    def test_graph_codec_cost(self):
        # A fresh process in each sample isolates peak memory and allocator state.
        root = Path(os.environ['CARGO_TARGET_DIR'])
        reference = root / 'release/examples/incident'
        text = (ArtifactParity.fixture() / 'graph.semantic.json').read_bytes()
        manifest, _, structure, flows = json.loads(observe(reference, b'artifact:' + text).output)
        bundle = json.dumps(dict(manifest=manifest, structure=structure, flows=flows)).encode()
        for op, value in ((b'encode:', text), (b'read:', bundle)):
            data = b'artifact:time-' + op + value
            digests = set()
            for name, results in paired_samples(data):
                digests.update(row[1] for row in results)
                self.assertTrue(all(row[2] > 0 for row in results))
                print(name, op.decode().rstrip(':'), 'median ns', median(row[0] for row in results),
                      'median peak bytes', median(row[2] for row in results), flush=True)
            self.assertEqual(len(digests), 1)
