"""Only real snapshots, both CLI sessions and dot can prove historic pane ownership and layout."""

import json
import select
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
        for label, engine in [('rust', self.reference), ('blood', self.engine)]:
            with self.subTest(engine=engine), subprocess.Popen(
                [self.probe.with_name('desktop-probe'), 'pair', engine, self.project, baseline['snapshot']],
                env=self.env, cwd=self.root, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                stdin=subprocess.PIPE
            ) as process:
                # Sample the desktop itself, outside the publication timer.
                # RSS includes caches and allocator reserve. Final destruction
                # is proved by the per-section last-reader counts below.
                try:
                    reports = []
                    for cycle in range(3):
                        rss = {}
                        for phase in ('held', 'released'):
                            self.assertTrue(select.select([process.stdout], [], [], 180)[0])
                            line = process.stdout.readline()
                            self.assertTrue(line, 'Desktop exited before reader handoff')
                            report = json.loads(line)
                            self.assertEqual(report.get('phase'), phase, report)
                            rss[phase] = int(subprocess.check_output(
                                ['/bin/ps', '-o', 'rss=', '-p', str(process.pid)], timeout=5))
                            process.stdin.write(b'x')
                            process.stdin.flush()
                        self.assertEqual(report['cycle'], cycle)
                        self.assertEqual(report['readers'], 2)
                        self.assertEqual(report['early_release'], 0)
                        self.assertGreater(report['flow_bytes'], len(updated.encode()))
                        self.assertGreater(report['comparison_bytes'], report['flow_bytes'])
                        self.assertGreaterEqual(report['held_bytes'], report['flow_bytes'] + report['comparison_bytes'])
                        self.assertEqual(report['released_bytes'], report['held_bytes'])
                        self.assertEqual(report['changed_bytes'], report['retired_changed_bytes'])
                        self.assertGreater(report['changed_bytes'], 0)
                        reports.append(report | {'rss_kib': rss})
                    out, err = process.communicate(timeout=30)
                    self.assertEqual((process.returncode, out), (0, b'ok'), (out, err))
                    print(f'Desktop pair retained logical payload and timings ({label}) '
                          f'{json.dumps(reports, sort_keys=True)}', flush=True)
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
                self.assertEqual(self.query(executable=engine)['generation'], generation)
                self.assertEqual(self.source.read_text(), '// newer than both snapshots\n')
