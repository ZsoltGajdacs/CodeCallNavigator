"""Only the actual compiler and linker can prove that each package stands on its own."""
import os
from pathlib import Path
import subprocess
import unittest

from verification.blood_boundaries import check_workspace
from verification.blood_linkage import inspect_binary


WORKSPACE = Path(__file__).resolve().parents[1] / 'blood'


class BloodBuild(unittest.TestCase):
    def build(self, member):
        check_workspace(WORKSPACE)
        self.assertTrue((WORKSPACE / "package.lock").is_file())
        version = subprocess.check_output(['blood', '--version'], cwd=WORKSPACE, text=True)
        self.assertRegex(version.strip(),
                         r'^blood 0\.0\.25 \((?:#[0-9a-f]{8}, )?store vintage #e480e909\)$')
        for mode in ('cold', 'warm'):
            binary = Path(os.environ['CARGO_TARGET_DIR']) / mode / member
            self.assertTrue(binary.is_file() and os.access(binary, os.X_OK), binary)

    def test_core(self):
        self.build('core')

    def test_engine(self):
        self.build('engine')

    def test_mcp(self):
        self.build('mcp')

    def test_desktop(self):
        self.build('desktop')

    def test_ui(self):
        self.build('ui')

    def test_desktop_is_headless(self):
        for mode in ('cold', 'warm'):
            binary = Path(os.environ['CARGO_TARGET_DIR']) / mode / 'desktop'
            inspect_binary(binary)
            subprocess.run([binary], check=True, env={}, timeout=10)

    def test_ui_consumes_the_desktop_contract(self):
        # The minimal entry checks the real desktop decision across both package
        # edges. It currently has no window capability or service grants.
        for mode in ('cold', 'warm'):
            binary = Path(os.environ['CARGO_TARGET_DIR']) / mode / 'ui'
            inspect_binary(binary)
            subprocess.run([binary], check=True, env={}, timeout=10)
