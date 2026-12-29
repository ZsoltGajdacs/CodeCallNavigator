"""Git index, object database and filesystem evidence must agree across the engines."""

import json
import subprocess
import unittest

from test_blood_snapshots import SnapshotFixture


class BloodGitChanges(SnapshotFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        (self.project / '.git/info/exclude').write_text('node_modules/\n')
        self.changes = dict(kind='git_comparison_changes', base='release', selection=dict(kind='list'))

    def test_worktree_binding_and_committed_object_capture(self):
        # Real Git is needed for packed blobs, staged deletes with recreated
        # files, symlink modes and binding changes between independent requests.
        self.git('rm', '--cached', self.alternate.name)
        self.source.write_text('export const staged = 1;\n')
        self.git('add', self.source.name)
        self.source.write_bytes(b'export const worktree = 2;\r\n')
        note = self.project / 'new file.txt'
        note.write_bytes(b'two\r\ntwo\r\nthree')
        (self.project / 'binary.dat').write_bytes(b'\x00' + b'x' * 70000)
        (self.project / 'alias').symlink_to(self.source.name)
        status = self.git('status', '--porcelain')
        result = self.compare(self.changes)['result']
        self.assertIsNone(result.get('graph_comparison_id'))
        rows = {r['file']: r['id'] for r in result['changes']}
        self.assertEqual(set(rows), {'main.ts', note.name, 'binary.dat', 'alias'})
        follow = dict(self.changes, expected_comparison=result['comparison_id'])
        for name, row in rows.items():
            detail = self.compare(dict(follow, selection=dict(kind='source_diff', id=row)))['result']
            if name in ('main.ts', note.name):
                self.assertEqual(detail['status'], 'ready')
                self.assertTrue(detail['hunks'])
            else:
                self.assertEqual(detail['status'], 'unavailable')
                self.assertTrue(detail['reason'])
        page = dict(follow, selection=dict(kind='list', limit=1, offset=1))
        self.assertEqual(self.compare(page)['result']['changes'], result['changes'][1:2])
        self.assertEqual(self.compare(self.changes, '0'*64)['error']['code'], 'invalid_request')
        self.assertEqual(self.git('status', '--porcelain'), status)
        self.assertFalse(self.library.exists())
        note.write_text('another untracked version')
        self.assertEqual(self.compare(page)['error']['code'], 'comparison_mismatch')

        self.git('commit', '-qm', 'Staged changes')
        committed = self.compare(dict(self.changes, head='HEAD'))['result']
        self.assertEqual({r['file'] for r in committed['changes']}, {'main.ts', self.alternate.name})
        self.assertNotEqual(committed['comparison_id'], result['comparison_id'])
        self.assertFalse(self.library.exists())

    def test_tracked_impact_and_saved_enrichment(self):
        # The real compiler and retained catalog are required to match old
        # line ranges to saved symbols and check optional WORKTREE enrichment.
        impact = dict(kind='impact_preview', base='release')
        self.assertEqual(self.compare(impact)['error']['code'], 'snapshot_missing')
        baseline = self.serve(self.base)[-1]
        record = baseline['retention']['snapshot']
        self.source.write_text(self.source.read_text().replace('7', '8'))
        (self.project / 'untracked.txt').write_text('Not tracked\n')
        preview = self.compare(dict(impact, base_snapshot=record))['result']
        self.assertTrue(preview['coverage']['tracked_only'])
        self.assertEqual(preview['coverage']['changed_paths'], 1)
        self.assertTrue(preview['records'])
        for binary in (self.reference, self.engine):
            data = subprocess.check_output([binary, 'impact-preview', '--project', self.project,
                                            '--base', 'release', '--base-snapshot', record],
                                           cwd=self.root, env=self.env, timeout=30)
            self.assertEqual(json.loads(data), preview)
        self.assertEqual(self.query()['generation'], baseline['digest'])
        changes = self.compare(self.changes)['result']
        self.assertTrue(changes['graph_comparison_id'])
        self.assertEqual(changes['graph_freshness']['digest'], baseline['digest'])
        self.assertEqual(self.compare(dict(impact, head='HEAD'))['result']['records'], [])
