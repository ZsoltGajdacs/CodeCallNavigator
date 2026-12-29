"""Real catalog, filesystem and CLI boundaries for verification and live revisions."""

import json
import os
import subprocess
import unittest

from blood_saved_query import SavedQuery


ABC = '6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85'
FRESH = dict(kind='freshness', observation_version=1)


class BloodObservation(SavedQuery, unittest.TestCase):
    def analyzed(self, inputs, roots=('repo',)):
        graph = self.graph()
        graph['analysis'] = dict(version=1, roots=list(roots), targets=[], engine_versions='{}',
                                 observation_policy='scoped_v1', inputs=inputs, limitations=[])
        return graph

    def observe(self, generation, roots=None):
        request = self.request(FRESH, generation, roots)
        results = []
        for binary in (self.reference, self.engine):
            row = self.once(binary, request)
            self.assertIsNone(row['error'], row)
            self.assertGreaterEqual(row['result'].pop('verification_milliseconds'), 0)
            self.assertEqual(row['generation'], generation)
            self.assertEqual(row['result']['generation'], generation)
            results.append(row)
        self.assertEqual(*results)
        return results[1]['result']

    def verify(self, generation, code, *extra):
        reports = []
        for binary in (self.reference, self.engine):
            output = subprocess.run([binary, 'verify', '--project', self.project, *extra],
                                    capture_output=True, timeout=20, cwd=self.root, env=self.env)
            self.assertEqual((output.returncode, output.stderr), (code, b''), output.stdout)
            report = json.loads(output.stdout)
            self.assertEqual(report['digest'], generation)
            if code == 2:
                self.assertFalse(report['contract_valid'])
                self.assertEqual(report['reasons'][0]['code'], 'invalid_contract')
                # The two storage implementations supply their own I/O context.
                self.assertTrue(report['reasons'][0].pop('detail'))
            reports.append(report)
        self.assertEqual(*reports)
        return reports[1]

    def test_revision_tracks_descendants_independently_of_recorded_membership(self):
        # Only a real walk proves a new descendant and an equal-size edit with
        # restored timestamps reach the revision through a recorded ancestor.
        folder = self.project / 'src/abc'
        folder.mkdir(parents=True)
        graph = self.analyzed([dict(path='@repo/src', kind='directory', hash=ABC,
                                    excluded_children=['ignored'])])
        generation = self.publish(graph)
        first = self.observe(generation)
        self.assertEqual(first['input_status'], 'match')
        self.assertTrue(first['coverage']['complete'])
        self.assertFalse(first['coverage']['certifies_build'])
        revision = first['input_revision']
        self.assertEqual(len(revision), 64)
        (folder.parent / 'ignored').mkdir()
        (folder.parent / 'ignored/out').write_bytes(b'ignored')
        (folder / '.hidden').mkdir()
        (folder / '.hidden/new').write_bytes(b'ignored')
        (folder / 'alias').symlink_to(folder)
        self.assertEqual(self.observe(generation), first)

        nested = folder / 'source.ts'
        nested.write_bytes(b'abc')
        before = self.observe(generation)
        self.assertNotEqual(before['input_revision'], revision)
        stat = nested.stat()
        nested.write_bytes(b'def')
        os.utime(nested, ns=(stat.st_atime_ns, stat.st_mtime_ns))
        after = self.observe(generation)
        self.assertNotEqual(after['input_revision'], before['input_revision'])
        self.assertEqual(self.verify(generation, 0)['input_status'], 'match')
        nested.unlink()
        self.assertEqual(self.observe(generation), first)

    def test_verification_full_reasons_and_corrupt_manifest(self):
        # Query limits must leave the complete report accessible, even after
        # catalog publication. A broken manifest must never appear current.
        inputs = [dict(kind='file', path=f'@repo/missing-{i:02}', hash=ABC) for i in range(70)]
        generation = self.publish(self.analyzed(inputs))
        current = self.observe(generation)
        self.assertEqual(current['input_status'], 'stale')
        self.assertTrue(current['coverage']['complete'])
        self.assertEqual(current['reasons_total'], 70)
        self.assertEqual(current['omitted_reasons'], 70 - len(current['reasons']))
        self.assertGreater(current['omitted_reasons'], 0)
        self.assertEqual(len(self.verify(generation, 1)['reasons']), 70)
        self.manifest.write_bytes(b'{}')
        self.verify(generation, 2)
        self.assertEqual(self.compare(FRESH, generation)['error']['code'], 'invalid_graph')

    def test_root_mapping_and_legacy_generation_binding(self):
        # Logical mappings change per request. A missing checkout must remain
        # distinguishable from a missing file inside an available checkout.
        legacy = self.publish(self.graph())
        observed = self.observe(legacy)
        self.assertFalse(observed['coverage']['complete'])
        self.assertIsNone(observed['input_revision'])
        self.assertEqual(self.verify(legacy, 1)['input_status'], 'unverifiable')
        shared = self.project / 'shared'
        shared.mkdir()
        (shared / 'abc').write_bytes(b'abc')
        mapping = [['lib', 'shared']]
        graph = self.analyzed([dict(kind='file', path='@lib/abc', hash=ABC)], ('lib', 'repo'))
        generation = self.publish(graph, roots=mapping)
        self.assertEqual(self.compare(FRESH, legacy)['error']['code'], 'generation_mismatch')
        missing = self.observe(generation)
        self.assertFalse(missing['coverage']['complete'])
        self.assertEqual(missing['reasons'][0]['code'], 'unavailable_root')
        self.assertEqual(self.verify(generation, 1)['input_status'], 'unverifiable')
        self.assertEqual(self.observe(generation, mapping)['input_status'], 'match')
        self.assertEqual(self.verify(generation, 0, '--root', 'lib=shared')['input_status'], 'match')
        (shared / 'abc').unlink()
        changed = self.observe(generation, mapping)
        self.assertTrue(changed['coverage']['complete'])
        self.assertEqual(changed['input_status'], 'stale')
