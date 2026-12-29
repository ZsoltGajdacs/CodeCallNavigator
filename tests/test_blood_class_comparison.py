"""Differential checks of snapshot-bound changes and class queries."""

import json
import unittest

from test_blood_snapshots import SnapshotFixture


class BloodClassComparison(SnapshotFixture, unittest.TestCase):
    def test_bound_changes_class_calls_and_saved_previews(self):
        # Only real compiled IDs, retained artifacts and both query executables
        # can prove binding across pages and isolation from later live edits.
        original = """\
class Leaf { static value(): number { return 7; } }
class Branch { static call(): number { return Leaf.value(); } }
class Other { static value(): number { return 3; } }
export class Entry {
    static run(): number { return Branch.call(); }
    static local(): number { return Entry.run(); }
}
export class Caller { static start(): number { return Entry.run() + Other.value(); } }
"""
        self.source.write_text(original)
        self.git('commit', '-qam', 'Class calls')
        saved = self.serve(self.base)[-1]['retention']
        self.assertEqual(saved['status'], 'verified', saved)
        self.source.write_text(original.replace('return Branch.call();', 'return Branch.call() + 42;'))
        generation = self.serve(self.base)[-1]['digest']
        endpoints = dict(base='HEAD', base_snapshot=saved['snapshot'], head='WORKTREE')
        listing = dict(endpoints, kind='comparison_changes', selection=dict(kind='list', limit=1))
        first = self.compare(listing)
        self.assertIsNone(first['error'])
        self.assertEqual(first['generation'], generation)
        page = first['result']
        self.assertEqual(page['next_offset'], 1)
        binding = dict(endpoints, expected_comparison=page['comparison_id'])
        following = dict(binding, kind='comparison_changes', selection=dict(kind='list', offset=1))
        rest = self.compare(following)['result']
        self.assertFalse(rest['more'])
        rows = page['changes'] + rest['changes']
        self.assertEqual(len(rows), page['total'])
        owner = next(row for row in rows if row['kind'] == 'class' and row['name'] == 'Entry')
        self.assertTrue(any(row['kind'] == 'method' and row.get('class_id') == owner['id'] for row in rows))
        diff = dict(binding, kind='comparison_changes', selection=dict(kind='source_diff', id=owner['id']))
        self.assertIn('+ 42', json.dumps(self.compare(diff)['result']['hunks']))
        missing = dict(diff, selection=dict(kind='source_diff', id='missing'))
        self.assertEqual(self.compare(missing)['error']['code'], 'selection_unavailable')
        stale = dict(diff, expected_comparison='0' * 64)
        self.assertEqual(self.compare(stale)['error']['code'], 'comparison_mismatch')

        detail = dict(binding, kind='class_flow_comparison', id=owner['id'])
        near = self.compare(detail)['result']['graph']
        self.assertEqual({row['name'] for row in near['nodes']}, {'Caller', 'Entry', 'Branch'})
        graph = self.compare(dict(detail, depth=2))['result']['graph']
        ids = {row['name']: row['id'] for row in graph['nodes']}
        # Caller also calls Other, but an incoming walk may not turn around.
        self.assertEqual(set(ids), {'Caller', 'Entry', 'Branch', 'Leaf'})
        self.assertEqual(len(graph['links']), 3)
        entry = next(row for row in graph['nodes'] if row['name'] == 'Entry')
        self.assertEqual(sum(entry['after_within_class_calls'].values()), 1)
        self.assertEqual(self.compare(dict(detail, depth=65))['error']['code'], 'invalid_request')
        self.assertEqual(self.compare(dict(detail, id='missing'))['error']['code'], 'selection_unavailable')

        self.source.write_text('// newer than both saved graphs\n')
        preview = dict(detail, kind='class_comparison_source', node=ids['Entry'], side='after')
        changed = self.compare(preview)
        self.assertIsNone(changed['freshness'])
        source = changed['result']['source']
        self.assertEqual(source['kind'], 'diff')
        self.assertIn('+ 42', json.dumps(source))
        self.assertNotIn('Other.value', json.dumps(source))
        leaf = dict(preview, node=ids['Leaf'], side='before')
        self.assertEqual(self.compare(leaf)['error']['code'], 'selection_unavailable')
        excerpt = self.compare(dict(leaf, depth=2))['result']['source']
        self.assertEqual(excerpt['kind'], 'excerpt')
        self.assertIn('return 7', excerpt['text'])
