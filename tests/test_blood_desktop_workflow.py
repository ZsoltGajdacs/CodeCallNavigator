"""Only real CLI workers expose in-flight compiler cancellation and nested target attribution.
A fresh process checks that the successful retry survives cache clearing and session restart.
"""
from contextlib import closing
import json
import sqlite3
import subprocess
import unittest

from test_blood_analysis import AnalysisFixture


class DesktopWorkflow(AnalysisFixture, unittest.TestCase):
    def invoke(self, *args):
        proc = subprocess.run([self.probe.with_name('desktop-probe'), *args],
                              cwd=self.root, env=self.env, stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=180)
        self.assertEqual(proc.returncode, 0, (proc.stderr[-1200:], proc.stdout[:1500]))
        return json.loads(proc.stdout)

    def test_scan_rescan_analyze_clear(self):
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.engine.parents[1] / 'Resources')
        linked = self.root / 'linked files'
        linked.mkdir()
        alias = self.root / 'folder alias 项目'
        alias.symlink_to(self.project, target_is_directory=True)
        empty = self.root / '空目录'
        empty.mkdir()
        nested = self.project / 'broken'
        nested.mkdir()
        (nested / 'tsconfig.json').write_bytes(self.config.read_bytes())
        (nested / 'main.ts').write_text('export const invalid: number = "text";\n')
        for index, engine in enumerate((self.reference, self.engine)):
            with self.subTest(engine=engine):
                # Both runs must start without a published generation.
                self.env['CODECALLNAVIGATOR_GRAPH_LIBRARY'] = str(self.root / f'graphs-{index}')
                database = self.root / f'session-{index}' / 'ccn-blood-v1.sqlite3'
                database.parent.mkdir()
                report = self.invoke('workflow', engine, alias, linked, empty, database)
                self.assertRegex(report['generation'], r'^[0-9a-f]{64}$')
                self.assertEqual((report['nodes'], report['edges']), (3, 1))
                self.assertIn('Publishing the graph…', report['log'])
                self.assertGreater(report['ms'], 0)
                self.assertRegex(report['cache'], r'^Cache entries removed: [0-9]+$')
                self.assertIs(report['ready'], True)
                self.assertRegex(report['cancelled_at'], r'^(Preparing|Extracting) ')
                self.assertIn('Project TypeScript check failed', report['failure'])
                self.assertIn('broken/tsconfig.json. Showing the last successful graph.', report['failure'])
                self.assertIn('1 project', report['details'][0])
                self.assertRegex(report['details'][1], r'broken/main\.ts:1:\d+ · TS2322 · ')
                self.assertRegex(report['retried'], r'^[0-9a-f]{64}$')
                restored = self.invoke('workspace', engine, database, '-', 'read')
                self.assertEqual(restored['project'], str(self.project))
                self.assertEqual(restored['generation'], report['retried'])
                self.assertEqual(restored['active_folder'], str(alias))
                self.assertEqual(restored['recents'], [str(alias), str(empty)])
                with closing(sqlite3.connect(database)) as db:
                    session, = db.execute('SELECT session FROM workspace').fetchone()
                settings = json.loads(session)
                self.assertEqual(settings['linked_roots'][str(alias)], [['shared', str(linked)]])
                self.assertEqual(settings['selected_targets'],
                                 [dict(path=str(self.config), kind='typescript')])
