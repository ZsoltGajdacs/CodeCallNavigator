"""Use the real inventory and runner to catch drift between reported and runnable Blood checks."""
from dataclasses import replace
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest

import verify
from verify_changes import Options
from verification.category_cleanup import initialize_category, reclaim_abandoned, temporary_path
from verification.change_inputs import Change
from verification.change_plan import ChangePlan, build_steps, report_plan
from verification.change_policy import read_json, select_blood_changes
from verification.runner import Runner, Step


ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / 'target/verification/PLAN'
RUST_REQUIREMENTS = {'rust-reference', 'rust-analyzer'}


class BloodSelection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.policy = read_json(ROOT / 'tools/verification/change-rules.json')
        cls.inventory = read_json(ROOT / 'tools/verification/test-inventory.json')

    def context(self, *paths):
        decision = select_blood_changes(paths, self.policy, self.inventory, self.inventory)
        changes = [Change(path, 'M', 'worktree') for path in paths]
        return ChangePlan(Options(), 'HEAD', changes, self.policy, decision, self.inventory)

    def test_core_development_selects_native_units_and_defers_integration(self):
        context = self.context('blood/core/main.blood')
        dev = replace(context, settings=Options(phase='development'))
        steps = build_steps(verify, dev, OUTPUT)
        report = report_plan(dev, steps)
        self.assert_blood_only(steps, report)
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
                self.assert_build_order(steps, 'mcp' in consumers)
                self.assert_blood_only(steps, report)
                if member == 'desktop':
                    self.assertTrue({'native', 'profile'}.isdisjoint(report['requirements']))
                    self.assertFalse(any(step.requires_desktop for step in steps))
                    self.assert_desktop_probe(steps, report)
                if member == 'ui':
                    cold = next(step for step in steps if step.name == 'integration-compile-blood-cold')
                    members = [arg for arg in cold.command[cold.command.index('cold') + 1:] if not arg.startswith('--')]
                    self.assertEqual(members, ['ui'])
        context = self.context('tools/verification/desktop_probe.blood')
        steps = build_steps(verify, context, OUTPUT)
        self.assert_desktop_probe(steps, report_plan(context, steps))
        for phase in ('cloud-unit', 'cloud'):
            with self.subTest(phase=phase):
                cloud = replace(self.context(), settings=Options(phase=phase))
                steps = build_steps(verify, cloud, OUTPUT)
                report = report_plan(cloud, steps)
                self.assert_blood_only(steps, report)
                categories = {'unit'} if phase == 'cloud-unit' else {'unit', 'integration'}
                self.assertEqual(report['selected']['tests'], self.expected_tests(categories))
                self.assertFalse(any(step.requires_desktop for step in steps))
                self.assertEqual(report['selected']['gates'], [])

    def expected_tests(self, categories):
        return sorted(row['id'] for row in self.inventory['tests']
                      if row['component'].startswith('blood-') and row['category'] in categories
                      and RUST_REQUIREMENTS.isdisjoint(row['requirements']))

    def assert_desktop_probe(self, steps, report):
        self.assertEqual(report['scope'], 'focused')
        self.assert_blood_only(steps, report)
        cold = next(step for step in steps if step.name == 'integration-compile-blood-cold')
        self.assertIn('desktop', cold.command)
        self.assertNotIn('engine', cold.command)
        self.assertTrue(any('test_blood_desktop_faults.py' in case for case in report['selected']['tests']))

    def assert_blood_only(self, steps, report):
        for key in ('blood_consumers', 'blood_mcp_consumers', 'blood_installed_mcp'):
            self.assertEqual(report[key], [])
        self.assertTrue(RUST_REQUIREMENTS.isdisjoint(report['requirements']))
        self.assertTrue(set(report['selected']['tests']) <= set(self.expected_tests({'unit', 'integration'})))
        self.assertFalse(any(Path(step.command[0]).name in ('cargo', 'rustc', 'rustfmt') for step in steps))
        for step in steps:
            if step.name.endswith(('prepare', 'prerequisites', 'test-python')):
                self.assertIn('--blood-only', step.command, step.name)
                self.assertNotIn('--ordinary', step.command, step.name)
        forbidden = {'compile-rust', 'test-rust', 'compile-rust-worker', 'compile-cli', 'compile-reference',
                     'compile-blood-projection-reference', 'compile-engine-reference', 'compile-blood-package',
                     'test-blood-consumers', 'test-blood-mcp-consumers', 'test-blood-installed-mcp'}
        self.assertTrue(forbidden.isdisjoint(step.name.partition('-')[2] for step in steps))

    def assert_consumers(self, report, consumers, controls=False):
        expected = {'blood-' + name for name in consumers} | {'blood-boundaries'}
        if controls:
            expected.add('blood-controls')
            self.assertNotIn('native', report['requirements'])
            self.assertEqual(report['selected']['gates'], ['gate::tools/blood_controls_acceptance.py'])
            names = [s['name'] for s in report['stages']]
            bootstrap = names.index('acceptance-bootstrap-fonts')
            self.assertIn('--fonts-only', report['stages'][bootstrap]['command'])
            build = names.index('acceptance-compile-blood-controls')
            self.assertLess(bootstrap, build)
            self.assertLess(build, names.index('acceptance-gate-blood_controls_acceptance'))
        self.assertEqual({pair['component'] for pair in report['selections']}, expected)
        selected = set(report['selected']['tests'])
        rows = [row for row in self.inventory['tests'] if row['id'] in selected]
        self.assertEqual({row['component'] for row in rows}, expected - {'blood-controls'})
        self.assertIn('blood', report['requirements'])
        self.assert_python_components(report['stages'], rows)

    def assert_python_components(self, stages, rows):
        for stage in stages:
            if stage['name'].endswith('-test-python'):
                category = stage['name'].split('-')[0]
                args = stage['command']
                actual = {args[i + 1] for i, arg in enumerate(args) if arg == '--component'}
                self.assertEqual(actual, {r['component'] for r in rows if r['category'] == category})

    def assert_build_order(self, steps, mcp):
        names = [step.name for step in steps]
        self.assertEqual(len(names), len(set(names)))
        self.assertEqual('integration-compile-blood-mcp-package' in names, mcp)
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
        actual = build_steps(verify, context, OUTPUT)
        report = report_plan(context, actual)
        self.assert_blood_only(actual, report)
        expected = self.expected_tests({'unit', 'integration'})
        self.assertEqual(report['selected']['tests'], expected)
        self.assertFalse(any(s.requires_desktop for s in actual))
        self.assertNotIn('native', report['requirements'])
        self.assertEqual(report['selected']['gates'], ['gate::tools/blood_controls_acceptance.py'])
        headless = replace(context, settings=Options(headless=True))
        self.assertEqual(build_steps(verify, headless, OUTPUT), actual)
        self.assertFalse(any(s.name.startswith('performance-') for s in actual))
        dev = replace(context, settings=Options(phase='development'))
        self.assert_blood_only(build_steps(verify, dev, OUTPUT), report_plan(dev, []))
        retry = replace(self.context(), settings=Options(desktop_only=True))
        steps = build_steps(verify, retry, OUTPUT)
        self.assertEqual([s.name for s in steps if s.requires_desktop],
                         ['acceptance-gate-blood_controls_desktop_acceptance'])
        self.assertEqual(report_plan(retry, steps)['selected']['gates'],
                         ['gate::tools/blood_controls_desktop_acceptance.py'])
        self.assertFalse(any('compile' in s.name for s in steps))
        self.assertEqual(report_plan(retry, steps)['requirements'], ['existing-blood-controls', 'native'])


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
            # A failed run must preserve Blood outputs across the next run's
            # reclamation pass while still disposing of Cargo scratch data.
            (category / 'selection.json').write_text(json.dumps({'components': ['blood-core']}))
            retained = category / 'build/warm'
            retained.mkdir(parents=True)
            (retained / 'core').write_bytes(b'prior build')
            steps = stalled_build_steps(root, category)
            self.assertEqual(Runner(root, output / 'evidence', steps).run(), 1)
            results = read_json(output / 'evidence/results.json')
            self.assertEqual([row['status'] for row in results], ['timed-out', 'not-run', 'passed'])
            with self.assertRaises(ProcessLookupError):
                os.kill(int((category / 'pid').read_text()), 0)
            self.assertFalse((category / 'build/release').exists())
            self.assertEqual((retained / 'core').read_bytes(), b'prior build')
            next_run = output / 'next'
            next_run.mkdir()
            (next_run / 'results.json').write_text('[]')
            self.assertEqual(reclaim_abandoned(root, next_run)['status'], 'passed')
            self.assertEqual((retained / 'core').read_bytes(), b'prior build')
            self.assertFalse(temporary_path(root, category).exists())
            self.assertEqual(read_json(category / 'category-cleanup.json')['status'], 'passed')


def stalled_build_steps(root, category):
    probe = """
import os, sys, time
from pathlib import Path
category = Path(sys.argv[1])
build = category / 'build/release'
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
