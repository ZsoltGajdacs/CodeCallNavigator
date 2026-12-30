"""Run native Blood unit cases without a UI host or a shared verdict cache."""
from pathlib import Path
import subprocess
import tempfile
import unittest

from verification.blood_build import WORKSPACE, blood_environment, stage_desktop, stage_graph_fixture, stage_mcp


class BloodUnits(unittest.TestCase):
    def run_member(self, member):
        with tempfile.TemporaryDirectory() as cache:
            env = blood_environment(Path(cache))
            # Blood also selects downstream tests reaching the member. Engine
            # tests need the native libraries in the staged engine workspace.
            package = 'ccn_' + member
            workspace = WORKSPACE
            if member in ('mcp', 'desktop', 'ui'):
                workspace = Path(cache) / f'{member}-workspace'
                if member == 'mcp':
                    stage_mcp(workspace)
                else:
                    stage_desktop(workspace, optimize=False)
                    if member == 'ui':
                        stage_graph_fixture(workspace)
            subprocess.run(['blood', 'test', package, '-k', package + '.', '--frozen'],
                           cwd=workspace, env=env, check=True)

    def test_ui_contract(self):
        self.run_member('ui')

    def test_desktop_contract(self):
        self.run_member('desktop')

    def test_core_incidence(self):
        self.run_member('core')

    def test_mcp_wire(self):
        self.run_member('mcp')
