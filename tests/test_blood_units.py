"""Run native Blood unit cases without a UI host or a shared verdict cache."""
from pathlib import Path
import subprocess
import tempfile
import unittest

from verification.blood_build import blood_environment


class BloodUnits(unittest.TestCase):
    def run_member(self, member):
        with tempfile.TemporaryDirectory() as cache:
            env = blood_environment(Path(cache))
            subprocess.run(['blood', 'test', 'ccn_' + member, '--frozen'],
                           cwd=Path(__file__).resolve().parents[1] / 'blood', env=env, check=True)

    def test_desktop_contract(self):
        self.run_member('desktop')

    def test_core_incidence(self):
        self.run_member('core')
