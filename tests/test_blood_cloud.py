"""The cloud lane must never claim native parity or drop the clean-checkout smoke build."""
from pathlib import Path
from types import SimpleNamespace
import unittest

from verification.change_plan import cloud_decision
from verification.change_policy import Decision
from verification.suites import SuiteSelection, bootstrap_step


class CloudSelection(unittest.TestCase):
    def selection(self, phase):
        rows = [dict(component='blood-' + name, category='integration')
                for name in ('core', 'desktop', 'engine', 'mcp', 'ui')]
        rows.extend([dict(component='blood-boundaries', category='unit'),
                     dict(component='ui', category='integration'),
                     dict(component='blood-ui', category='acceptance')])
        context = SimpleNamespace(settings=SimpleNamespace(phase=phase),
                                  inventory=dict(tests=rows, gates=[]),
                                  decision=Decision(False, (), ()))
        return cloud_decision(context).pairs

    def test_cloud_unit_omits_compiler_boundaries(self):
        self.assertEqual(self.selection('cloud-unit'), (('unit', 'blood-boundaries'),))

    def test_clean_cloud_checkout_builds_all_five_without_native_acceptance(self):
        expected = {('integration', 'blood-' + name)
                    for name in ('core', 'desktop', 'engine', 'mcp', 'ui')}
        self.assertEqual(set(self.selection('cloud')), expected | {('unit', 'blood-boundaries')})
        # The offline image ships the TypeScript compiler but has no Rune checkout.
        members = tuple(owner for _, owner in sorted(expected))
        for components, headless in [(members, True), (members + ('ui',), False), (None, False)]:
            context = SimpleNamespace(root=Path('.'), selection=SuiteSelection('integration', components))
            command = bootstrap_step(context, {'typescript'}).command
            self.assertEqual(command[-2:], ['--language', 'typescript'])
            self.assertEqual('--adapters-only' in command, headless)
