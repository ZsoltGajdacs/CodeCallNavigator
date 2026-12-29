"""Only the actual compiler, process transport and library can prove publication atomicity."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from blood_saved_query import SavedQuery


def wire(value):
    return json.dumps(value, ensure_ascii=False).encode() + b'\n'


class AnalysisFixture(SavedQuery):
    def setUp(self):
        super().setUp()
        # Keep the library and temporary compiler output outside watched directories.
        self.env.pop('CODECALLNAVIGATOR_DISABLE_INFERENCE_CACHE', None)
        self.library = self.root / 'graphs'
        self.env.update(CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library), TMPDIR=str(self.root))
        compiler = Path(os.environ['CODECALLNAVIGATOR_TS_NODE_MODULES']).resolve() / 'typescript'
        modules = self.project / 'node_modules'
        modules.mkdir()
        (modules / 'typescript').symlink_to(compiler, target_is_directory=True)
        self.config = self.project / 'tsconfig.json'
        options = dict(strict=True, noEmit=True, types=[], target='ES2023',
                       module='esnext', moduleResolution='bundler')
        self.config.write_text(json.dumps(dict(compilerOptions=options, files=['main.ts'])))
        self.source = self.project / 'main.ts'
        self.source.write_text('function leaf(): number { return 7; }\n'
                               'export function run(): number { return leaf(); }\n')
        self.target = dict(path=str(self.config), kind='typescript', language='typescript', label='tsconfig.json')
        self.base = dict(version=2, command='analyze', targets=[self.target], roots=[],
                         project=str(self.project), failure_version=2)

    def query(self, kind='status', executable=None):
        return self.once(executable or self.engine, self.request(dict(kind=kind)))

    def serve(self, request, status=0):
        # EOF requests cancellation. Keep stdin open through process exit and
        # drain to files so a large fingerprint report cannot block the writer.
        with tempfile.TemporaryFile(dir=self.root) as out, tempfile.TemporaryFile(dir=self.root) as err:
            with subprocess.Popen([self.engine, 'serve-once'], cwd=self.root, env=self.env,
                                  stdin=subprocess.PIPE, stdout=out, stderr=err) as proc:
                try:
                    proc.stdin.write(wire(request))
                    proc.stdin.flush()
                    proc.wait(timeout=90)
                finally:
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
            out.seek(0)
            err.seek(0)
            events = [json.loads(line) for line in out]
            self.assertEqual(proc.returncode, status, (err.read(2000), events[-1:]))
        self.assertEqual(events[0], dict(event='hello', version=2))
        self.assertEqual([e['event'] for e in events[1:-1]], ['progress'] * (len(events) - 2))
        self.assertEqual(events[-1]['event'], 'complete' if status == 0 else 'failed')
        return events


class AnalysisPublication(AnalysisFixture, unittest.TestCase):
    def check_complete(self, events):
        self.assertEqual([e['message'] for e in events[1:-1]], [
            'Preparing analysis inputs…', 'Preparing TypeScript project tsconfig.json…', 'Extracting tsconfig.json',
            'Resolving graph relationships…', 'Encoding the graph…', 'Validating analyzed inputs…',
            'Publishing the graph…', 'Inference cache: 0 hits, 0 recomputed, 0 rejected',
        ])
        result = events[-1]
        self.assertEqual(result['roots'], [['repo', str(self.project)]])
        self.assertRegex(result['digest'], r'^[0-9a-f]{64}$')
        self.assertEqual(result['retention']['status'], 'working_only')
        self.assertTrue(result['retention']['reason'])
        self.assertTrue(json.loads(result['engine_versions']))
        inputs = {item['path'] for item in result['fingerprints']}
        self.assertTrue({str(self.config), str(self.source)} <= inputs)
        times = {item['path']: item['modified_ns'] for item in result['fingerprints']}
        self.assertEqual(times[str(self.source)], self.source.stat().st_mtime_ns)
        metrics = result['metrics']
        self.assertEqual(metrics['schema'], 'codecallnavigator.performance.v1')
        self.assertIs(metrics['complete'], True)
        self.assertGreater(metrics['elapsed_milliseconds'], 0)
        self.assertIsInstance(metrics['counters'], dict)
        stages = metrics['stages']
        self.assertAlmostEqual(stages['analysis']['milliseconds'], sum(
            stages[name]['milliseconds'] for name in ('preparation', 'normalization', 'composition')))
        for stage in ('analysis', 'selection', 'preparation', 'normalization', 'composition',
                      'encoding', 'verification', 'publication', 'inference.boundaries', 'inference.cache_commit'):
            row = metrics['stages'][stage]
            self.assertEqual(set(row), {'calls', 'milliseconds'})
            self.assertGreaterEqual(row['calls'], 1)
            self.assertGreaterEqual(row['milliseconds'], 0)
        return result['digest']

    def check_saved(self, digest):
        status = self.compare(dict(kind='status'), digest)
        self.assertIsNone(status['error'])
        self.assertEqual(status['generation'], digest)
        self.assertEqual((status['result']['nodes'], status['result']['edges']), (3, 1))
        report = status['freshness']
        self.assertTrue(report['contract_valid'])
        self.assertEqual(report['digest'], digest)
        # Compiler libraries and parent manifest probes outside the project
        # cannot be verified from a repo-only mapping.
        self.assertEqual(report['input_status'], 'unverifiable')
        self.assertEqual([item['code'] for item in report['reasons']], ['unmapped_input'])
        snapshot = self.compare(dict(kind='snapshot'), digest)['result']
        nodes = snapshot['nodes']
        self.assertEqual({n['label'] for n in nodes}, {'run', 'leaf', '<module:main.ts>'})
        module, = (n for n in nodes if n['kind'] == 'module')
        self.assertEqual(json.loads(module['id'])[-1], '<module>')
        for node in nodes:
            self.assertEqual(node['file'], str(self.source))
            self.assertEqual(node['build'], str(self.config))
            self.assertEqual(json.loads(node['id'])[:3], ['typescript', '@repo/tsconfig.json', '@repo/main.ts'])
        edge, = snapshot['edges']
        self.assertEqual((nodes[edge['from']]['label'], nodes[edge['to']]['label']), ('run', 'leaf'))
        self.assertEqual((edge['certainty'], edge['count']), ('direct', 1))

    def test_machine_publication_and_repeat(self):
        digest = self.check_complete(self.serve(self.base))
        self.check_saved(digest)
        repeat = dict(self.base, expected_generation=digest, targets=[self.target, self.target])
        self.assertEqual(self.check_complete(self.serve(repeat)), digest)
        self.source.write_text(self.source.read_text().replace('return 7', 'return 8'))
        self.assertEqual(self.query()['freshness']['input_status'], 'stale')
        changed = self.check_complete(self.serve(repeat))
        self.assertNotEqual(changed, digest)
        self.check_saved(changed)

    def test_cli_publication_and_failed_replacements(self):
        command = [self.engine, 'analyze', '--project', self.project]
        cli = subprocess.run(command, env=self.env, cwd=self.root, timeout=90, capture_output=True, text=True)
        self.assertEqual(cli.returncode, 0, cli.stderr)
        digest = self.query()['generation']
        self.assertEqual(cli.stdout, f'Published working graph ({digest})\n')
        self.check_saved(digest)
        manifest = self.project / 'unsupported.csproj'
        manifest.write_text('<Project>')
        unsupported = dict(path=str(manifest), kind='project', language='csharp', label=manifest.name)
        failed = self.serve(dict(self.base, targets=[self.target, unsupported]), 2)[-1]
        self.assertEqual(failed['code'], 'failed')
        self.assertEqual(failed['target']['target'], dict(path=str(manifest), kind='project'))
        self.assertEqual(self.query()['generation'], digest)
        self.config.write_text('{"compilerOptions":')
        for version in (None, 1, 2):
            with self.subTest(version=version):
                request = dict(self.base)
                if version is None:
                    del request['failure_version']
                else:
                    request['failure_version'] = version
                error = self.serve(request, 2)[-1]
                self.assertTrue(error['message'])
                if version is None:
                    self.assertEqual(set(error), {'event', 'message'})
                else:
                    self.assertEqual(error['code'], 'failed')
                    self.assertEqual(error['target']['target'], dict(path=str(self.config), kind='typescript'))
                    self.assertEqual(error['target']['phase'], 'preparation')
                    if version == 1:
                        self.assertNotIn('details', error)
                    else:
                        self.assertTrue(error['details']['origin'])
                self.assertEqual(self.query()['generation'], digest)
        failed = subprocess.run([*command, self.config], env=self.env, cwd=self.root,
                                timeout=90, capture_output=True)
        self.assertEqual(failed.returncode, 2)
        self.assertTrue(failed.stderr)
        self.assertEqual(failed.stdout, b'')
        self.assertEqual(self.query('snapshot', self.reference)['generation'], digest)
