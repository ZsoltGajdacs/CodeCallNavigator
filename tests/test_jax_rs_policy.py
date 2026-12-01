"""Run the Java route policy directly using in-memory declarations."""

from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class JaxRsPolicyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        directory = tempfile.TemporaryDirectory(prefix="jax-rs-policy-")
        cls.addClassCleanup(directory.cleanup)
        cls.classes = directory.name
        adapter = ROOT / "tools/java-bytecode/src"
        package = Path("java/codecallnavigator/bytecode")
        cls.run_checked(
            "javac", "-d", cls.classes,
            adapter / "main" / package / "JaxRsRoutePolicy.java",
            adapter / "test" / package / "JaxRsRoutePolicyTest.java",
        )

    @staticmethod
    def run_checked(*command):
        result = subprocess.run(command, capture_output=True, text=True, timeout=30)
        if result.returncode:
            raise AssertionError(result.stderr or result.stdout)

    def check_case(self, case):
        self.run_checked("java", "-cp", self.classes,
                         "codecallnavigator.bytecode.JaxRsRoutePolicyTest", case)

    def test_path_precedence_and_composition(self):
        self.check_case("paths")

    def test_annotation_inheritance_and_replacement(self):
        self.check_case("inheritance")

    def test_conflicts_and_dynamic_locators(self):
        self.check_case("conflicts")

    def test_explicit_and_custom_http_verbs(self):
        self.check_case("verbs")
