"""Only a restart across real SQLite commits and CLI loads proves the desktop
can reuse or rebuild its derived state while leaving the Rust workspace intact.
"""
from contextlib import closing
import json
import shutil
import sqlite3
import subprocess
import unittest

from test_blood_analysis import AnalysisFixture


class DesktopSession(AnalysisFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.use_packaged_engine()
        self.env['CODECALLNAVIGATOR_RESOURCES'] = str(self.engine.parents[1] / 'Resources')
        self.desktop = self.probe.with_name('desktop-probe')
        blood = self.engine
        try:
            self.engine = self.reference
            self.digest = self.serve(self.base)[-1]['digest']
        finally:
            self.engine = blood

        self.alias = self.root / 'alias'
        self.alias.symlink_to(self.project, target_is_directory=True)
        self.original = self.root / 'Rust data' / 'catalog.sqlite3'
        self.env['CODECALLNAVIGATOR_DATA_DIR'] = str(self.original.parent)
        self.copied = self.root / 'import #1' / 'catalog.sqlite3'
        self.original.parent.mkdir()
        self.copied.parent.mkdir()
        self.session = dict(
            graph_context=dict(project=str(self.project), generation=self.digest, roots=[]),
            root='/unsaved draft', active_folder=str(self.alias),
            recent_projects=['/another', '/duplicate/../another', str(self.alias)],
            selected_builds=[str(self.config)],
            selected_targets=[dict(kind='typescript', path=str(self.config))],
            presentation=dict(sidebar_width=351.5), navigation=42,
        )
        with closing(sqlite3.connect(self.original)) as db:
            db.execute('PRAGMA journal_mode=WAL')
            db.execute('CREATE TABLE catalog (key TEXT PRIMARY KEY, value TEXT NOT NULL)')
            db.execute('INSERT INTO catalog VALUES (?,?)', ('session', json.dumps(self.session)))
            # This pointer intentionally has no generation file alongside it.
            db.execute("INSERT INTO catalog VALUES ('active','generation-1.sqlite3')")
            db.commit()
        self.before = self.original.read_bytes()
        shutil.copyfile(self.original, self.copied)

    def verify_untouched(self):
        for path in (self.original, self.copied):
            self.assertEqual(path.read_bytes(), self.before)
            self.assertEqual(list(path.parent.iterdir()), [path])

    def invoke(self, engine, path, source='-', mode='read', error=None):
        proc = subprocess.run([self.desktop, 'workspace', engine, path, source, mode],
                              cwd=self.root, env=self.env, stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=90)
        evidence = (proc.stderr[:1000], proc.stdout[:1000])
        if error:
            self.assertNotEqual(proc.returncode, 0, evidence)
            failure = json.loads(proc.stdout)
            self.assertIsNone(failure['result'])
            self.assertEqual(failure['error']['code'], error, evidence)
            self.assertTrue(failure['error']['message'])
            return
        self.assertEqual(proc.returncode, 0, evidence)
        return json.loads(proc.stdout)

    def check_view(self, report, root, cache):
        self.assertEqual(report['project'], str(self.project))
        self.assertEqual(report['generation'], self.digest)
        self.assertEqual(report['root'], root)
        self.assertEqual(report['active_folder'], str(self.alias))
        self.assertEqual(report['recents'], [str(self.alias), '/another'])
        self.assertEqual(report['sidebar_width'], 351.5)
        self.assertEqual(report['depth'], 1)
        self.assertIs(report['cache'], cache)

    def test_import_queue_restart_and_cache_recovery(self):
        for i, engine in enumerate((self.reference, self.engine)):
            with self.subTest(engine=engine):
                path = self.root / f'Blood {i}' / 'ccn-blood-v1.sqlite3'
                path.parent.mkdir()
                fresh = self.invoke(engine, path)
                self.assertEqual((fresh['project'], fresh['cache'], fresh['recents']), ('', False, []))
                self.check_view(self.invoke(engine, path, self.copied), '/unsaved draft', False)
                self.check_view(self.invoke(engine, path, self.copied, 'queue'), '/latest', True)
                self.check_view(self.invoke(engine, path), '/latest', True)
                with closing(sqlite3.connect(path)) as db:
                    saved, = db.execute('SELECT session FROM workspace').fetchall()
                    state = json.loads(saved[0])
                    self.assertEqual(state['selected_targets'], self.session['selected_targets'])
                    self.assertEqual(state['selected_builds'], self.session['selected_builds'])
                    marker, = db.execute('SELECT marker FROM presentation').fetchone()
                    self.assertTrue(marker)
                    db.execute("UPDATE presentation SET marker='obsolete'")
                    db.commit()
                self.check_view(self.invoke(engine, path), '/latest', False)
                self.check_view(self.invoke(engine, path, mode='save'), '/latest', True)
                with closing(sqlite3.connect(path)) as db:
                    self.assertEqual(db.execute('SELECT marker FROM presentation').fetchall(), [(marker,)])
                    db.execute('DELETE FROM presentation')
                    db.commit()
                self.check_view(self.invoke(engine, path), '/latest', False)
                self.check_view(self.invoke(engine, path, mode='save'), '/latest', True)
                baseline = self.invoke(engine, path)
                self.check_view(baseline, '/latest', True)
                # A separate process must restore the hidden inspector's last drag
                # width without restoring the previous window size or losing cache.
                self.assertEqual((baseline['files'], baseline['inspector']), (352, 300))
                expected = baseline | dict(sidebar_width=325, files=325, inspector_width=369,
                                           inspector_open=False, inspector=0)
                self.assertEqual(self.invoke(engine, path, mode='panes'), expected | dict(window_width=1200))
                self.assertEqual(self.invoke(engine, path), expected)
                self.verify_untouched()

    def test_reject_foreign_formats_and_failed_save(self):
        unknown = self.root / 'unknown copy' / 'catalog.sqlite3'
        unknown.parent.mkdir()
        shutil.copyfile(self.copied, unknown)
        with closing(sqlite3.connect(unknown)) as db:
            db.execute('PRAGMA user_version=9')
        for i, engine in enumerate((self.reference, self.engine)):
            with self.subTest(engine=engine):
                path = self.root / f'Blood {i}' / 'ccn-blood-v1.sqlite3'
                path.parent.mkdir()
                self.invoke(engine, path, unknown, 'read', error='protocol')
                self.check_view(self.invoke(engine, path, self.copied, 'save'), '/unsaved draft', True)
                # Block SQLite's rollback journal even for privileged test users.
                # Failure must preserve the previous session across a restart.
                journal = path.with_name(path.name + '-journal')
                journal.mkdir()
                try:
                    self.invoke(engine, path, self.copied, 'queue', error='transport')
                finally:
                    journal.rmdir()
                self.check_view(self.invoke(engine, path), '/unsaved draft', True)
                with closing(sqlite3.connect(path)) as db:
                    db.execute('UPDATE workspace SET session=?', (json.dumps({'blood_workspace': 7}),))
                    db.commit()
                before = path.read_bytes()
                self.invoke(engine, path, error='protocol')
                self.invoke(engine, path, self.copied, 'save', error='protocol')
                self.assertEqual(path.read_bytes(), before)
                with closing(sqlite3.connect(path)) as db:
                    db.execute('PRAGMA user_version=99')
                before = path.read_bytes()
                self.invoke(engine, path, error='protocol')
                self.invoke(engine, path, self.copied, 'save', error='protocol')
                self.assertEqual(path.read_bytes(), before)
                self.verify_untouched()
