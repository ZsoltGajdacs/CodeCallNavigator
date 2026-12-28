"""Run native Blood unit cases without a UI host or a shared verdict cache."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class BloodUnits(unittest.TestCase):
    def run_member(self, member):
        with tempfile.TemporaryDirectory() as cache:
            env = dict(os.environ, XDG_CACHE_HOME=cache, BLOOD_DB=str(Path(cache) / 'store'),
                       BLOOD_NO_VERDICT_CACHE='1')
            env.pop('BLOOD_DAEMON', None)
            subprocess.run(['blood', 'test', 'ccn_' + member, '--frozen'],
                           cwd=Path(__file__).resolve().parents[1] / 'blood', env=env, check=True)

    def test_desktop_contract(self):
        self.run_member('desktop')

    def test_core_incidence(self):
        self.run_member('core')
