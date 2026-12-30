"""Only the shipped entry point plus real analyzers and SQLite can establish
that an analysis report, layer counts, graph and restart address agree.
"""
from collections import Counter
from contextlib import closing
import json
import sqlite3
import subprocess
import unittest

from test_blood_analysis import AnalysisFixture


class DesktopHeadless(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.desktop = self.probe.with_name('desktop')
        self.data = self.root / 'Blood data'
        self.data.mkdir()
        self.catalog = self.data / 'ccn-blood-v1.sqlite3'
        self.env.update(CODECALLNAVIGATOR_RESOURCES=str(self.engine.parents[1] / 'Resources'),
                        CODECALLNAVIGATOR_BLOOD_DATA_DIR=str(self.data),
                        CODECALLNAVIGATOR_ENGINE=str(self.engine))

    def analyze(self, *args, status=0):
        proc = subprocess.run([self.desktop, 'analyze', *args], env=self.env, cwd=self.root,
                              stdin=subprocess.DEVNULL, capture_output=True, timeout=180, text=True)
        self.assertEqual(proc.returncode, status, (proc.stderr[-1600:], proc.stdout[:800]))
        return proc

    def test_headless_analyze_layers_timings_and_session(self):
        # Directory discovery must exclude the alternate config by default.
        (self.project / 'tsconfig.invalid.json').write_text('{"files":["missing.ts"]}')
        report = self.root / 'report.json'
        for engine, args in ((self.reference, ['--project', self.project, self.config.name]),
                             (self.engine, ['--', self.project])):
            with self.subTest(engine=engine):
                self.env['CODECALLNAVIGATOR_ENGINE'] = str(engine)
                report.write_text('old')
                proc = self.analyze('--timings', report, '--layers', 'react', '--layer-root',
                                    self.project, *args)
                status = self.query(executable=self.reference)
                self.assertIsNone(status['error'])
                digest = status['generation']
                counts = status['result']
                layers = self.once(self.reference, self.request(dict(
                    kind='architecture', selection='React', configuration_root=str(self.project)), digest))
                assignments = layers['result']['assignments']
                by_layer = Counter(x['layer'] for x in assignments['files'].values())
                self.assertTrue(by_layer)
                lines = [f"Layers: {assignments['origin']}"]
                lines.extend(f'  {layer}: {count} source files' for layer, count in sorted(by_layer.items()))
                lines.append(f"Published {digest}: {counts['nodes']} symbols, {counts['edges']} relationships")
                self.assertEqual(proc.stdout.splitlines(), lines)
                self.assertIn('Saved working graph only.', proc.stderr)
                timings = json.loads(report.read_text())
                self.assertEqual(timings['schema'], 'codecallnavigator.performance.v1')
                self.assertIs(timings['complete'], True)
                self.assertGreater(timings['elapsed_milliseconds'], 0)
                for key in ('analysis', 'discovery'):
                    self.assertGreaterEqual(timings['stages'][key]['calls'], 1)
                    self.assertGreater(timings['stages'][key]['milliseconds'], 0)
                self.assertIsInstance(timings['counters'], dict)
                self.assertTrue(self.catalog.is_file())
                with closing(sqlite3.connect(self.catalog)) as db:
                    saved = json.loads(db.execute('SELECT session FROM workspace').fetchone()[0])
                    marker, snapshot = db.execute('SELECT marker, snapshot FROM presentation').fetchone()
                self.assertEqual(saved['graph_context'], dict(project=str(self.project), roots=[], generation=digest))
                self.assertEqual(saved['presentation_cache'], dict(source_generation=digest, cache_generation=marker))
                self.assertEqual(saved['selected_builds'], [str(self.config)])
                self.assertEqual(saved['selected_targets'], [dict(path=str(self.config), kind='typescript')])
                self.assertEqual(json.loads(snapshot)['generation'], digest)

    def test_reserved_timing_paths_and_failed_reports(self):
        # A symlinked destination can bypass a lexical reserved-name check.
        self.library.mkdir(exist_ok=True)
        graph = self.library / 'catalog.sqlite3'
        graph.write_bytes(b'preserve this file')
        alias = self.root / 'report-link'
        alias.symlink_to(graph)
        directory = self.root / 'alias-dir'
        directory.symlink_to(self.library, target_is_directory=True)
        generated = self.project / '.codecallnavigator'
        generated.mkdir()
        for bad in (alias, graph, directory / 'other.json', generated / 'graph.json', self.catalog):
            with self.subTest(path=bad):
                proc = self.analyze('--timings', bad, self.config, status=1)
                self.assertIn('reserved', proc.stderr)
        self.assertEqual(graph.read_bytes(), b'preserve this file')
        self.assertFalse(self.catalog.exists())
        self.assertFalse((directory / 'other.json').exists())
        self.assertFalse((generated / 'graph.json').exists())
        report = self.root / 'failed.json'
        report.write_text('old')
        safe_link = self.root / 'failed-link'
        safe_link.symlink_to(report)
        self.analyze('--timings', safe_link, self.project / 'missing', status=1)
        self.assertTrue(safe_link.is_symlink())
        failed = json.loads(report.read_text())
        self.assertIs(failed['complete'], True)
        self.assertGreaterEqual(failed['elapsed_milliseconds'], 0)
        self.assertFalse(self.catalog.exists())
