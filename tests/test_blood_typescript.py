"""Paired compiler sessions catch ownership, identity and diagnostic loss at publication."""
from contextlib import closing
import json
import os
from pathlib import Path
import shutil
import sqlite3
import unittest

from test_blood_analysis import AnalysisFixture


ROOT = Path(__file__).resolve().parents[1]
CORPUS = ROOT / 'fixtures/typescript-corpus'


class TypeScriptGraph(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        # compatibility.json is compiler evidence. Both readers must see
        # the same absolute adapter path for identical dependency digests.
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.engine.parents[1] / 'Resources')
        self.modules = self.project / 'node_modules'
        self.compiler = self.modules / 'typescript'
        self.binaries = [(self.reference, self.root / 'rust'), (self.engine, self.root / 'blood')]

    def analyze_pair(self, configs, failure=False):
        request = dict(self.base, targets=[dict(self.target, path=str(path), label=path.name)
                                          for path in configs])
        # Each executable owns its own catalog. Both consume exactly the same project.
        results = []
        engine = self.engine
        try:
            for binary, library in self.binaries:
                self.engine = binary
                self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
                results.append(self.serve(request, 2 if failure else 0)[-1])
        finally:
            self.engine = engine
        return results

    def paired_query(self, query):
        rows = []
        for (binary, library), event in zip(self.binaries, self.events):
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            roots = [root for root in event['roots'] if root[0] != 'repo']
            row = self.once(binary, self.request(query, event['digest'], roots))
            self.assertIsNone(row['error'])
            self.assertEqual(row['generation'], event['digest'])
            rows.append(row['result'])
        expected, actual = rows
        self.assertEqual(actual.keys(), expected.keys())
        for key in expected:
            with self.subTest(operation=query['kind'], field=key):
                self.assertEqual(actual[key], expected[key])
        return actual

    def published(self, configs, sources):
        self.events = self.analyze_pair(configs)
        expected, actual = self.events
        self.assertEqual(actual['roots'], expected['roots'])
        self.assertEqual(json.loads(actual['engine_versions']), json.loads(expected['engine_versions']))
        digests = []
        for event in self.events:
            observed = {item['path']: item['hash'] for item in event['fingerprints']}
            digests.append({str(path): observed[str(path)] for path in [*configs, *sources]})
        self.assertEqual(*digests)
        metadata = []
        for _, library in self.binaries:
            with closing(sqlite3.connect((library / 'catalog.sqlite3').as_uri() + '?mode=ro', uri=True)) as db:
                (row,), = db.execute('SELECT entry FROM bundles JOIN working ON bundles.id=working.current')
                metadata.append(json.loads(row)['metadata'])
        for key in ('analyzers', 'dependency_identity'):
            with self.subTest(evidence=key):
                self.assertEqual(metadata[0][key], metadata[1][key])
        version = json.loads((self.compiler / 'package.json').read_text())['version']
        self.assertEqual(len(metadata[1]['analyzers']), len(configs))
        for choice in metadata[1]['analyzers']:
            self.assertEqual((choice['backend'], choice['mode'], choice['version']),
                             ('TypeScript', 'compiler API', version))
        return self.paired_query(dict(kind='snapshot'))

    def flow(self, graph, label):
        node, = [n for n in graph['nodes'] if n['label'] == label]
        result = self.paired_query(dict(kind='flow', symbol=node['id']))
        self.assertEqual(result['function']['symbol'], node['id'])
        self.assertTrue(result['chart']['steps'])
        return result

    def test_corpus(self):
        # The real package manifests, JSX declarations and compiler resolution
        # are necessary to distinguish framework relationships from ordinary calls.
        modules = Path(os.environ['CODECALLNAVIGATOR_TS_NODE_MODULES']).resolve()
        for name in ('@types', 'next', 'react', 'react-dom'):
            (self.modules / name).symlink_to(modules / name, target_is_directory=True)
        shutil.copytree(CORPUS / 'src', self.project / 'src')
        shutil.copyfile(CORPUS / 'tsconfig.json', self.config)
        graph = self.published([self.config], [self.project / 'src' / name for name in
                                              ('callables.ts', 'observers.ts', 'app/page.tsx', 'app/api/route.ts')])
        nodes = graph['nodes']
        edges = graph['edges']
        self.assertTrue(any(n['kind'] == 'callback' for n in nodes))
        self.assertEqual(len({n['id'] for n in nodes}), len(nodes))
        self.assertTrue(any(e['kind'] == 'react-render' and e['evidence'] for e in edges))
        entries = set(graph['entry_points']['framework_entries'])
        self.assertTrue({'Page', 'GET'} <= {n['label'] for n in nodes if n['id'] in entries})
        self.assertEqual(sum(e['kind'] == 'navigation' for e in edges), 3)
        self.assertTrue(any(e['kind'] == 'reference' and nodes[e['from']]['kind'] == 'module' and
                            nodes[e['to']]['label'] == 'redraw' for e in edges))
        for caller, provenance, targets in (
            ('logicalNullish', 'codecallnavigator.callable.v1', {'nullishFallback', 'nullishPrimary'}),
            ('mutableAliasNegative', 'codecallnavigator.callable.v1', set()),
            ('notify', 'codecallnavigator.observer.v1', {'redraw', 'logUpdate'}),
        ):
            selected = [e for e in edges if e['provenance'] == provenance and nodes[e['from']]['label'] == caller]
            self.assertEqual({nodes[e['to']]['label'] for e in selected}, targets)
            for edge in selected:
                self.assertEqual(edge['certainty'], 'possible')
                self.assertTrue(edge['evidence'])
        facts, = [f for f in graph['architecture']['files'] if f['file'].endswith('/observers.ts')]
        self.assertTrue(any('StaticBus' in t['name'] for t in facts['type_declarations']))
        for label in ('notify', 'logicalNullish', 'Page', 'openAbout'):
            self.flow(graph, label)

    def test_references_and_shared_ownership(self):
        # A compiler project reference should resolve source without emitted .d.ts files,
        # even when its configuration is also selected as an independent build.
        older = Path(os.environ.get('CODECALLNAVIGATOR_TS59_NODE_MODULES',
                                    ROOT / 'target/verification/sdks/ts59/node_modules')).resolve()
        self.compiler.unlink()
        self.compiler.symlink_to(older / 'typescript', target_is_directory=True)
        self.assertEqual(json.loads((self.compiler / 'package.json').read_text())['version'], '5.9.3')
        self.config.write_text('{"files":[],"references":[{"path":"lib"},{"path":"app"}]}')
        for name in ('lib', 'app'):
            folder = self.project / name
            folder.mkdir()
            options = dict(strict=True, composite=True, target='ES2022', module='NodeNext',
                           outDir='../output/' + name)
            (folder / 'tsconfig.json').write_text(json.dumps(dict(compilerOptions=options, include=['*.ts'],
                references=[dict(path='../lib')] if name == 'app' else [])))
        service = self.project / 'lib/service.ts'
        main = self.project / 'app/main.ts'
        service.write_text('export function service() { return 42; }\n')
        main.write_text("import {service} from '../lib/service'; export function main() { return service(); }\n")
        graph = self.published([self.config, service.parent / 'tsconfig.json'],
                               [main.parent / 'tsconfig.json', service, main])
        nodes = graph['nodes']
        for label, path in (('service', service), ('main', main)):
            node, = [n for n in nodes if n['label'] == label]
            self.assertEqual((node['file'], node['build']), (str(path), str(path.parent / 'tsconfig.json')))
        self.assertTrue(any(nodes[e['from']]['label'] == 'main' and nodes[e['to']]['label'] == 'service'
                            for e in graph['edges']))
        self.assertFalse((self.project / 'output').exists())
        self.flow(graph, 'main')
        # A distinct config selecting the very same source cannot take over
        # that file. Reject the attempt without replacing either generation.
        conflict = service.parent / 'tsconfig.other.json'
        shutil.copyfile(service.parent / 'tsconfig.json', conflict)
        for event in self.analyze_pair([service.parent / 'tsconfig.json', conflict], failure=True):
            self.assertEqual(event['code'], 'failed')
            self.assertIn('overlap', event['message'])
            self.assertIn(str(service), event['message'])
            self.assertNotIn('target', event)
            self.assertNotIn('details', event)
        self.flow(graph, 'main')

    def test_diagnostic_groups_and_recovery(self):
        # Compiler diagnostics use the native TS groups and real line positions.
        dependency = self.modules / 'broken/index.d.ts'
        dependency.parent.mkdir()
        dependency.write_text('export type Broken = MissingType;\n')
        self.source.write_text('import type { Broken } from "broken";\nexport type Imported = Broken;\n' +
                               ''.join(f'export const wrong{i}: number = "text";\n' for i in range(4)))
        reference, actual = self.analyze_pair([self.config], failure=True)
        # TargetFailure.logs is an optional, process-local scratch directory.
        for key in ('target', 'phase'):
            self.assertEqual(actual['target'][key], reference['target'][key])
        for key in ('code', 'details'):
            self.assertEqual(actual[key], reference[key])
        self.assertEqual(actual['details']['origin'], 'project_typescript')
        report = actual['details']['typescript']
        self.assertEqual(report['compiler_version'], json.loads((self.compiler / 'package.json').read_text())['version'])
        self.assertEqual(report['counts'], dict(project=4, dependency=1, unlocated=0))
        project = [e for e in report['examples'] if e['group'] == 'project']
        self.assertEqual([e['line'] for e in project], [3, 4, 5])
        item, = [e for e in report['examples'] if e['group'] == 'dependency']
        self.assertEqual((item['path'], item['line'], item['column'], item['code']), (str(dependency), 1, 22, 2304))
        for event in (reference, actual):
            self.assertEqual(event['message'].count('TS2322'), 4)
        dependency.write_text('export type Broken = number;\n')
        self.source.write_text('import type { Broken } from "broken"; export function repaired(): Broken { return 1; }')
        graph = self.published([self.config], [dependency, self.source])
        self.flow(graph, 'repaired')

    def test_unsupported_js_and_mismatched_version(self):
        # A package manifest that disagrees with the real compiler entry must
        # request a restart. Only the isolated fixture's package is changed.
        self.config.write_text('{"compilerOptions":{"allowJs":true,"noEmit":true},"files":["main.js"]}')
        (self.project / 'main.js').write_text('export function main() { return 1; }')
        reference, actual = self.analyze_pair([self.config], failure=True)
        for event in (reference, actual):
            self.assertEqual(event['code'], 'failed')
            self.assertIn('allowJs', event['message'])
            self.assertEqual(event['target']['phase'], 'preparation')
            self.assertNotIn('details', event)
        self.config.write_text('{"files":["main.ts"]}')
        compiler = self.compiler.resolve()
        package = json.loads((compiler / 'package.json').read_text())
        self.compiler.unlink()
        self.compiler.mkdir()
        (self.compiler / 'lib').symlink_to(compiler / 'lib', target_is_directory=True)
        package['version'] = '5.9.2' if package['version'] != '5.9.2' else '6.0.2'
        (self.compiler / 'package.json').write_text(json.dumps(package))
        for event in self.analyze_pair([self.config], failure=True):
            self.assertEqual(event['code'], 'inputs_changed')
            self.assertIn('differs from its installed package', event['message'])
            self.assertNotIn('target', event)
            self.assertNotIn('details', event)
