"""Only actual CLI workers can establish discovery, publication and cache clearing agree."""
import json
import subprocess
import unittest

from test_blood_analysis import AnalysisFixture


class DesktopWorkflow(AnalysisFixture, unittest.TestCase):
    def test_scan_rescan_analyze_clear(self):
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.engine.parents[1] / 'Resources')
        linked = self.root / 'linked files'
        linked.mkdir()
        alias = self.root / 'folder alias'
        alias.symlink_to(self.project, target_is_directory=True)
        for engine in (self.reference, self.engine):
            with self.subTest(engine=engine):
                proc = subprocess.run([self.probe.with_name('desktop-probe'), 'workflow',
                                       engine, alias, linked], cwd=self.root, env=self.env,
                                      stdin=subprocess.DEVNULL, capture_output=True, timeout=180)
                self.assertEqual(proc.returncode, 0, (proc.stderr[-1200:], proc.stdout[:1500]))
                report = json.loads(proc.stdout)
                self.assertRegex(report['generation'], r'^[0-9a-f]{64}$')
                self.assertEqual((report['nodes'], report['edges']), (3, 1))
                self.assertIn('Publishing the graph…', report['log'])
                self.assertGreater(report['ms'], 0)
                self.assertRegex(report['cache'], r'^Cache entries removed: [0-9]+$')
                self.assertIs(report['ready'], True)
