"""Only real MSBuild, Roslyn and independent stores can prove compiler and publication parity."""
from contextlib import closing
import fcntl
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import time
import unittest

from blood_saved_query import SavedQuery
from test_blood_analysis_lifecycle import EventStream


FIXTURES = Path(__file__).resolve().parents[1] / 'fixtures'


def wire(value):
    return json.dumps(value).encode() + b'\n'


class CSharpAnalysis(SavedQuery, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.library = self.root / 'blood-library'
        self.env.update(CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library),
                        DOTNET_CLI_HOME=str(self.root / 'home'),
                        NUGET_PACKAGES=str(self.root / 'packages'),
                        DOTNET_CLI_TELEMETRY_OPTOUT='1', DOTNET_NOLOGO='1',
                        DOTNET_CLI_WORKLOAD_UPDATE_NOTIFY_DISABLE='1',
                        DOTNET_CLI_USE_MSBUILD_SERVER='0', MSBUILDDISABLENODEREUSE='1',
                        UseSharedCompilation='false', NuGetAudit='false')
        dotnet = Path(shutil.which('dotnet')).resolve()
        self.env['DOTNET_ROOT'] = str(dotnet.parent)
        sdks = subprocess.check_output([dotnet, '--list-sdks'], cwd=self.root, env=self.env, text=True)
        self.sdk = [line.split()[0] for line in sdks.splitlines() if line.startswith('11.')][-1]
        self.pin_sdk(self.sdk)
        (self.project / 'NuGet.Config').write_text(
            '<configuration><packageSources><clear /></packageSources></configuration>')
        self.rust_env = dict(self.env, CODECALLNAVIGATOR_RESOURCES=str(FIXTURES.parent),
                             CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.root / 'rust-library'))
        # Force the Blood SDK resolver through DOTNET_ROOT, including symlinked installations.
        self.env['PATH'] = os.pathsep.join(
            path for path in self.env['PATH'].split(os.pathsep)
            if path and not (Path(path) / 'dotnet').exists())

    def pin_sdk(self, version):
        (self.project / 'global.json').write_text(json.dumps(
            dict(sdk=dict(version=version, rollForward='disable', allowPrerelease=True))))

    def solution(self, fixture, name):
        # Copy sources only. Existing bin, obj and saved graphs cannot participate.
        source = FIXTURES / fixture
        for pattern in (name, '*/*.csproj', '*/*.cs'):
            for path in source.glob(pattern):
                dest = self.project / path.relative_to(source)
                dest.parent.mkdir(exist_ok=True)
                dest.write_bytes(path.read_bytes().replace(b'net8.0', b'net11.0'))
        return self.project / name

    def analyze(self, binary, env, target, failure=None, interrupt=None, expected=None, additional=()):
        builds = [dict(path=str(path), kind='solution' if path.suffix == '.sln' else 'project',
                       language='csharp', label=path.name) for path in (target, *additional)]
        request = dict(command='analyze', version=2, failure_version=2, targets=builds,
                       roots=[], infer_linked_roots=True, project=str(self.project))
        if expected:
            request['expected_generation'] = expected
        with subprocess.Popen([binary, 'serve-once'], cwd=self.root, env=env, bufsize=0,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
            try:
                stream = EventStream(p)
                stream.deadline = time.monotonic() + 300
                p.stdin.write(wire(request))
                self.assertEqual(stream.read(), dict(event='hello', version=2))
                progress = []
                while True:
                    event = stream.read()
                    if event['event'] != 'progress':
                        break
                    progress.append(event['message'])
                    if interrupt and event['message'] == f'Reading compiler call graph for {target.name}…':
                        interrupt(p)
                        interrupt = None
                self.assertIsNone(interrupt, (event, progress))
                try:
                    stream.finish(2 if failure else 0)
                except AssertionError as error:
                    raise AssertionError((event, progress, str(error))) from error
                if failure:
                    self.assertEqual(event['event'], 'failed', event)
                    self.assertEqual(event['code'], failure, event)
                    self.assertTrue(event['message'])
                else:
                    self.assertEqual(event['event'], 'complete', event)
                    self.assertIn(f'Extracting {target.name}', progress)
                return event
            finally:
                if p.poll() is None:
                    p.kill()
                    p.wait()

    def metadata(self, env):
        catalog = Path(env['CODECALLNAVIGATOR_GRAPH_LIBRARY']) / 'catalog.sqlite3'
        with closing(sqlite3.connect(catalog.as_uri() + '?mode=ro', uri=True)) as db:
            (entry,), = db.execute('SELECT entry FROM bundles JOIN working ON bundles.id=working.current')
        return json.loads(entry)['metadata']

    def paired_query(self, query):
        rows = []
        for binary, env, complete in self.results:
            self.env = env
            roots = [root for root in complete['roots'] if root[0] != 'repo']
            request = self.request(query, complete['digest'], roots)
            row = self.once(binary, request)
            self.assertEqual(row['generation'], complete['digest'])
            rows.append(row)
        reference, actual = rows
        for key in (reference['result'] or {}):
            with self.subTest(section=key):
                self.assertEqual(actual['result'][key], reference['result'][key])
        self.assertEqual(actual['result'], reference['result'])
        self.assertEqual((actual['error'] or {}).get('code'), (reference['error'] or {}).get('code'))
        return actual

    def paired_solution(self, target, inputs):
        self.results = []
        for binary, env in ((self.reference, self.rust_env), (self.engine, self.env)):
            result = self.analyze(binary, env, target)
            self.results.append((binary, env, result))
        reference, actual = [value for _, _, value in self.results]
        self.assertEqual(actual['roots'], reference['roots'])
        self.assertEqual(json.loads(actual['engine_versions']), json.loads(reference['engine_versions']))
        observed = []
        for result in (reference, actual):
            by_path = {row['path']: row['hash'] for row in result['fingerprints']}
            observed.append({str(path): by_path[str(path)] for path in [target, *inputs]})
        self.assertEqual(*observed)
        metadata = self.metadata(self.env)
        self.assertEqual(metadata['evidence_policy'], 'evaluated_build.v1')
        expected = self.metadata(self.rust_env)
        self.assertEqual(metadata['analyzers'], expected['analyzers'])
        with self.subTest(field='dependency_identity'):
            self.assertEqual(metadata['dependency_identity'], expected['dependency_identity'])
        choice, = metadata['analyzers']
        self.assertEqual((choice['path'], choice['mode'], choice['backend']),
                         ('@repo/' + target.name, 'Roslyn', 'CallAtlas'))
        self.assertTrue(choice['version'])
        snapshot = self.paired_query(dict(kind='snapshot'))
        self.assertIsNone(snapshot['error'])
        return snapshot['result']

    def test_solution_and_flows(self):
        target = self.solution('dotnet', 'Fixture.sln')
        linked = self.root / 'shared' / 'Shared.cs'
        linked.parent.mkdir()
        linked.write_text('''public class Shared {
#if FROM_PROPS
    public static int Guarded(int n) {
        try { if (n < 0) throw new System.Exception(); return n; }
        catch (System.Exception) { return 0; }
        finally { System.Console.WriteLine("é"); }
    }
    public static async System.Threading.Tasks.Task Suspended() {
        await System.Threading.Tasks.Task.Yield();
    }
#endif
}
''')
        props = self.project / 'App' / 'Compiler.props'
        props.write_text('''<Project><PropertyGroup>
<DefineConstants>$(DefineConstants);FROM_PROPS</DefineConstants>
</PropertyGroup><ItemGroup>
<Compile Include="../../shared/Shared.cs" Link="Shared.cs" />
<Compile Update="Generated.cs" AutoGen="true" />
</ItemGroup></Project>''')
        app = props.with_name('App.csproj')
        app.write_text(app.read_text().replace('</Project>', '<Import Project="Compiler.props" /></Project>'))
        generated = props.with_name('Generated.cs')
        generated.write_text('public class Auto { public static int GeneratedLeaf() => 3; }')
        encoded = props.with_name('Encoded.cs')
        encoded.write_text('public class Wide { public static string EncodedLeaf() => "λ"; }', encoding='utf-16')
        library = self.project / 'Library' / 'Library.csproj'
        library.write_text(library.read_text().replace('</PropertyGroup>', '<IsTestProject>true</IsTestProject></PropertyGroup>'))
        worker = library.with_name('Worker.cs')
        worker.write_text(worker.read_text().replace('public static void Helper',
            'public static void Dispatch(IWorker worker) { worker.Work(); } public static void Helper'))
        graph = self.paired_solution(target, [app, worker, library, props, linked, generated, encoded])
        nodes = {node['label']: node for node in graph['nodes']}
        self.assertEqual(nodes['Guarded']['file'], str(linked))
        self.assertTrue(any(name.startswith('linked-') and path == str(linked.parent)
                            for name, path in self.results[-1][2]['roots']))
        self.assertTrue(nodes['GeneratedLeaf']['is_generated'])
        self.assertTrue(nodes['Disconnected']['is_test'])
        self.assertFalse(nodes['Main']['is_test'])
        self.assertIn(nodes['Main']['id'], graph['entry_points']['application_starts'])
        self.assertIn(nodes['Disconnected']['id'], graph['entry_points']['candidates'])
        self.assertTrue(any(edge['certainty'] == 'possible' for edge in graph['edges']))
        effects = [method.get('effect') or {} for file in graph['architecture']['files']
                   for declaration in file.get('type_declarations', [])
                   for method in declaration.get('methods', []) if method['name'] == 'Guarded']
        self.assertTrue(any(effect.get('known_effects') for effect in effects), effects)
        flow = self.paired_query(dict(kind='flow', symbol=nodes['Guarded']['id']))['result']
        self.assertEqual(flow['source']['content'], linked.read_text())
        self.assertIn('catch', json.dumps(flow['function']))
        self.assertIn('finally', json.dumps(flow['function']))
        opaque = self.paired_query(dict(kind='flow', symbol=nodes['Suspended']['id']))['result']
        self.assertTrue(opaque['chart']['partial'])
        self.assertTrue(opaque['chart']['diagnostics'])
        unavailable = self.paired_query(dict(kind='flow', symbol=nodes['EncodedLeaf']['id']))
        self.assertEqual(unavailable['error']['code'], 'flow_unavailable')

    def test_collision_ownership(self):
        target = self.solution('dotnet-collisions', 'Collisions.sln')
        graph = self.paired_solution(target, list(self.project.glob('*/*.csproj')))
        methods = [node for node in graph['nodes'] if node['label'] == 'Work']
        self.assertEqual({node['project'] for node in methods}, {'EntryA', 'EntryB', 'TopA', 'TopB'})
        self.assertEqual(len({node['id'] for node in methods}), 4)
        self.assertEqual(len(graph['entry_points']['application_starts']), 4)
        for node in methods:
            self.assertEqual(Path(node['file']).parent.name, node['project'])

    def test_selected_project_evidence(self):
        # A solution build cannot expose a dropped or misattributed second target.
        self.solution('dotnet-collisions', 'Collisions.sln')
        projects = sorted(self.project.glob('Entry*/*.csproj'))
        self.assertEqual(len(projects), 2)
        evidence = []
        for binary, env in ((self.reference, self.rust_env), (self.engine, self.env)):
            result = self.analyze(binary, env, projects[0], additional=projects[1:])
            fingerprints = {item['path']: item['hash'] for item in result['fingerprints']}
            inputs = {}
            for project in projects:
                # Restore can produce files that the selected compiler never reads.
                # Compare the actual restore evidence selected by each engine.
                obj = project.parent / 'obj'
                self.assertTrue((obj / 'project.assets.json').is_file())
                for path in obj.glob('*'):
                    if path.name.endswith(('.nuget.g.props', '.nuget.g.targets', 'project.assets.json')):
                        inputs[str(path)] = fingerprints.get(str(path))
                for path in [project, *project.parent.glob('*.cs')]:
                    inputs[str(path)] = fingerprints[str(path)]
            metadata = self.metadata(env)
            self.assertEqual(len(metadata['analyzers']), 2)
            evidence.append((metadata['analyzers'], metadata['dependency_identity'], inputs))
        self.assertEqual(*evidence)

    def test_failed_replacements(self):
        # A single generation survives each fault. Check its actual saved snapshot
        # while the offending files are still present, before the next attempt.
        target = self.project / 'Fixture.csproj'
        target.write_text('<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup>'
                          '<TargetFramework>net11.0</TargetFramework></PropertyGroup></Project>')
        source = self.project / 'App.cs'
        original = 'public class App { public static int Leaf() => 1; public static int Start() => Leaf(); }'
        source.write_text(original)
        digest = self.analyze(self.engine, self.env, target)['digest']
        request = self.request(dict(kind='snapshot'), digest)
        before = self.once(self.engine, request)
        self.assertIsNone(before['error'])
        self.assertTrue(before['result']['nodes'])

        def rejected(code, interrupt=None):
            error = self.analyze(self.engine, self.env, target, code, interrupt, digest)
            if code == 'failed':
                self.assertEqual(error['target']['target'], dict(path=str(target), kind='project'))
                self.assertEqual(error['target']['phase'], 'preparation')
            after = self.once(self.engine, request)
            self.assertIsNone(after['error'])
            self.assertEqual(after['generation'], digest)
            self.assertEqual(after['result'], before['result'])

        state, = (self.library / 'state').iterdir()
        with (state / 'graph.lock').open('rb') as guard:
            fcntl.flock(guard, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.analyze(self.engine, self.env, target, 'busy', expected=digest)
        self.assertEqual(self.once(self.engine, request)['result'], before['result'])

        self.pin_sdk('99.0.100')
        rejected('failed')
        self.pin_sdk(self.sdk)
        source.write_text('public class App { public static int Broken() => ; }')
        rejected('failed')
        source.write_text(original)
        rejected('inputs_changed', lambda _: source.write_text(original.replace('1', '2')))
        rejected('cancelled', lambda p: p.stdin.write(wire(dict(command='cancel', version=2))))
        updated = self.analyze(self.engine, self.env, target, expected=digest)
        self.assertNotEqual(updated['digest'], digest)
