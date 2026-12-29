"""Differential query fixture backed by the real local snapshot catalog."""
import json
import os
from pathlib import Path
import select
import subprocess
import time
import tempfile


class SavedQuery:
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.project = self.root / 'repo ü'
        self.project.mkdir()
        self.library = self.project / 'library'
        self.env = dict(os.environ, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library))
        self.env.pop('CODECALLNAVIGATOR_RESOURCES', None)
        build = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'cold'
        self.probe = build / 'probe'
        self.engine = build / 'engine'
        self.reference = Path(os.environ['CODECALLNAVIGATOR_TEST_ENGINE']).resolve()

    def use_packaged_engine(self):
        # Resource overrides in the shared environment are for the Rust
        # reference. Standalone Blood resolves only its adjacent resources.
        self.engine = (Path(os.environ['CARGO_TARGET_DIR']) / 'blood-cli/bin/codecallnavigator-engine').resolve(strict=True)

    def graph(self):
        nodes = [dict(id=key, project='demo', build='@repo/Cargo.toml', language='rust',
                      kind='method', label=label, signature=label+'()', namespace='demo',
                      container='Demo', file='@repo/main.rs', line=i+1,
                      is_test=False, is_generated=False)
                 for i, (key, label) in enumerate([('a', 'Alpha'), ('b', 'Beta')])]
        edge = {'from': 'a', 'to': 'b', 'count': 1, 'kind': 'call',
                'certainty': 'direct', 'provenance': 'compiler'}
        return dict(nodes=nodes, edges=[edge], diagnostics=[], roots=['@repo/'])

    def publish(self, graph, metadata=None, roots=None):
        artifact = json.dumps(dict(schema='codecallnavigator.graph.v2', graph=graph))
        request = dict(root=str(self.project), op='publish', artifact=artifact,
                       second='', metadata=json.dumps(metadata))
        proc = subprocess.run([self.probe], input=b'storage:' + json.dumps(request).encode(),
                              cwd=self.root, env=self.env, capture_output=True, timeout=30)
        self.assertEqual((proc.returncode, proc.stdout), (0, b'ok'), proc.stderr)
        self.manifest = Path(subprocess.check_output(
            [self.reference, 'graph-path', '--project', self.project], env=self.env,
            cwd=self.root, text=True, timeout=15).strip())
        status = self.once(self.reference, self.request({'kind': 'status'}, roots=roots))
        self.assertIsNone(status['error'])
        return status['generation']

    def request(self, query, expected=None, roots=None):
        return dict(version=2, project=str(self.project), roots=roots or [],
                    expected_generation=expected, query=query)

    def once(self, binary, request):
        p = subprocess.run([binary, 'query'], input=json.dumps(request).encode(),
                           capture_output=True, env=self.env, cwd=self.root, timeout=20)
        self.assertIn(p.returncode, (0, 2), p.stderr)
        row = json.loads(p.stdout)
        self.assertEqual(p.returncode, 2 if row['error'] else 0)
        return row

    def read_response(self, process):
        # A partial response must not stall until the entire suite times out.
        deadline = time.monotonic() + 15
        line = bytearray()
        while not line.endswith(b'\n'):
            left = deadline - time.monotonic()
            self.assertGreater(left, 0)
            self.assertTrue(select.select([process.stdout], [], [], left)[0])
            chunk = os.read(process.stdout.fileno(), 65536)
            self.assertTrue(chunk, 'Unexpected session EOF')
            line.extend(chunk)
        return json.loads(line)

    def equivalent(self, actual, reference):
        def normalized(row):
            if row['error']:
                self.assertTrue(row['error']['message'])
                return dict(row, error=row['error']['code'])
            return row
        self.assertEqual(normalized(actual), normalized(reference))

    def compare(self, query, expected=None, roots=None):
        request = self.request(query, expected, roots)
        reference = self.once(self.reference, request)
        actual = self.once(self.engine, request)
        self.equivalent(actual, reference)
        return actual
