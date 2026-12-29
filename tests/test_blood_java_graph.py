"""Only paired javac and bytecode runs expose the correlation of real compiler output."""
from contextlib import closing
import json
from pathlib import Path
import shutil
import sqlite3
import unittest

from blood_saved_query import SavedQuery
from test_blood_java import FIXTURES, copy_sources, java_analysis, target


class JavaGraph(SavedQuery, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(FIXTURES.parent)

    def equivalent(self, left, right, path='result'):
        # Report the exact differing field even in very large architecture and flow trees.
        if isinstance(left, dict) and isinstance(right, dict):
            self.assertEqual(left.keys(), right.keys(), path)
            for key, value in left.items():
                self.equivalent(value, right[key], f'{path}.{key}')
        elif isinstance(left, list) and isinstance(right, list):
            self.assertEqual(len(left), len(right), path)
            for i, (a, b) in enumerate(zip(left, right)):
                self.equivalent(a, b, f'{path}[{i}]')
        else:
            self.assertEqual(left, right, path)

    def compare(self, root, kind='maven'):
        self.cases = []
        metadata = []
        for executable, label in ((self.reference, 'rust'), (self.engine, 'blood')):
            library = self.root / label
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            result = java_analysis(self, executable, target(kind, root))[-1]
            self.cases.append((executable, library, result))
            with closing(sqlite3.connect((library / 'catalog.sqlite3').as_uri() + '?mode=ro', uri=True)) as db:
                (row,), = db.execute('SELECT entry FROM bundles JOIN working ON bundles.id=working.current')
                metadata.append(json.loads(row)['metadata'])
        reference, actual = [result for _, _, result in self.cases]
        with self.subTest(field='engine_versions'):
            self.equivalent(json.loads(reference['engine_versions']), json.loads(actual['engine_versions']))
        for key in ('analyzers', 'dependency_identity'):
            with self.subTest(field=key):
                self.equivalent(metadata[0][key], metadata[1][key])
        result = self.paired(dict(kind='snapshot'))
        self.assertTrue(result['nodes'])
        self.assertTrue(result['architecture']['files'])
        return result

    def paired(self, query):
        responses = []
        for executable, library, event in self.cases:
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            roots = [root for root in event['roots'] if root[0] != 'repo']
            response = self.once(executable, self.request(query, event['digest'], roots))
            self.assertIsNone(response['error'])
            responses.append(response['result'])
        reference, actual = responses
        self.assertEqual(reference.keys(), actual.keys())
        for key in reference:
            with self.subTest(query=query['kind'], key=key):
                self.equivalent(reference[key], actual[key], key)
        return actual

    def standalone(self, *sources):
        copy_sources('maven', self.project)
        root = self.project / 'standalone'
        directory = root / 'src/main/java/fixture'
        for source in sources:
            path = FIXTURES / source
            shutil.copyfile(path, directory / path.name)
        return root

    def flow(self, graph, signature):
        item, = [node for node in graph['nodes'] if signature in node['signature']]
        return self.paired(dict(kind='flow', symbol=item['id']))

    def test_execution_and_exceptions(self):
        root = self.standalone('flow/java-execution/Flow.java', 'flow/java-control/Standalone.java')
        graph = self.compare(root)
        self.assertTrue(any(edge['certainty'] == 'dispatch' for edge in graph['edges']))
        self.assertTrue(any('Concrete:get()' in n['signature'] for n in graph['nodes']))
        self.flow(graph, 'Flow:run(')
        chart = self.flow(graph, 'Standalone:exercise(')
        self.assertIn('finally', json.dumps(chart['function']))
        self.assertIn('catch', json.dumps(chart['function']))

    def test_reactor(self):
        root = self.standalone('flow/java-reactor/Standalone.java')
        source = root / 'src/main/java/fixture/Standalone.java'
        text, _ = source.read_text().rsplit('}', 1)
        source.write_text(text + 'static Mono<Integer> reference() { return Mono.just(1).map(Standalone::leaf); } }')
        pom = root / 'pom.xml'
        pom.write_text(pom.read_text().replace('</project>', '<dependencies><dependency>'
            '<groupId>io.projectreactor</groupId><artifactId>reactor-core</artifactId>'
            '<version>3.8.7</version></dependency></dependencies></project>'))
        graph = self.compare(root)
        self.assertTrue(any(e['kind'] == 'reference' and
                            e['provenance'] == 'java.javac.reactor-method-reference' and e['evidence']
                            for e in graph['edges']))
        regions = self.flow(graph, 'Standalone:pipeline(')['chart']['regions']
        for name in ('map', 'filter', 'switchIfEmpty', 'onErrorResume', 'then'):
            self.assertTrue(any(r['deferred'] and f'Reactor {name}' in r['label'] for r in regions))

    def test_lambda_names_and_starts(self):
        graph = self.compare(self.standalone('java-lambda-names/Flow.java'))
        self.assertTrue(graph['entry_points']['application_starts'])
        self.assertTrue(any('localAction' in node['label'] for node in graph['nodes']))
        self.flow(graph, 'Flow:validate(')

    def test_visibility(self):
        graph = self.compare(self.standalone('java-visibility/Flow.java'))
        self.assertTrue(any('privateMethod' in node['signature'] for node in graph['nodes']))

    def test_classpath_shadowing(self):
        copy_sources('java-duplicates', self.project)
        graph = self.compare(self.project)
        self.assertTrue(any('shadows' in message for message in graph['diagnostics']))

    def test_frameworks(self):
        for name in ('spring-events', 'jax-rs'):
            with self.subTest(name=name):
                root = self.project / name
                copy_sources(name, root)
                graph = self.compare(root)
                self.assertTrue(graph['edges'])
