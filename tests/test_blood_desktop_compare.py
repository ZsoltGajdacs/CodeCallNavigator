"""Only a Git mutation between live CLI captures can exercise stale source bindings."""
import select
import subprocess
import unittest

from test_blood_snapshots import SnapshotFixture


class DesktopCompare(SnapshotFixture, unittest.TestCase):
    def test_retained_diff_without_graphs(self):
        (self.project / '.git/info/exclude').write_text('node_modules/\n')
        for path in ('deleted.txt', 'original.txt'):
            (self.project / path).write_text(f'old {path}\n')
        self.git('add', 'deleted.txt', 'original.txt')
        self.git('commit', '-qm', 'Initial source')
        self.git('mv', 'original.txt', 'renamed.txt')
        self.git('rm', '-q', 'deleted.txt')
        (self.project / 'added.txt').write_text('added\n')
        for engine in (self.reference, self.engine):
            self.source.write_text('export const delta = 2;\n')
            with self.subTest(engine=engine.name), subprocess.Popen(
                [self.probe.with_name('desktop-probe'), 'compare', engine, self.project],
                cwd=self.root, env=self.env, stdout=subprocess.PIPE,
                stderr=subprocess.PIPE, stdin=subprocess.PIPE
            ) as process:
                try:
                    self.assertTrue(select.select([process.stdout], [], [], 60)[0])
                    self.assertEqual(process.stdout.readline(), b'captured\n')
                    self.source.write_text('export const later = 3;\n')
                    out, err = process.communicate(b'x', timeout=60)
                    self.assertEqual(process.returncode, 0, (out[:1000], err[:1000]))
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
        self.assertFalse(self.library.exists())
