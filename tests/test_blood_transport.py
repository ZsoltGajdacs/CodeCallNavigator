"""Real process streams prove flush order, split input, EOF and stdout isolation."""
import json
import os
from pathlib import Path
import select
import shutil
import subprocess
import tempfile
import unittest


def wire(value):
    return json.dumps(value, ensure_ascii=False).encode() + b'\n'


class EngineTransport(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.project = self.root / 'graph é'
        self.project.mkdir()
        self.engine = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'cold/engine'
        self.reference = Path(os.environ['CODECALLNAVIGATOR_TEST_ENGINE'])
        self.env = dict(os.environ, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.root / 'graphs'))
        self.env.pop('CODECALLNAVIGATOR_RESOURCES', None)
        self.base = dict(version=2, project=str(self.project))

    def invoke(self, verb, data, status, executable=None):
        # A finite input file has deterministic EOF even for an instant response.
        with tempfile.TemporaryFile(dir=self.root) as stream:
            stream.write(data)
            stream.seek(0)
            p = subprocess.run([executable or self.engine, verb], stdin=stream, capture_output=True,
                               timeout=15, cwd=self.root, env=self.env)
        self.assertEqual(p.returncode, status, p.stderr[:1000])
        return [json.loads(line) for line in p.stdout.splitlines()]

    def test_query_frames(self):
        valid = dict(self.base, query={'kind': 'status'})
        selection = dict(kind='architecture', selection='Spring')
        cases = [
            (wire(valid), 'graph_missing'),
            (wire(dict(valid, version=3)), 'unsupported_version'),
            (wire(dict(valid, roots=[['repo', '.']])), 'invalid_request'),
            (wire(dict(valid, query=selection)), 'graph_missing'),
            (wire(dict(valid, query=dict(selection, selection='bad'))), 'invalid_request'),
            (wire(dict(valid, query=dict(kind='neighbors', limits={'nodes': -1}))), 'invalid_request'),
            (wire(dict(valid, query=dict(kind='freshness', observation_version=99))), 'unsupported_freshness_version'),
            (b'not-json\n', 'invalid_request'), (b'\xff\n', 'invalid_request'),
            (wire(valid).rstrip(), 'graph_missing'),
        ]
        for executable in [self.reference, self.engine]:
            with self.subTest(executable=executable):
                rows = self.invoke('query-session', b''.join(data for data, _ in cases), 0, executable)
                self.assertEqual([r['error']['code'] for r in rows], [code for _, code in cases])
                for row in rows:
                    self.assertEqual(row, dict(version=2, generation=None, result=None, freshness=None, error=row['error']))
                self.assertEqual(self.invoke('query', wire(valid), 2, executable), rows[:1])
                self.assertEqual(self.invoke('query-session', b'', 0, executable), [])
                self.assertEqual(self.invoke('query', wire(valid)*2, 2, executable)[0]['error']['code'],
                                 'invalid_request')
                for verb in ('query-session', 'query'):
                    large = self.invoke(verb, b'x'*(4194304+1), 2, executable)
                    self.assertEqual(large[0]['error']['message'], 'Query request exceeds 4 MiB')

    def test_machine_and_session(self):
        hello = dict(event='hello', version=2)
        for executable in [self.reference, self.engine]:
            for command, expected in [('discover', dict(event='discovered', targets=[])),
                                      ('clear_cache', dict(event='cache_cleared', removed_files=0))]:
                self.assertEqual(self.invoke('serve-once', wire(dict(self.base, command=command)), 0,
                                             executable), [hello, expected])
            for bad in [b'', b'{\n', wire(dict(self.base, command='discover', version=1)),
                        wire(dict(self.base, command='discover', unknown=True))]:
                events = self.invoke('serve-once', bad, 2, executable)
                self.assertEqual(events[0], hello)
                self.assertEqual(set(events[1]), {'event', 'message'})
                self.assertEqual(events[1]['event'], 'failed')
            self.assertEqual(self.invoke('analysis-session', b'', 0, executable), [])
            failed, = self.invoke('analysis-session', b'bad\n', 2, executable)
            self.assertEqual((failed['kind'], failed['sequence'], failed['version']), ('failed', 1, 1))
            self.assertEqual(failed['error']['code'], 'analysis_session_failed')

        session = dict(self.base, version=1, roots=[], targets=[], infer_linked_roots=False)
        self.assertEqual(self.invoke('analysis-session', wire(session), 0), [])
        bad_control = wire(dict(command='cancel_refresh', version=9))
        rejected, = self.invoke('analysis-session', wire(session)+bad_control, 2)
        self.assertEqual(rejected['kind'], 'failed')
        request = dict(self.base, command='analyze', targets=[], roots=[])
        for version in [None, 0, 1, 2, 3]:
            body = request if version is None else dict(request, failure_version=version)
            for control in [b'', b'cancel\n', wire(dict(version=2, command='cancel'))]:
                events = self.invoke('serve-once', wire(body)+control, 2)
                self.assertEqual(events[0], hello)
                self.assertEqual(events[1]['event'], 'failed')
                if version in (1, 2):
                    self.assertEqual(events[1]['code'], 'cancelled')
                else:
                    self.assertEqual(set(events[1]), {'event', 'message'})

        # No EOF until the engine has acknowledged the control frame.
        for control in [b'cancel\n', wire(dict(command='cancel', version=2))]:
            with subprocess.Popen([self.engine, 'serve-once'], cwd=self.root, env=self.env, bufsize=0,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
                try:
                    p.stdin.write(wire(dict(request, failure_version=2)) + control)
                    for key, value in [('event', 'hello'), ('code', 'cancelled')]:
                        self.assertTrue(select.select([p.stdout], [], [], 5)[0])
                        self.assertEqual(json.loads(p.stdout.readline())[key], value)
                    self.assertEqual(p.wait(timeout=5), 2)
                finally:
                    if p.poll() is None:
                        p.kill()

    def test_interactive_pipe(self):
        for verb in ['serve-once', 'query-session']:
            with subprocess.Popen([self.engine, verb], cwd=self.root, env=self.env, bufsize=0,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
                try:
                    if verb == 'serve-once':
                        self.assertTrue(select.select([p.stdout], [], [], 5)[0])
                        self.assertEqual(json.loads(p.stdout.readline()), {'event': 'hello', 'version': 2})
                        p.terminate()
                        out, _ = p.communicate(timeout=5)
                        self.assertEqual(json.loads(out)['event'], 'failed')
                        self.assertEqual(p.returncode, 2)
                    else:
                        data = wire(dict(self.base, query={'kind': 'status'}))
                        i = data.index(b'\xc3')+1
                        p.stdin.write(data[:i])
                        self.assertFalse(select.select([p.stdout], [], [], .05)[0])
                        p.stdin.write(data[i:])
                        self.assertTrue(select.select([p.stdout], [], [], 5)[0])
                        self.assertEqual(json.loads(p.stdout.readline())['error']['code'], 'graph_missing')
                        self.assertEqual(p.communicate(timeout=5), (b'', b''))
                        self.assertEqual(p.returncode, 0)
                finally:
                    if p.poll() is None:
                        p.kill()

    def test_relocated_identity(self):
        installed = self.root / 'Installed Engine'
        binary = installed / 'bin/ccnavigator'
        binary.parent.mkdir(parents=True)
        shutil.copy2(self.engine, binary)
        internal = binary.with_name('codecallnavigator-engine')
        shutil.copy2(self.engine, internal)
        self.env['PATH'] = str(binary.parent)
        for name in (internal.name, binary.name):
            self.assertEqual(self.invoke('capabilities', b'', 0, name)[0]['query_version'], 2)
        resource = installed / 'Resources'
        (resource / 'analyzers').mkdir(parents=True)
        (resource / 'analyzers.lock.json').write_text('{}')
        for name in (internal.name, binary.name):
            self.assertEqual(self.invoke('capabilities', b'', 2, name), [])
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(resource)
        self.assertEqual(self.invoke('capabilities', b'', 2), [])
