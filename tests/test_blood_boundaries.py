"""Protect the Blood package graph, including test-only and native source edges."""
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
from verification.blood_boundaries import check_manifest, check_source, check_workspace_manifest


def manifest(member, dependency='', extra=''):
    dep = f'Dep {{ name: "ccn_{dependency}" }}' if dependency else ''
    return f'''Package {{
        name: "ccn_{member}"
        entry: "ccn_{member}.main"
        caps: []
        deps: [{dep}]
        {extra}
    }}'''


class BloodBoundary(unittest.TestCase):
    def test_only_direct_product_dependencies_are_accepted(self):
        for member, dependency in [('core', ''), ('engine', 'core'), ('desktop', 'core'),
                                    ('mcp', ''), ('ui', 'desktop')]:
            with self.subTest(member=member):
                check_manifest(member, manifest(member, dependency))

    def test_core_and_mcp_cannot_depend_on_consumers_even_in_tests(self):
        for member in ('core', 'mcp'):
            for dependency in ('core', 'engine', 'desktop', 'ui', 'mcp'):
                if dependency == member:
                    continue
                with self.subTest(member=member, dependency=dependency):
                    with self.assertRaises(ValueError):
                        check_manifest(member, manifest(member, dependency))
                    extra = f'test_deps: [Dep {{ name: "ccn_{dependency}" }}]'
                    with self.assertRaises(ValueError):
                        check_manifest(member, manifest(member, extra=extra))

    def test_desktop_cannot_link_engine_by_dependency_or_native_link(self):
        with self.assertRaises(ValueError):
            check_manifest('desktop', manifest('desktop', 'engine'))
        ffi = 'ffi: Ffi { macos: Link { libs: ["ccn_engine"] } }'
        with self.assertRaises(ValueError):
            check_manifest('desktop', manifest('desktop', 'core', ffi))

    def test_forbidden_product_references_and_source_inclusion_are_rejected(self):
        cases = [('core', 'ccn_desktop.open()'), ('desktop', 'ccn_engine.analyze()'),
                 ('mcp', 'test "helpers" { ccn_core.query() }'),
                 ('mcp', 'include("../../core/main.blood")'),
                 ('mcp', 'namespace ccn_engine')]
        for member, source in cases:
            with self.subTest(source=source), self.assertRaises(ValueError):
                check_source(member, f'namespace ccn_{member}\n{source}')

    def test_allowed_qualified_calls_are_accepted(self):
        check_source('desktop', 'namespace ccn_desktop\nfn run() { ccn_core.query() }')

    def test_workspace_rejects_extra_members_and_toolchain_drift(self):
        workspace = 'Workspace { toolchain: "0.0.25" members: ["core", "engine", "mcp", "desktop", "ui"] }'
        check_workspace_manifest(workspace)
        with self.assertRaises(ValueError):
            check_workspace_manifest(workspace.replace('"ui"', '"ui", "other"'))
        with self.assertRaises(ValueError):
            check_workspace_manifest(workspace.replace('0.0.25', '0.0.26'))
