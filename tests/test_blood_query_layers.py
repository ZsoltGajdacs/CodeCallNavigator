"""The real loader must observe repository edits without writing imported review files."""
import json
import subprocess

import unittest

from blood_saved_query import SavedQuery


class QueryLayers(SavedQuery, unittest.TestCase):
    def setUp(self):
        super().setUp()
        graph = self.graph()
        graph['architecture'] = dict(version=1, files=[
            dict(language='java', file='@repo/service/Receipt.java', project='app',
                 build='@repo/service', namespaces=['billing.domain']),
            dict(language='typescript', file='@repo/ui/components/Card.tsx',
                 project='app', build='@repo/ui/tsconfig.json'),
        ])
        self.generation = self.publish(graph)
        # Repeated operations must observe config changes in the same graph context.
        self.session = subprocess.Popen([self.engine, 'query-session'], cwd=self.root, env=self.env,
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.addCleanup(self.close_session)

    def close_session(self):
        try:
            self.assertEqual(self.session.communicate(timeout=10), (b'', b''))
            self.assertEqual(self.session.returncode, 0)
        finally:
            if self.session.poll() is None:
                self.session.kill()
                self.session.communicate()

    def layers(self, **args):
        request = self.request(dict(kind='architecture', **args), self.generation)
        self.session.stdin.write(json.dumps(request).encode() + b'\n')
        self.session.stdin.flush()
        actual = self.read_response(self.session)
        self.equivalent(actual, self.once(self.reference, request))
        return actual

    def test_presets_and_native_precedence(self):
        self.assertEqual(self.layers()['result'], dict(selection='None', signature='None', assignments=None))
        for selection in ('Spring', 'React'):
            result = self.layers(selection=selection)['result']
            self.assertEqual(result['selection'], selection)
            self.assertEqual(len(result['assignments']['files']), 2)
        self.assertEqual(self.layers(selection='Repository')['error']['code'], 'architecture_unavailable')
        native = self.project / '.codecallnavigator/layers.yml'
        native.parent.mkdir()
        native.write_text('version: 1\nlanguages: {}\n')
        review = self.project / '.interactive-review/layers.yml'
        review.parent.mkdir()
        review.write_text('extends: [spring]\n')
        result = self.layers()['result']
        self.assertEqual(result['selection'], 'Repository')
        self.assertEqual(result['assignments']['origin'], str(native))
        native.write_text('version: 2\n')
        self.assertEqual(self.layers()['error']['code'], 'architecture_unavailable')
        self.assertIsNone(self.layers(selection='None')['result']['assignments'])

    def test_readonly_imports_and_configuration_root(self):
        repository = self.root / 'alternate'
        review = repository / '.interactive-review/layers.yml'
        review.parent.mkdir(parents=True)
        review.write_text('extends: [../base.yml]\n')
        shared = self.root / 'shared'
        shared.mkdir()
        (repository / 'base.yml').symlink_to(shared / 'base.yml')
        (shared / 'base.yml').write_text('extends: [defaults.yml, react]\n')
        defaults = shared / 'defaults.yml'
        defaults.write_text('extends: [spring]\n')
        args = dict(configuration_root=str(repository))
        original = self.layers(**args)['result']
        self.assertEqual(original['assignments']['origin'], str(review))
        self.assertEqual(self.layers(**args)['result'], original)
        assigned = original['assignments']['files'].values()
        self.assertEqual({row['layer'] for row in assigned}, {'Component', 'Entities'})
        defaults.write_text('extends: [react]\n')
        updated = self.layers(**args)['result']
        self.assertNotEqual(updated['signature'], original['signature'])
        defaults.write_text('extends: [base.yml]\n')
        self.assertEqual(self.layers(**args)['error']['code'], 'architecture_unavailable')
        defaults.unlink()
        self.assertEqual(self.layers(**args)['error']['code'], 'architecture_unavailable')
        self.assertFalse((repository / '.codecallnavigator').exists())
        self.assertEqual(review.read_text(), 'extends: [../base.yml]\n')

        # The two parents are siblings here, but each owns its own defaults.
        for name, preset in [('service', 'spring'), ('ui', 'react')]:
            folder = shared / name
            folder.mkdir()
            (folder / 'parent.yml').write_text('extends: [defaults.yml]\n')
            (folder / 'defaults.yml').write_text(f'extends: [{preset}]\n')
            (repository / f'{name}.yml').symlink_to(folder / 'parent.yml')
        review.write_text('extends: [../service.yml, ../ui.yml]\n')
        combined = self.layers(**args)['result']
        self.assertEqual({row['layer'] for row in combined['assignments']['files'].values()},
                         {'Entities', 'Component'})
        (shared / 'service/defaults.yml').write_text('extends: [react]\n')
        self.assertNotEqual(self.layers(**args)['result']['signature'], combined['signature'])
