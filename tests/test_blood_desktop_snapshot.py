"""Only real detached builds, publication and rebind can prove snapshot isolation."""
import json
import subprocess
import unittest

from test_blood_snapshots import SnapshotFixture


class DesktopSnapshots(SnapshotFixture, unittest.TestCase):
    def test_prepare_choose_fail_and_refresh_across_both_engines(self):
        # Discovered in the worktree, absent in the commit. Failing after
        # detached checkout must preserve both the current graph and Git state.
        scratch = self.project / 'tsconfig.local.json'
        scratch.write_bytes(self.config.read_bytes())
        original = self.source.read_text()
        registrations = self.git('worktree', 'list', '--porcelain')
        for label, engine in [('rust', self.reference), ('blood', self.engine)]:
            with self.subTest(engine=label):
                self.library = self.root / f'graphs-{label}'
                self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(self.library)
                self.source.write_text(original.replace('7', '8'))
                active = self.serve(self.base)[-1]['digest']
                edited = original.replace('7', '9')
                self.source.write_text(edited)
                before = self.git('status', '--porcelain')
                probe = subprocess.run(
                    [self.probe.with_name('desktop-probe'), 'snapshots', engine, self.project],
                    env=self.env, cwd=self.root, capture_output=True, timeout=300)
                self.assertEqual(probe.returncode, 0, (probe.stdout, probe.stderr))
                report = json.loads(probe.stdout)
                self.assertEqual(report['active'], active)
                self.assertEqual(report['commit'], self.commit)
                self.assertNotEqual(report['refreshed'], active)
                self.assertEqual(report['failure'], 'failed')
                saved = self.compare(dict(kind='status'))
                self.assertIsNone(saved['error'])
                self.assertEqual(report['refreshed'], saved['generation'])
                self.assertEqual(report['freshness'], saved['freshness']['input_status'])
                records = self.status(self.project, 'release')['snapshots']
                self.assertEqual(len(records), 2)
                variants = {json.loads(row['identity']['selection'])['analyzers'][0]['path']: row
                            for row in records}
                self.assertEqual(report['chosen'], variants['@repo/tsconfig.json']['id'])
                self.assertEqual(report['base'], variants['@repo/tsconfig.json']['digest'])
                self.assertEqual(report['alternate'], variants['@repo/tsconfig.alt.json']['id'])
                self.assertEqual(self.git('worktree', 'list', '--porcelain'), registrations)
                self.assertFalse(list(self.root.glob('ccnavigator-snapshot-*')))
                self.assertEqual(self.git('status', '--porcelain'), before)
                self.assertEqual(self.source.read_text(), edited)
