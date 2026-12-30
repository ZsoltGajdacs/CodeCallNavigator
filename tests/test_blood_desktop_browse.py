"""CLI process, file ownership and SDK ranking require the real desktop probe."""
import json
import subprocess
import unittest

from blood_saved_query import SavedQuery


class DesktopBrowse(SavedQuery, unittest.TestCase):
    def probe_case(self, *args):
        process = subprocess.run([self.probe.with_name('desktop-probe'), *args],
                                 env=self.env, cwd=self.root, capture_output=True, timeout=100)
        self.assertEqual(process.returncode, 0, (process.stdout[:2000], process.stderr[:2000]))
        return process.stdout

    def test_lazy_tree_and_superseded_source(self):
        (self.project / 'main.rs').write_bytes(b'fn live() {}\r\n')
        folder = self.project / 'sub'
        folder.mkdir()
        (folder / 'child').touch()
        (self.project / 'alias').symlink_to(folder, target_is_directory=True)
        graph = self.graph()
        facts = {key: graph['nodes'][0][key] for key in ('file', 'build', 'language', 'project')}
        graph['architecture'] = dict(version=1, files=[dict(facts, content='fn π() {}\r\n')])
        self.publish(graph)
        for engine in (self.reference, self.engine):
            with self.subTest(engine=engine.name):
                self.probe_case('browse', engine, self.project)

    def test_compare_sdk_rankings(self):
        report = json.loads(self.probe_case('fuzzy'))
        print('Desktop ranking comparison', json.dumps(report, ensure_ascii=False), flush=True)
        self.assertEqual(report['size'], 10000)
        cases = {case['name']: case for case in report['cases']}
        self.assertEqual(cases['ties']['symbols'], [5, 4])
        self.assertEqual(cases['ties']['projects'], [4, 5])
        self.assertEqual(cases['exact']['symbols'][0], 2)
        self.assertEqual(cases['unicode']['projects'], [8])
        self.assertEqual(cases['scattered']['symbols'], [12])
        self.assertEqual(cases['large']['symbols'], list(range(9999, 9969, -1)))
        self.assertEqual(cases['substring']['projects'], [10, 13, 14, 15])
        self.assertEqual(cases['scattered']['fuzzy'], [12, 11, 10])
        self.assertEqual(cases['scattered']['exact'], [12])
        for method in ('fuzzy', 'exact'):
            self.assertEqual(cases['ties'][method], [4, 5])
            self.assertEqual(cases['unicode'][method], [8, 9])
            self.assertEqual(len(cases['large'][method]), 30)
            self.assertTrue(any(c[method] != c['symbols'] for c in cases.values()))
            self.assertTrue(any(c[method] != c['projects'] for c in cases.values()))
