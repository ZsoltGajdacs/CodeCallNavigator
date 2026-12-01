"""The opt-in Git gate cannot intercept arbitrary projects or Git commands."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from comparison_desktop_cleanup import query_leases, wait_groups
from comparison_desktop_fixture import git
from comparison_desktop_gate import COLLISIONS, HELD, OBSERVED, Gate, resolution_arguments


class ComparisonGitGateTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name).resolve()
        self.project = self.root / "project"
        self.project.mkdir()
        self.output = self.root / "output"
        self.output.mkdir()
        self.commit = "a" * 40
        self.gate = Gate(self.project, self.output, "b" * 32, self.commit)

    def test_only_exact_project_base_ref_and_argument_vector_can_enter(self):
        self.gate.install()
        self.gate.arm()
        arguments = resolution_arguments(self.project, self.commit)
        for changed in [arguments[1:], [*arguments, "extra"],
                        resolution_arguments(self.root, self.commit),
                        [*arguments[:-1], "refs/tags/fixture-after^{commit}"]]:
            subprocess.run([self.output / "path/git", *changed],
                           capture_output=True, timeout=5)
            self.assertFalse((self.output / "gate-held.json").exists())

    def test_nonmatching_real_git_delegates_without_waiting_or_producing_proof(self):
        self.gate.install()
        self.gate.arm()
        output = subprocess.run([self.output / "path/git", "--version"],
                                capture_output=True, text=True, timeout=5, check=True)
        self.assertTrue(output.stdout.startswith("git version"))
        self.assertFalse((self.output / "gate-held.json").exists())

    def fixture_commit(self):
        git(self.project, "init", "--quiet")
        git(self.project, "-c", "user.name=Gate test", "-c", "user.email=gate@example.test",
            "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null",
            "commit", "--quiet", "--allow-empty", "-m", "Fixture commit")
        return git(self.project, "rev-parse", "HEAD")

    def start_query_owner(self, engine, arguments):
        engine.write_text("#!/usr/bin/python3\nimport subprocess,sys\n"
                          f"child=subprocess.Popen({arguments!r})\n"
                          "sys.stdin.readline()\n"
                          "child.terminate()\n"
                          "child.wait()\n")
        engine.chmod(0o755)
        # Model only application ownership and cancellation, using a real Git child.
        launch = ("import subprocess,sys\n"
                  f"subprocess.Popen({[str(engine), 'query-session']!r},start_new_session=True).wait()\n"
                  "sys.stdin.read()\n")
        return subprocess.Popen([sys.executable, "-c", launch], stdin=subprocess.PIPE, text=True)

    def test_second_matching_git_resolves_commit_without_replacing_held_proof(self):
        commit = self.fixture_commit()
        engine = self.root / "test-engine"
        gate = Gate(self.project, self.output, "b" * 32, commit, engine)
        gate.install()
        gate.arm()
        arguments = [str(self.output / "path/git"), *resolution_arguments(self.project, commit)]
        app = self.start_query_owner(engine, arguments)
        try:
            proof = gate.wait(app, 5)
            leases = query_leases(app, engine)
            self.assertEqual([lease.pid for lease in leases], [proof["parent"]])
            other = subprocess.run(arguments, check=True, capture_output=True, text=True, timeout=5)
            self.assertEqual(other.stdout.strip(), commit)
            self.assertEqual(json.loads((self.output / HELD).read_text()), proof)
            self.assertEqual(json.loads((self.output / OBSERVED).read_text()), proof)
            collision, = (self.output / COLLISIONS).glob("*.json")
            competing = json.loads(collision.read_text())
            self.assertNotEqual(competing["pid"], proof["pid"])
            self.assertEqual(competing["arguments"], proof["arguments"])
            app.stdin.write("cancel\n")
            app.stdin.flush()
            self.assertTrue(wait_groups(leases, 5))
            self.assertIsNone(app.poll())
            with self.assertRaises(ValueError) as error:
                gate.release(app)
            self.assertIn(f"Git gate collision: held PID {proof['pid']}", str(error.exception))
            self.assertIn(f"competing PID {competing['pid']}", str(error.exception))
        finally:
            try:
                gate.disarm()
            finally:
                app.stdin.close()
                app.wait(timeout=5)

    def test_gate_stale_state_and_unentered_release_fail_closed(self):
        self.gate.arm()
        with self.assertRaises(ValueError):
            self.gate.arm()
        with self.assertRaises(ValueError):
            self.gate.release(None)

    def test_noncanonical_projects_and_unknown_tokens_are_rejected(self):
        alias = self.root / "alias"
        alias.symlink_to(self.project)
        with self.assertRaises(ValueError):
            Gate(alias, self.output, "b" * 32, self.commit)
        with self.assertRaises(ValueError):
            Gate(self.project, self.output, "arbitrary", self.commit)


if __name__ == "__main__":
    unittest.main()
