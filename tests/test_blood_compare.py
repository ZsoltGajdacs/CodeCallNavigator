"""Both engines must bind pages to the same immutable bytes across CLI and query calls."""
import json
import subprocess
import unittest

from test_blood_snapshots import SnapshotFixture


class Compare(SnapshotFixture, unittest.TestCase):
    def command(self, status, *options):
        results = []
        for binary in (self.reference, self.engine):
            p = subprocess.run([binary, 'compare', '--project', self.project, *options],
                               cwd=self.root, env=self.env, capture_output=True, timeout=30)
            self.assertEqual(p.returncode, status, p.stderr)
            if status == 2:
                self.assertTrue(p.stderr)
                self.assertFalse(p.stdout)
            else:
                results.append(json.loads(p.stdout))
        if results:
            self.assertEqual(*results)
            self.assertEqual(results[0]['equal'], status == 0)

    def test_graph_pages_and_cli_across_variants(self):
        # A saved WORKTREE pointer can share its bytes with a retained commit.
        # Only the actual catalog and two real readers exercise that binding.
        query = dict(kind='compare', base='release', limit=1)
        options = ('--base', 'release', '--head', 'WORKTREE')
        worktrees = self.git('worktree', 'list', '--porcelain')
        self.assertEqual(self.compare(query)['error']['code'], 'graph_missing')
        self.command(2, *options)
        self.assertFalse(self.library.exists())
        baseline = self.serve(self.base)[-1]
        record = baseline['retention']['snapshot']
        result = self.compare(query)['result']
        self.assertTrue(result['graph_equal'])
        self.assertEqual(result['head']['kind'], 'worktree')
        self.assertEqual(result['base']['snapshot']['id'], record)
        self.assertEqual(result['head']['digest'], baseline['digest'])
        self.command(0, *options)

        self.source.write_text('export function changed(): string { return "new"; }\n')
        updated = self.serve(self.base)[-1]
        digest = updated['digest']
        self.command(1, *options)
        self.assertEqual(self.compare(query, baseline['digest'])['error']['code'], 'generation_mismatch')
        stale = dict(query, expected_comparison=result['comparison_id'])
        self.assertEqual(self.compare(stale)['error']['code'], 'comparison_mismatch')
        first = self.compare(query, digest)
        page = first['result']
        self.assertEqual(first['generation'], digest)
        self.assertEqual(first['freshness']['digest'], digest)
        self.assertEqual(page['next_offset'], 1)
        self.assertEqual(page['returned'], 1)
        self.assertTrue(page['more'])
        token = page['comparison_id']
        second = self.compare(dict(query, offset=1, expected_comparison=token), digest)['result']
        self.assertNotEqual(second['changes'], page['changes'])
        end = self.compare(dict(query, offset=page['total'], expected_comparison=token))['result']
        self.assertEqual((end['changes'], end['more'], end['next_offset']), ([], False, None))
        self.assertEqual(self.compare(dict(query, offset=1))['error']['code'], 'invalid_request')
        self.assertEqual(self.compare(dict(query, head_snapshot=record))['error']['code'], 'invalid_request')

        exact = dict(path=self.alternate.name, language='typescript', kind='typescript')
        alternate = self.prepare_machine(self.engine, self.snapshot_request(exact_targets=[exact]), True)['snapshot']
        saved = self.status(self.project, 'HEAD')
        self.assertEqual(self.compare(query)['error']['code'], 'snapshot_ambiguous')
        self.command(2, *options)
        self.command(1, *options, '--base-snapshot', record)
        self.assertEqual(self.compare(dict(query, base_snapshot='0'*64))['error']['code'], 'snapshot_missing')
        bound = dict(query, base_snapshot=record, head='HEAD', head_snapshot=alternate['id'])
        selected = self.compare(bound)
        self.assertIsNone(selected['freshness'])
        self.assertEqual(selected['generation'], alternate['digest'])
        self.assertEqual(selected['result']['head']['snapshot'], alternate)
        self.assertEqual(self.status(self.project, 'HEAD'), saved)
        self.assertEqual(self.query()['generation'], digest)
        self.assertEqual(self.git('worktree', 'list', '--porcelain'), worktrees)
