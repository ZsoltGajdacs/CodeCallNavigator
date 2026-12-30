"""Use the real inventory and runner to catch drift between reported and runnable Blood checks."""
from dataclasses import replace
import os
from pathlib import Path
import sys
import tempfile
import unittest

import verify
from verify_changes import Options
from verification.category_cleanup import initialize_category, temporary_path
from verification.change_inputs import Change
from verification.change_plan import ChangePlan, build_steps, report_plan
from verification.change_policy import read_json, select_changes
from verification.runner import Runner, Step


ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / 'target/verification/PLAN'


class BloodSelection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.policy = read_json(ROOT / 'tools/verification/change-rules.json')
        cls.inventory = read_json(ROOT / 'tools/verification/test-inventory.json')

    def context(self, *paths):
        decision = select_changes(paths, self.policy, self.inventory, self.inventory)
        changes = [Change(path, 'M', 'worktree') for path in paths]
        return ChangePlan(Options(), 'HEAD', changes, self.policy, decision, self.inventory)

    def test_core_development_selects_native_units_and_defers_integration(self):
        context = self.context('blood/core/main.blood')
        dev = replace(context, settings=Options(phase='development'))
        steps = build_steps(verify, dev, OUTPUT)
        report = report_plan(dev, steps)
        final = report_plan(context, [])['selected']['tests']
        units = {row['id'] for row in self.inventory['tests'] if row['category'] == 'unit'}
        self.assertEqual(set(report['selected']['tests']), units.intersection(final))
        self.assertEqual(set(report['deferred_until_final']['tests']), set(final) - units)
        components = {pair['component'] for pair in report['selections']}
        self.assertTrue({'blood-core', 'blood-desktop', 'blood-boundaries'} <= components)
        self.assertNotIn('unsupported_code_health_files', report)
        self.assertIn('unit-test-python', {step.name for step in steps})
        self.assertTrue(all(step.name.startswith('unit-') for step in steps))

    def test_final_package_consumers_and_headless_desktop(self):
        cases = {'core': {'core', 'engine', 'desktop', 'ui'},
                 'desktop': {'desktop', 'ui'}, 'ui': {'ui'}, 'mcp': {'mcp'},
                 'engine': {'engine', 'desktop', 'mcp', 'ui'}}
        for member, consumers in cases.items():
            with self.subTest(member=member):
                context = self.context(f'blood/{member}/main.blood')
                steps = build_steps(verify, context, OUTPUT)
                report = report_plan(context, steps)
                self.assertEqual(report['scope'], 'focused')
                self.assertNotIn('unsupported_code_health_files', report)
                self.assert_consumers(report, consumers, member == 'ui')
                self.assert_build_order(steps, member == 'core')
                self.assert_mcp_binding(steps, report, 'mcp' in consumers and sys.platform == 'darwin')
                if member == 'desktop':
                    self.assertTrue({'native', 'profile'}.isdisjoint(report['requirements']))
                    self.assertFalse(any(step.requires_desktop for step in steps))
                    self.assert_desktop_probe(steps, report)
                if member == 'ui':
                    names = {step.name for step in steps}
                    self.assertTrue({'integration-compile-blood-package', 'integration-compile-rust-worker',
                                     'integration-compile-engine-reference'}.isdisjoint(names))
                    cold = next(step for step in steps if step.name == 'integration-compile-blood-cold')
                    self.assertEqual(cold.command[cold.command.index('cold') + 1:], ['ui'])
        context = self.context('tools/verification/desktop_probe.blood')
        steps = build_steps(verify, context, OUTPUT)
        self.assert_desktop_probe(steps, report_plan(context, steps))
        cloud = replace(self.context('blood/mcp/main.blood'), settings=Options(phase='cloud'))
        steps = build_steps(verify, cloud, OUTPUT)
        self.assert_mcp_binding(steps, report_plan(cloud, steps), False)

    def assert_desktop_probe(self, steps, report):
        self.assertEqual(report['scope'], 'focused')
        self.assertTrue({'rust-analyzer', 'typescript'} <= set(report['requirements']))
        names = [step.name for step in steps]
        cold = names.index('integration-compile-blood-cold')
        self.assertLess(names.index('integration-compile-rust-worker'), cold)
        self.assertTrue({'desktop', 'engine'} <= set(steps[cold].command))
        tests = names.index('integration-test-python')
        self.assertLess(names.index('integration-compile-blood-package'), tests)
        self.assertLess(names.index('integration-compile-engine-reference'), tests)
        build = OUTPUT / 'integration/build'
        self.assertEqual(steps[tests].environment['CODECALLNAVIGATOR_TEST_ENGINE'],
                         str(build / 'release/codecallnavigator-engine'))

    def assert_mcp_binding(self, steps, report, enabled):
        names = [step.name for step in steps]
        if 'integration-compile-blood-mcp-package' in names:
            self.assertEqual(sum(name in names for name in ('integration-compile-cli',
                                                           'integration-compile-engine-reference')), 1)
        stage = 'integration-test-blood-mcp-consumers'
        self.assertEqual(stage in names, enabled)
        expected = sorted(row['id'] for row in self.inventory['tests']
                          if row['id'].startswith('codecallnavigator-mcp/test:stdio_'))
        self.assertEqual(report['blood_mcp_consumers'], expected if enabled else [])
        if enabled:
            self.assertTrue({'cli', 'java', 'typescript', 'process-table'} <= set(report['requirements']))
            for name in ('compile-blood-warm', 'compile-cli', 'compile-rust'):
                self.assertLess(names.index('integration-' + name), names.index(stage))
            env = steps[names.index(stage)].environment
            build = OUTPUT / 'integration/build'
            self.assertEqual(env['CODECALLNAVIGATOR_TEST_MCP'], str(build / 'warm/mcp'))
            self.assertEqual(env['CODECALLNAVIGATOR_TEST_ENGINE'], str(build / 'release/codecallnavigator-engine'))
        installed = 'integration-test-blood-installed-mcp'
        self.assertEqual(installed in names, enabled)
        if enabled:
            self.assertLess(names.index('integration-compile-blood-package'), names.index(installed))
            self.assertLess(names.index('integration-compile-blood-mcp-package'), names.index(installed))
            pair = steps[names.index(installed)].environment
            self.assertEqual(pair['CODECALLNAVIGATOR_TEST_MCP'], str(build / 'blood-mcp/bin/codecallnavigator-mcp'))
            self.assertEqual(pair['CODECALLNAVIGATOR_TEST_ENGINE'], str(build / 'blood-cli/bin/codecallnavigator-engine'))
            self.assertEqual(len(report['blood_installed_mcp']), 4)
        for step in steps:
            if step.name not in (stage, installed):
                self.assertNotIn('CODECALLNAVIGATOR_TEST_MCP', step.environment)

    def assert_consumers(self, report, consumers, native=False):
        expected = {'blood-' + name for name in consumers} | {'blood-boundaries'}
        if native:
            expected.add('native-ui')
            self.assertIn('native', report['requirements'])
            self.assertIn('integration-compile-blood-controls', {s['name'] for s in report['stages']})
        self.assertEqual({pair['component'] for pair in report['selections']}, expected)
        selected = set(report['selected']['tests'])
        rows = [row for row in self.inventory['tests'] if row['id'] in selected]
        self.assertEqual({row['component'] for row in rows}, expected)
        self.assertIn('blood', report['requirements'])
        self.assert_python_components(report['stages'], rows)

    def assert_python_components(self, stages, rows):
        for stage in stages:
            if stage['name'].endswith('-test-python'):
                category = stage['name'].split('-')[0]
                args = stage['command']
                actual = {args[i + 1] for i, arg in enumerate(args) if arg == '--component'}
                self.assertEqual(actual, {r['component'] for r in rows if r['category'] == category})

    def assert_build_order(self, steps, reference):
        names = [step.name for step in steps]
        self.assertEqual(len(names), len(set(names)))
        self.assertEqual('integration-compile-reference' in names, reference)
        stages = ['integration-prepare', 'integration-compile-blood-cold',
                  'integration-compile-blood-warm', 'integration-test-python',
                  'integration-category-cleanup']
        self.assertEqual([name for name in names if name in stages], stages)
        self.assertTrue(steps[names.index('integration-category-cleanup')].always)

    def test_manifests_locks_and_unknown_paths_preserve_full_plan(self):
        paths = ('blood/workspace.blood', 'blood/core/package.blood',
                 'blood/package.lock', 'blood/desktop/bindings/bridge.m', 'blood/unregistered.extension')
        for path in paths:
            with self.subTest(path=path):
                self.assertTrue(self.context(path).decision.full)
        context = self.context(*paths)
        expected = verify.plan(replace(context.settings, mode='full'), context.paths, OUTPUT)
        actual = build_steps(verify, context, OUTPUT)
        self.assertEqual(actual, expected)
        windows = {s.name for s in actual if s.name.endswith('_desktop_acceptance')}
        self.assertEqual(len(windows), 4)
        self.assertIn('acceptance-gate-blood_controls_desktop_acceptance', windows)
        self.assertEqual(windows, {s.name for s in actual if s.requires_desktop})
        self.assertIn('performance-test-rust', {s.name for s in actual if not s.requires_desktop})


