"""Run native Blood unit cases without a UI host or a shared verdict cache."""
from pathlib import Path
import subprocess
import tempfile
import unittest

from verification.blood_build import WORKSPACE, blood_environment, compiler_cache, stage_desktop, stage_graph_fixture, stage_mcp


class BloodUnits(unittest.TestCase):
    def run_member(self, member):
        with tempfile.TemporaryDirectory() as scratch:
            env = blood_environment(compiler_cache('test-' + member))
            # Blood also selects downstream tests reaching the member. Engine
            # tests need the native libraries in the staged engine workspace.
            package = 'ccn_' + member
            workspace = WORKSPACE
            if member in ('mcp', 'desktop', 'ui'):
                workspace = Path(scratch) / f'{member}-workspace'
                if member == 'mcp':
                    stage_mcp(workspace)
                else:
                    stage_desktop(workspace, optimize=False)
                    stage_graph_fixture(workspace)
            subprocess.run(['blood', 'test', package, '-k', package + '.', '--frozen'],
                           cwd=workspace, env=env, check=True)
        # A temporary source copy may disappear, but its compiler store must
        # survive for the next run. Test verdicts must still be reevaluated.
        self.assertTrue(Path(env['BLOOD_DB']).exists(), env['BLOOD_DB'])
        self.assertEqual(env['BLOOD_NO_VERDICT_CACHE'], '1')

    def test_ui_contract(self):
        self.run_member('ui')

    def test_desktop_contract(self):
        self.run_member('desktop')

    def test_core_incidence(self):
        self.run_member('core')

    def test_mcp_wire(self):
        self.run_member('mcp')
