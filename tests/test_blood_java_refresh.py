"""A real Maven session distinguishes producer recompilation from bytecode-only extraction."""
import json
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import time
import unittest

from blood_saved_query import SavedQuery
from test_blood_analysis_lifecycle import EventStream
from test_blood_java import FIXTURES, copy_sources, java_analysis, target


class JavaRefresh(SavedQuery, unittest.TestCase):
    def artifact(self):
        request = dict(root=str(self.project), op='read', artifact='', second='', metadata='')
        data = subprocess.run([self.probe], input=b'storage:' + json.dumps(request).encode(),
                              cwd=self.root, env=self.env, capture_output=True, timeout=30, check=True)
        return json.loads(data.stdout)['graph']

    def publication(self, stream, run):
        stream.deadline = time.monotonic() + 360
        while True:
            notice = stream.read()
            self.assertEqual(notice['kind'], 'activity', notice)
            activity = notice['activity']
            self.assertNotIn(activity['state'], ('failed', 'cancelled'), activity)
            if activity['state'] == 'published':
                self.assertEqual(activity['run'], run)
                self.assertTrue(activity['metrics']['complete'])
                return activity

    def test_owned_bytecode_and_source(self):
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(FIXTURES.parent)
        copy_sources('maven', self.project)
        root = self.project / 'standalone'
        build = target('maven', root)
        source = root / 'src/main/java/fixture/Standalone.java'
        output = root / 'target/classes/fixture/Standalone.class'

        # Count native goals outside the observed checkout, including no-op builds.
        launches = self.root / 'maven-invocations'
        mvn = shutil.which('mvn', path=self.env['PATH'])
        self.assertIsNotNone(mvn)
        wrapper = root / 'mvnw'
        wrapper.write_text('#!/bin/sh\n'
                           f'echo mvn >> {shlex.quote(str(launches))}\n'
                           f'exec {shlex.quote(mvn)} "$@"\n')
        wrapper.chmod(0o755)
        java_analysis(self, self.reference, build)
        reference = self.artifact()['analysis']['refresh_inputs']
        self.assertIn('@repo/standalone/target/classes', reference['owned_bytecode_directories'])
        self.assertEqual(reference['binding_policy'], 'direct.v1')

        request = dict(version=1, project=str(self.project), roots=[], infer_linked_roots=True,
                       targets=[dict(build, language='java')])
        with tempfile.TemporaryFile(dir=self.root) as diagnostics, subprocess.Popen(
            [self.engine, 'analysis-session'], cwd=self.root, env=self.env, bufsize=0,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=diagnostics,
        ) as process:
            try:
                stream = EventStream(process)
                process.stdin.write(json.dumps(request).encode() + b'\n')
                cold = self.publication(stream, 1)
                self.assertEqual(self.artifact()['analysis']['refresh_inputs'], reference)
                initial = launches.read_bytes()

                # As in the Rust preparation test, alter only debug/parameter
                # metadata while keeping source bytes and method identities fixed.
                replacement = self.root / 'external-classes'
                replacement.mkdir()
                javac = Path(self.env.get('JAVA_HOME', '')) / 'bin/javac'
                subprocess.run([str(javac) if javac.is_file() else 'javac', '--release', '17',
                                '-g:lines,source', '-parameters', '-d', replacement, source],
                               cwd=self.root, env=self.env, check=True, timeout=90)
                revised = replacement / 'fixture/Standalone.class'
                self.assertNotEqual(revised.read_bytes(), output.read_bytes())
                revised.replace(output)
                warm = self.publication(stream, 2)
                self.assertNotEqual(warm['generation'], cold['generation'])
                self.assertEqual(launches.read_bytes(), initial)
                counters = warm['metrics']['counters']
                self.assertEqual(counters['preparation.reused'], 1)
                self.assertEqual(counters.get('extraction.reused', 0), 0)
                self.assertGreater(counters['java.source_inventories'], 0)
                self.assertEqual(self.artifact()['analysis']['refresh_inputs'], reference)

                # Application-only inputs require a new artifact, but neither a
                # native build nor another bytecode inventory.
                layers = self.project / '.codecallnavigator/layers.yml'
                layers.parent.mkdir(exist_ok=True)
                layers.write_text('version: 1\n')
                reused = self.publication(stream, 3)
                self.assertNotEqual(reused['generation'], warm['generation'])
                self.assertEqual(launches.read_bytes(), initial)
                counters = reused['metrics']['counters']
                self.assertEqual(counters['preparation.reused'], 1)
                self.assertEqual(counters['extraction.reused'], 1)
                self.assertEqual(counters.get('java.source_inventories', 0), 0)

                source.write_text(source.read_text().replace('leaf()', 'revisedLeaf()'))
                changed = self.publication(stream, 4)
                self.assertNotEqual(changed['generation'], reused['generation'])
                self.assertGreater(len(launches.read_bytes()), len(initial))
                self.assertIn('revisedLeaf', {node['label'] for node in self.artifact()['nodes']})
            finally:
                process.stdin.close()
                try:
                    process.wait(timeout=30)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                    raise
                diagnostics.seek(0)
                self.assertEqual(process.returncode, 0, diagnostics.read(2000))
