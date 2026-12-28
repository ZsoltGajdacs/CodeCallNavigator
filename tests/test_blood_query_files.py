"""Saved-source ownership and live file checks need real catalogs and filesystem changes."""
import json
import os

import unittest

from blood_saved_query import SavedQuery


class QueryFiles(SavedQuery, unittest.TestCase):
    def test_saved_source_and_live_retry(self):
        path = self.project / 'main.rs'
        path.write_bytes(b'current\r\n')
        graph = self.graph()
        node = graph['nodes'][0]
        facts = {key: node[key] for key in ('file', 'build', 'language', 'project')}
        graph['architecture'] = dict(version=1, files=[dict(facts, project='another', content='wrong')])
        self.publish(graph)
        query = dict(kind='source', symbol='a')
        self.assertEqual(self.compare(query)['error']['code'], 'source_unavailable')
        graph['architecture']['files'].append(dict(facts, content='saved\r\n'))
        generation = self.publish(graph)
        saved = self.compare(query, generation)['result']
        self.assertEqual(saved, dict(origin='analyzed', symbol='a', content='saved\r\n',
                                     file=str(path), line=1))
        self.assertEqual(self.compare(dict(query, symbol='absent'))['error']['code'], 'symbol_missing')
        live = dict(query, origin='live')
        self.assertEqual(self.compare(live)['result']['content'], 'current\n')
        path.unlink()
        self.assertEqual(self.compare(live)['error']['code'], 'path_unavailable')
        self.assertEqual(self.compare(query)['result'], saved)
        path.write_bytes(b'again')
        self.assertEqual(self.compare(live)['result']['content'], 'again')

    def test_confined_explorer_and_source_limits(self):
        sibling = self.project.with_name(self.project.name + '-sibling')
        sibling.mkdir()
        (sibling / 'file').write_bytes(b'outside')
        (self.project / 'alias').symlink_to(sibling)
        (self.project / 'z').mkdir()
        path = self.project / 'a'
        path.write_bytes(b'text')
        page = dict(kind='explorer', path=str(self.project), limit=2)
        first = self.compare(page)
        self.assertIsNone(first['generation'])
        self.assertEqual([x['label'] for x in first['result']['entries']], ['z', 'a'])
        self.assertTrue(first['result']['more'])
        second = self.compare(dict(page, offset=2))['result']
        self.assertEqual(second['entries'][0]['kind'], 'symlink')
        self.assertFalse(second['more'])
        self.assertEqual(self.compare(dict(page, offset=999))['result']['entries'], [])
        self.assertEqual(self.compare(dict(page, limit=0))['error']['code'], 'invalid_request')
        outside = dict(kind='live_source', path=str(self.project / 'alias/file'))
        self.assertEqual(self.compare(outside)['error']['code'], 'outside_project')
        self.assertEqual(self.compare(outside, roots=[['lib', str(sibling)]])['result']['content'], 'outside')
        self.assertEqual(self.compare(dict(page, path=str(sibling)))['error']['code'], 'outside_project')
        nested = sibling / 'inside/deeper'
        nested.mkdir(parents=True)
        (self.project / 'linked').symlink_to(nested)
        # Lexical reduction grants the entire temporary root. The real parent
        # of the symlink destination only grants the sibling directory.
        stranger = self.root / 'not-selected'
        stranger.write_text('private')
        raw = [['lib', 'linked/../..']]
        self.assertEqual(self.compare(outside, roots=raw)['result']['content'], 'outside')
        denied = self.compare(dict(kind='live_source', path=str(stranger)), roots=raw)
        self.assertEqual(denied['error']['code'], 'outside_project')
        bound = self.publish(self.graph())
        self.assertEqual(self.compare(page, bound)['generation'], bound)
        preview = dict(kind='live_source', path=str(path))
        self.assertEqual(self.compare(preview, bound)['result']['content'], 'text')
        path.write_bytes(b'\xff')
        self.assertEqual(self.compare(preview)['error']['code'], 'source_encoding')
        with path.open('wb') as stream:
            stream.truncate(16 * 1024 * 1024 + 1)
        self.assertEqual(self.compare(preview)['error']['code'], 'source_too_large')
        path.unlink()
        os.mkfifo(path)
        self.assertEqual(self.compare(preview)['error']['code'], 'source_unavailable')

    def test_freshness_changes_and_reason_budget(self):
        path = self.project / 'src/abc'
        path.parent.mkdir()
        path.write_bytes(b'abc')
        # Both the file and its parent's one-name listing hash the exact bytes 'abc'.
        digest = '6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85'
        graph = self.graph()
        inputs = [dict(kind='directory', path='@repo/src', hash=digest),
                  dict(kind='file', path='@repo/src/abc', hash=digest)]
        graph['analysis'] = dict(version=1, roots=['repo'], inputs=inputs, limitations=[],
                                 engine_versions='{}', targets=[], observation_policy='scoped_v1')
        generation = self.publish(graph)
        request = dict(kind='status')
        self.assertEqual(self.compare(request, generation)['freshness']['input_status'], 'match')
        path.write_bytes(b'def')
        changed = self.compare(request, generation)['freshness']
        self.assertEqual(changed['input_status'], 'stale')
        self.assertEqual(changed['reasons'][0]['code'], 'input_changed')
        path.unlink()
        self.assertEqual(self.compare(request, generation)['freshness']['reasons_total'], 2)
        inputs.extend(dict(kind='file', path=f'@repo/src/missing-{i}', hash=digest) for i in range(70))
        self.publish(graph)
        report = self.compare(request)['freshness']
        self.assertEqual(report['reasons_total'], 72)
        self.assertEqual(report['omitted_reasons'], 72 - len(report['reasons']))
        self.assertGreater(report['omitted_reasons'], 22)
        self.assertLessEqual(len(json.dumps(report['reasons'], separators=(',', ':'),
                                            ensure_ascii=False).encode()), 8192)

        # No directory observation can reveal this change. The file hash must
        # bind the literal relative target even when both files have equal bytes.
        for name in ('one', 'two'):
            (path.parent / name).write_bytes(b'abc')
        path.symlink_to('one')
        # BLAKE3 of the ASCII content digest, LE u64 target length, and "one".
        bound = '02b9bca0947a7acf0e74a9b8ebdab4500e558b61f44eceeccb456daf230be021'
        inputs[:] = [dict(kind='file', path='@repo/src/abc', hash=bound)]
        generation = self.publish(graph)
        self.assertEqual(self.compare(request, generation)['freshness']['input_status'], 'match')
        path.unlink()
        path.symlink_to('two')
        changed = self.compare(request, generation)['freshness']
        self.assertEqual(changed['input_status'], 'stale')
        self.assertEqual(changed['reasons'][0]['code'], 'input_changed')

        # An execute-only directory allows child access but blocks enumeration.
        # A failed listing must not fail the whole query or hide child inputs.
        inputs[:] = [dict(kind='directory', path='@repo/src', hash=digest),
                     dict(kind='file', path='@repo/src/one', hash=digest)]
        generation = self.publish(graph)
        path.parent.chmod(0o111)
        try:
            if not os.access(path.parent, os.R_OK):
                response = self.compare(request, generation)
                self.assertIsNone(response['error'])
                report = response['freshness']
                self.assertEqual(report['input_status'], 'unverifiable')
                self.assertEqual([r['code'] for r in report['reasons']], ['unreadable_input'])
        finally:
            path.parent.chmod(0o755)