class BloodCancellation(unittest.TestCase):
    def test_headless_defers_before_launch_and_preserves_cleanup(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            output = root / 'evidence'
            forbidden = [sys.executable, '-c', 'raise SystemExit(1)']
            success = [sys.executable, '-c', 'pass']
            steps = [Step('window', forbidden, requires_desktop=True),
                     Step('offscreen', success), Step('cleanup', success, always=True)]
            self.assertEqual(Runner(root, output, steps, headless=True).run(), 3)
            results = read_json(output / 'results.json')
            self.assertEqual([row['status'] for row in results], ['not-run', 'passed', 'passed'])
            self.assertIn('headless', results[0]['reason'])
            self.assertNotIn('exit_code', results[0])

    def test_stalled_build_is_reaped_before_owned_category_cleanup(self):
        # A live process holding a build file exercises signal delivery and idle checks.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            output = root / 'target/verification/probe'
            category = output / 'integration'
            initialize_category(root, category, 'integration')
            steps = stalled_build_steps(root, category)
            self.assertEqual(Runner(root, output / 'evidence', steps).run(), 1)
            results = read_json(output / 'evidence/results.json')
            self.assertEqual([row['status'] for row in results], ['timed-out', 'not-run', 'passed'])
            with self.assertRaises(ProcessLookupError):
                os.kill(int((category / 'pid').read_text()), 0)
            self.assertFalse((category / 'build').exists())
            self.assertFalse(temporary_path(root, category).exists())
            self.assertEqual(read_json(category / 'category-cleanup.json')['status'], 'passed')


def stalled_build_steps(root, category):
    probe = """
import os, sys, time
from pathlib import Path
category = Path(sys.argv[1])
build = category / 'build'
build.mkdir()
with (build / 'incomplete').open('w') as stream:
    (category / 'pid').write_text(str(os.getpid()))
    time.sleep(120)
"""
    cleanup = ROOT / 'tools/verification/category_cleanup.py'
    return [
        Step('compile-stalled', [sys.executable, '-c', probe, str(category)], timeout=2),
        Step('test-unbuilt', [sys.executable, '-c', 'raise SystemExit(1)']),
        Step('category-cleanup', [sys.executable, str(cleanup), '--root', str(root),
                                  '--output', str(category)], always=True),
    ]
