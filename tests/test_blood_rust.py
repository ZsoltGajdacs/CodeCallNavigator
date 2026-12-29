"""Only real Cargo, rust-analyzer and both publishers exercise HIR ownership and build inputs."""
from contextlib import closing
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tempfile
import unittest

from blood_saved_query import SavedQuery


ROOT = Path(__file__).resolve().parents[1]
PACKAGE = '[package]\nname = "{}"\nversion = "0.1.0"\nedition = "2024"\n'


class RustGraph(SavedQuery, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.worker = Path(os.environ['CODECALLNAVIGATOR_TEST_RUST_WORKER']).resolve(strict=True)
        # Blood pins the private copy made by the verification build.
        staged = Path(os.environ["TMPDIR"]) / "probe-workspace" / self.worker.name
        self.worker = staged.resolve(strict=True)
        self.env.update(CODECALLNAVIGATOR_RUST_WORKER=str(self.worker),
                        CODECALLNAVIGATOR_RESOURCES=str(ROOT), CARGO_NET_OFFLINE='true',
                        TMPDIR=str(self.root))
        # Never route a fixture build into the selector's own compiler workspace.
        for key in ('CARGO_TARGET_DIR', 'CARGO_BUILD_BUILD_DIR'):
            self.env.pop(key, None)
        self.binaries = [(self.reference, self.root / 'rust-library'),
                         (self.engine, self.root / 'blood-library')]
        self.manifest = self.project / 'Cargo.toml'
        self.lock = self.project / 'Cargo.lock'

    def write(self, name, text):
        path = self.project / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def lock_project(self):
        subprocess.run(['cargo', 'generate-lockfile', '--offline'], cwd=self.project, env=self.env,
                       check=True, timeout=60)

    def serve(self, binary, request, failure):
        # Keep stdin open until completion. EOF is a cancellation request, and
        # fingerprints from framework crates may exceed the pipe capacity.
        with tempfile.TemporaryFile(dir=self.root) as out, tempfile.TemporaryFile(dir=self.root) as err:
            with subprocess.Popen([binary, 'serve-once'], cwd=self.root, env=self.env,
                                  stdin=subprocess.PIPE, stdout=out, stderr=err) as proc:
                try:
                    proc.stdin.write(json.dumps(request).encode() + b'\n')
                    proc.stdin.flush()
                    proc.wait(timeout=420)
                finally:
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
            out.seek(0)
            err.seek(0)
            events = [json.loads(line) for line in out]
            self.assertEqual(proc.returncode, 2 if failure else 0, (err.read(2000), events[-1:]))
        self.assertEqual(events[0], dict(event='hello', version=2))
        self.assertEqual(events[-1]['event'], 'failed' if failure else 'complete', events[-1])
        return events[-1]

    def analyze(self, manifest, *, cargo=None, failure=False):
        target = dict(kind='cargo', path=str(manifest), language='rust', label='Cargo.toml')
        request = dict(command='analyze', version=2, failure_version=2, project=str(self.project),
                       roots=[], targets=[target])
        if cargo is not None:
            request['cargo'] = cargo
        events = []
        for binary, library in self.binaries:
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            events.append(self.serve(binary, request, failure))
        return events

    def paired(self, query):
        rows = []
        for (binary, library), event in zip(self.binaries, self.events):
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            response = self.once(binary, self.request(query, event['digest']))
            self.assertIsNone(response['error'])
            self.assertEqual(response['generation'], event['digest'])
            rows.append(response['result'])
        expected, actual = rows
        self.assertEqual(expected.keys(), actual.keys())
        for key in expected:
            with self.subTest(operation=query['kind'], field=key):
                self.assertEqual(expected[key], actual[key])
        return actual

    def published(self, manifest, sources, cargo=None):
        self.events = self.analyze(manifest, cargo=cargo)
        reference, actual = self.events
        self.assertEqual(json.loads(reference['engine_versions']), json.loads(actual['engine_versions']))
        digests = []
        for event in self.events:
            paths = {f['path']: f['hash'] for f in event['fingerprints']}
            digests.append({str(path): paths[str(path)] for path in [manifest, self.lock, *sources]})
        self.assertEqual(*digests)
        metadata = []
        for _, library in self.binaries:
            uri = (library / 'catalog.sqlite3').as_uri() + '?mode=ro'
            with closing(sqlite3.connect(uri, uri=True)) as db:
                (row,), = db.execute('SELECT entry FROM bundles JOIN working ON bundles.id=working.current')
                metadata.append(json.loads(row)['metadata'])
        for key in ('analyzers', 'dependency_identity'):
            with self.subTest(field=key):
                self.assertEqual(metadata[0][key], metadata[1][key])
        choice, = metadata[1]['analyzers']
        self.assertEqual((choice['backend'], choice['mode']), ('rust-analyzer', 'cargo'))
        self.assertTrue(choice['version'].startswith('0.0.358 / rustc '))
        return self.paired(dict(kind='snapshot'))

    def flow(self, graph, label, *, source=None):
        node, = [node for node in graph['nodes'] if node['label'] == label
                 and (source is None or node['file'].endswith('/' + source))]
        result = self.paired(dict(kind='flow', symbol=node['id']))
        self.assertEqual(result['chart']['symbol'], node['id'])
        return result

    def test_workspace_features_and_test_overlay(self):
        self.write('Cargo.toml', '[workspace]\nmembers = ["app", "lib"]\nresolver = "3"\n')
        app = self.write('app/Cargo.toml', PACKAGE.format('variant-app') +
                         '[features]\ndefault = ["normal"]\nnormal = []\nalternate = []\n')
        library = self.write('lib/Cargo.toml', PACKAGE.format('other'))
        helper = self.write('lib/src/lib.rs', 'pub fn library_only() {}\n')
        main = self.write('app/src/main.rs', '''
fn main() { selected(); }
#[cfg(feature = "normal")]
fn selected() { default_call(); }
#[cfg(feature = "normal")]
fn default_call() {}
#[cfg(all(feature = "alternate", not(feature = "normal")))]
fn selected() { alternate_call(); }
#[cfg(all(feature = "alternate", not(feature = "normal")))]
fn alternate_call() {}
fn indirect(handler: fn()) { handler(); }
#[cfg(test)]
fn test_only() { selected(); }
''')
        self.lock_project()
        graph = self.published(self.manifest, [app, library, main, helper])
        nodes = graph['nodes']
        self.assertTrue({'default_call', 'library_only', 'indirect'} <= {n['label'] for n in nodes})
        self.assertFalse(any(n['label'] == 'alternate_call' for n in nodes))
        start, = graph['entry_points']['application_starts']
        self.assertTrue(any(n['id'] == start and n['label'] == 'main' for n in nodes))
        overlay, = [n for n in nodes if n['label'] == 'test_only']
        self.assertTrue(overlay['is_test'])
        self.assertTrue(any(nodes[e['from']]['id'] == overlay['id'] and
                            nodes[e['to']]['label'] == 'selected' and e['provenance'] == 'rust-analyzer.hir.v1'
                            for e in graph['edges']))
        self.assertFalse(any(nodes[e['from']]['label'] == 'indirect' for e in graph['edges']))
        indirect = self.flow(graph, 'indirect')
        self.assertIn('Rust call target could not be resolved to a function', json.dumps(indirect['function']))
        self.flow(graph, 'test_only')
        info = subprocess.check_output(['rustc', '-vV'], text=True, env=self.env, cwd=self.project, timeout=30)
        host, = [line.removeprefix('host: ') for line in info.splitlines() if line.startswith('host: ')]
        config = self.write('.cargo/config.toml', f'[build]\ntarget = "{host}"\n')
        options = dict(features=['alternate'], no_default_features=True, target_triple=host)
        graph = self.published(app, [self.manifest, config, main], options)
        labels = {n['label'] for n in graph['nodes']}
        self.assertIn('alternate_call', labels)
        self.assertTrue({'default_call', 'library_only'}.isdisjoint(labels))
        self.assertIn('alternate_call', json.dumps(self.flow(graph, 'selected')['chart']))

    def test_routes(self):
        # Framework detection resolves the actual crate definitions. Two binary
        # targets isolate their server builders without starting either server.
        fixture = ROOT / 'fixtures/rust-routes'
        for name in ('Cargo.toml', 'Cargo.lock'):
            shutil.copyfile(fixture / name, self.project / name)
        shutil.copytree(fixture / 'src', self.project / 'src')
        graph = self.published(self.manifest, sorted((self.project / 'src').glob('*.rs')))
        self.assertEqual(len(graph['entry_points']['application_starts']), 2)
        entries = set(graph['entry_points']['framework_entries'])
        routes = graph['boundaries']['routes']
        for framework, label, methods in (('axum', 'read_item', {'GET', 'HEAD'}),
                                          ('actix_web', 'create_item', {'POST'})):
            handler, = [n for n in graph['nodes'] if n['label'] == label]
            route, = [r for r in routes if r['framework'] == framework and r['path'] == '/items']
            self.assertIn(handler['id'], entries)
            self.assertEqual(route['symbol'], handler['id'])
            self.assertEqual(set(route['methods']), methods)
            self.assertFalse(route['restrictions'])
            self.flow(graph, label)

    def locked_pair(self, success):
        # The snapshot coordinator arrives separately. Compare the production
        # Blood locked preparation against the same worker's legacy interface.
        request = self.root / 'legacy-request.json'
        request.write_text(json.dumps(dict(version=1, manifest=str(self.manifest), locked=True)))
        native = subprocess.run([self.worker, request], cwd=self.project, env=self.env,
                                timeout=240, capture_output=True)
        self.assertEqual(native.returncode == 0, success, native.stderr[-1500:])
        probe = subprocess.run([self.probe], cwd=self.root, env=self.env, timeout=240,
                               input=f'rust-locked:{self.manifest}'.encode(), capture_output=True)
        self.assertEqual(probe.returncode, 0, probe.stderr[-1500:])
        result = json.loads(probe.stdout)
        if not success:
            self.assertTrue(result['error'])
            self.assertIn('lock', result['error'].lower())
            return
        self.assertTrue(result.get('ok'), result)
        expected = json.loads(native.stdout)['attribution_limit']
        self.assertEqual(result.get('limit'), expected)
        return expected

    def test_build_script_and_proc_macro(self):
        # Only Cargo can supply a compiled proc macro server input and a
        # build-script cfg in the same project. Never claim complete attribution.
        self.write('Cargo.toml', PACKAGE.format('uses-tools') +
                   '[dependencies]\nmarker = { path = "marker" }\n')
        dependency = self.write('marker/Cargo.toml', PACKAGE.format('marker') +
                                '[lib]\nproc-macro = true\n')
        macro = self.write('marker/src/lib.rs', '''
extern crate proc_macro;
use proc_macro::TokenStream;
#[proc_macro_attribute]
pub fn keep(_args: TokenStream, input: TokenStream) -> TokenStream { input }
''')
        build = self.write('build.rs', '''
fn main() {
    println!("cargo:rustc-check-cfg=cfg(selected_build)");
    println!("cargo:rustc-cfg=selected_build");
}
''')
        main = self.write('src/main.rs', '''
#[cfg(selected_build)]
fn configured() {}
#[marker::keep]
fn via_attribute() { configured(); }
fn main() { via_attribute(); }
''')
        self.lock_project()
        graph = self.published(self.manifest, [dependency, macro, main, build])
        self.assertTrue({'configured', 'via_attribute'} <= {n['label'] for n in graph['nodes']})
        self.assertIn('via_attribute', json.dumps(self.flow(graph, 'main', source='src/main.rs')['chart']))
        self.assertEqual(self.locked_pair(True),
                         'Cargo build-script or procedural-macro inputs cannot be fully attributed')

    def test_locked_inputs_and_worker_failure(self):
        self.write('Cargo.toml', PACKAGE.format('lock-example'))
        source = self.write('src/main.rs', 'fn main() { leaf(); }\nfn leaf() {}\n')
        self.lock_project()
        graph = self.published(self.manifest, [source])
        self.assertIsNone(self.locked_pair(True))
        original = self.lock.read_bytes()
        outdated = original.replace(b'lock-example', b'previous-name')
        self.assertNotEqual(original, outdated)
        self.lock.write_bytes(outdated)
        self.locked_pair(False)
        self.assertEqual(self.lock.read_bytes(), outdated)
        self.lock.write_bytes(original)

        # A real build script failure must not publish the partially loaded graph.
        self.write('build.rs', 'fn main() { panic!("fixture build stopped"); }\n')
        for event in self.analyze(self.manifest, failure=True):
            self.assertEqual(event['code'], 'failed')
            self.assertEqual(event['target']['target'], dict(kind='cargo', path=str(self.manifest)))
            self.assertEqual(event['target']['phase'], 'preparation')
            self.assertIn('fixture build stopped', event['message'])
        saved = source.read_text()
        source.write_text(saved.replace('leaf', 'next'))
        node, = [n for n in graph['nodes'] if n['label'] == 'main']
        self.assertEqual(self.paired(dict(kind='source', symbol=node['id']))['content'], saved)
        for (binary, library), event in zip(self.binaries, self.events):
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            status = self.once(binary, self.request(dict(kind='status'), event['digest']))
            self.assertIsNone(status['error'])
            self.assertEqual(status['freshness']['input_status'], 'stale')
            self.assertIn('input_changed', {r['code'] for r in status['freshness']['reasons']})
