"""Only real snapshots, both CLI sessions and dot can prove historic pane ownership and layout."""

import subprocess
import unittest

from test_blood_snapshots import SnapshotFixture


class DesktopPair(SnapshotFixture, unittest.TestCase):
    def test_pair_navigation_and_historical_sources(self):
        # Keep the modified expression the same length so offsets of subsequent
        # declarations stay stable. Drop a method and add its successor instead.
        shared = """\
class Leaf { static value(): number { return 7; } }
class Branch { static call(): number { return Leaf.value(); } }
export class Entry {
    static run(): number { return Branch.call() + 17; }
    static local(): number { return Entry.run(); }
}
export class Caller { static start(): number { return Entry.run(); } }
export abstract class Tool { abstract evaluate(): number; }
export function useTool(tool: Tool): number { return tool.evaluate(); }
"""
        self.source.write_text(shared + 'export function retired(): number { return Branch.call(); }\n')
        (self.project / '.git/info/exclude').write_text('node_modules/\n')
        self.git('commit', '-qam', 'Historic call targets')
        baseline = self.serve(self.base)[-1]['retention']
        self.assertEqual(baseline['status'], 'verified', baseline)
        updated = shared.replace('+ 17', '+ 42') + '\nexport function successor(): number { return 9; }\n'
        self.source.write_text(updated)
        generation = self.serve(self.base)[-1]['digest']
        self.source.write_text('// newer than both snapshots\n')
        for engine in (self.reference, self.engine):
            with self.subTest(engine=engine):
                result = subprocess.run(
                    [self.probe.with_name('desktop-probe'), 'pair', engine, self.project, baseline['snapshot']],
                    env=self.env, cwd=self.root, capture_output=True, timeout=180)
                self.assertEqual((result.returncode, result.stdout), (0, b'ok'),
                                 (result.stdout, result.stderr))
                self.assertEqual(self.query(executable=engine)['generation'], generation)
                self.assertEqual(self.source.read_text(), '// newer than both snapshots\n')
