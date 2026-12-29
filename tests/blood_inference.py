"""Paired executable and catalog fixture shared by framework inference tests."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from blood_saved_query import SavedQuery


ROOT = Path(__file__).resolve().parents[1]


def target(kind, language, path):
    return dict(kind=kind, language=language, path=str(path), label=path.name)


class InferenceFixture(SavedQuery):
    def setUp(self):
        super().setUp()
        self.env.update(CODECALLNAVIGATOR_RESOURCES=str(ROOT), TMPDIR=str(self.root))
        self.binaries = [(self.reference, self.root / 'rust-library'),
                         (self.engine, self.root / 'blood-library')]

    def write(self, relative, text):
        path = self.project / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def web(self, source):
        options = dict(strict=True, skipLibCheck=True, types=[], noEmit=True, target='ES2023',
                       module='esnext', moduleResolution='bundler', jsx='react-jsx')
        config = self.write('web/tsconfig.json', json.dumps(dict(
            compilerOptions=options, include=['src/**/*.ts', 'src/**/*.tsx'])))
        modules = Path(os.environ['CODECALLNAVIGATOR_TS_NODE_MODULES']).resolve(strict=True)
        (config.parent / 'node_modules').symlink_to(modules, target_is_directory=True)
        self.write('web/src/client.ts', source)
        return target('typescript', 'typescript', config)

    def serve(self, binary, request, failure):
        # The request stream must stay open. EOF cancels analysis, while bounded
        # pipes can stall a complete compiler input report before process exit.
        with tempfile.TemporaryFile(dir=self.root) as out, tempfile.TemporaryFile(dir=self.root) as err:
            with subprocess.Popen([binary, 'serve-once'], cwd=self.root, env=self.env,
                                  stdin=subprocess.PIPE, stdout=out, stderr=err) as proc:
                try:
                    proc.stdin.write(json.dumps(request).encode() + b'\n')
                    proc.stdin.flush()
                    proc.wait(timeout=360)
                finally:
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
            out.seek(0)
            err.seek(0)
            events = [json.loads(line) for line in out]
            self.assertEqual(proc.returncode, 2 if failure else 0, (binary, err.read(2000), events[-1:]))
        self.assertEqual(events[0], dict(event='hello', version=2))
        self.assertEqual(events[-1]['event'], 'failed' if failure else 'complete', events[-1])
        self.progress.append([e['message'] for e in events if e['event'] == 'progress'])
        return events[-1]

    def analyze(self, targets, *, disabled=False, failure=False):
        request = dict(command='analyze', version=2, failure_version=2, project=str(self.project),
                       roots=[], targets=targets)
        self.env.pop('CODECALLNAVIGATOR_DISABLE_INFERENCE_CACHE', None)
        if disabled:
            self.env['CODECALLNAVIGATOR_DISABLE_INFERENCE_CACHE'] = '1'
        self.progress = []
        events = []
        for binary, library in self.binaries:
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            events.append(self.serve(binary, request, failure))
        if not failure:
            self.events = events
        return events

    def assert_fields(self, expected, actual, path):
        # Stop on the first mismatched field rather than formatting the whole IR.
        if isinstance(expected, dict) and isinstance(actual, dict):
            self.assertEqual(expected.keys(), actual.keys(), path)
            for key, value in expected.items():
                self.assert_fields(value, actual[key], f'{path}.{key}')
        elif isinstance(expected, list) and isinstance(actual, list):
            self.assertEqual(len(expected), len(actual), path)
            for i, (left, right) in enumerate(zip(expected, actual)):
                self.assert_fields(left, right, f'{path}[{i}]')
        else:
            self.assertEqual(expected, actual, path)

    def paired(self, query):
        rows = []
        for (binary, library), event in zip(self.binaries, self.events):
            self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(library)
            roots = [root for root in event['roots'] if root[0] != 'repo']
            response = self.once(binary, self.request(query, event['digest'], roots))
            self.assertIsNone(response['error'])
            self.assertEqual(response['generation'], event['digest'])
            rows.append(response['result'])
        self.assert_fields(rows[0], rows[1], query['kind'])
        return rows[1]
