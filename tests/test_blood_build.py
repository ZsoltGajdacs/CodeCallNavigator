"""Only the actual compiler and linker can prove that each package stands on its own."""
import os
from pathlib import Path
import subprocess
import unittest

from verification.blood_boundaries import check_workspace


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
