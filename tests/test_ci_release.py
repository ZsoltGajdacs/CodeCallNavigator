"""Exercise release eligibility and publication without publishing test releases."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from ci import release


def git(root, *arguments):
    return subprocess.check_output(["git", "-C", str(root), *arguments], stderr=subprocess.DEVNULL).decode().strip()


class VersionRuleTests(unittest.TestCase):
    def test_selects_largest_bump(self):
        for messages, expected in [
            (["fix: correct output"], "0.1.1"),
            (["FIX(engine): correct output", "feat: show output"], "0.2.0"),
            (["feat: show output", "fix!: change format"], "1.0.0"),
            (["docs: update output\n\nBREAKING CHANGE: remove old format"], "1.0.0"),
            (["fix: update output\n\nBREAKING-CHANGE: remove old format"], "1.0.0"),
            (["fix: update output\n\nExample text\nBREAKING CHANGE: sample\n\nRefs: #12"], "0.1.1"),
            (["chore: update metadata", "Legacy fix"], None),
        ]:
            with self.subTest(messages=messages):
                self.assertEqual(release.next_version("0.1.0", messages), expected)


class ReleaseHistoryTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        git(self.root, "init", "--initial-branch=main")
        git(self.root, "config", "user.name", "Release test")
        git(self.root, "config", "user.email", "release@example.invalid")
        self.base = self.commit("Initial import")
        self.update_main()

    def commit(self, message):
        git(self.root, "commit", "--allow-empty", "-m", message)
        return git(self.root, "rev-parse", "HEAD")

    def update_main(self):
        commit = git(self.root, "rev-parse", "main")
        git(self.root, "update-ref", "refs/remotes/origin/main", commit)
        return commit

    def test_first_release_uses_develop_commits_from_merge(self):
        git(self.root, "switch", "-c", "develop")
        self.commit("fix: retain state")
        self.commit("feat(cli): report version")
        git(self.root, "switch", "main")
        git(self.root, "merge", "--no-ff", "develop", "-m", "Merge develop")
        main = self.update_main()
        self.assertEqual(release.verify_main_commit(self.root, "refs/heads/main", main), main)
        self.assertEqual(release.release_version(self.root, main, []), "0.2.0")

    def test_only_published_stable_main_tags_are_baselines(self):
        published = self.commit("feat: published change")
        git(self.root, "tag", "-a", "v0.10.0", "-m", "Published")
        git(self.root, "tag", "v0.9.9", self.base)
        git(self.root, "tag", "v80.0.0")
        git(self.root, "tag", "v81.0.0-rc.1")
        git(self.root, "switch", "-c", "side")
        self.commit("feat!: unrelated")
        git(self.root, "tag", "v90.0.0")
        git(self.root, "switch", "main")
        self.commit("fix: avoid lost state")
        main = self.update_main()
        public_tags = ["v0.9.9", "v0.10.0", "v81.0.0-rc.1", "v90.0.0"]
        self.assertEqual(release.release_version(self.root, main, public_tags), "0.10.1")
        self.assertIsNone(release.release_version(self.root, published, public_tags))
        self.assertIsNone(release.release_version(self.root, self.base, public_tags))

    def test_manual_build_requires_main_event_and_exact_checkout(self):
        with self.assertRaisesRegex(RuntimeError, "requires the main branch"):
            release.verify_main_commit(self.root, "refs/heads/develop", self.base)
        with self.assertRaisesRegex(RuntimeError, "checkout"):
            release.verify_main_commit(self.root, "refs/heads/main", "other")

    def test_unmerged_commit_is_rejected(self):
        git(self.root, "switch", "-c", "develop")
        other = self.commit("feat: stay on develop")
        with self.assertRaisesRegex(RuntimeError, "first-parent"):
            release.verify_main_commit(self.root, "refs/heads/main", other)


class PublicationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.output = Path(self.temporary.name)
        self.target = release.ReleaseTarget("v1.0.0", "owner/repo", "a" * 40)
        lines = []
        for name in release.ASSET_NAMES:
            content = ("built asset " + name).encode()
            (self.output / name).write_bytes(content)
            lines.append(f"{hashlib.sha256(content).hexdigest()}  {name}\n")
        (self.output / "SHA256SUMS").write_text("".join(lines))

    def test_corrupt_asset_cannot_publish(self):
        (self.output / release.ASSET_NAMES[0]).write_bytes(b"corrupt binary")
        with self.assertRaisesRegex(RuntimeError, "checksum"):
            release.verify_assets(self.output)

    def test_missing_archive_is_rejected_before_github_mutation(self):
        (self.output / release.ASSET_NAMES[-1]).unlink()
        with patch.object(release, "gh") as gh:
            with self.assertRaises(FileNotFoundError):
                release.publish(self.output, self.target, tag_exists=False)
        gh.assert_not_called()

    def test_duplicate_checksum_entry_is_rejected_before_github_mutation(self):
        manifest = self.output / "SHA256SUMS"
        lines = manifest.read_text().splitlines()
        lines[-1] = lines[0]
        manifest.write_text("\n".join(lines) + "\n")
        with patch.object(release, "gh") as gh:
            with self.assertRaisesRegex(RuntimeError, "exactly the three"):
                release.publish(self.output, self.target, tag_exists=False)
        gh.assert_not_called()

    def test_publication_uses_draft_until_all_assets_are_uploaded(self):
        commands = []

        def gh(*arguments, **kwargs):
            commands.append(arguments)
            if arguments[:2] == ("release", "view"):
                return None
            return ""

        with patch.object(release, "gh", side_effect=gh):
            release.publish(self.output, self.target, tag_exists=False)
        operations = [command[1] for command in commands]
        self.assertEqual(operations, ["view", "create", "upload", "--method", "edit"])
        self.assertIn("--draft", commands[1])
        self.assertIn("--draft=false", commands[-1])
        self.assertEqual(commands[-2][0], "api")
        self.assertIn("ref=refs/tags/v1.0.0", commands[-2])
        self.assertIn(f"sha={'a' * 40}", commands[-2])
        for name in (*release.ASSET_NAMES, "SHA256SUMS"):
            self.assertIn(self.output / name, commands[2])

    def test_failed_upload_leaves_release_unpublished(self):
        commands = []

        def gh(*arguments, **kwargs):
            commands.append(arguments)
            if arguments[:2] == ("release", "view"):
                return None
            if arguments[:2] == ("release", "upload"):
                raise RuntimeError("upload failed")
            return ""

        with patch.object(release, "gh", side_effect=gh):
            with self.assertRaisesRegex(RuntimeError, "upload failed"):
                release.publish(self.output, self.target, tag_exists=False)
        self.assertEqual([command[1] for command in commands], ["view", "create", "upload"])

    def test_unrelated_draft_cannot_be_overwritten(self):
        draft = json.dumps({"isDraft": True, "body": "Someone else's draft", "targetCommitish": "another commit"})
        with patch.object(release, "gh", return_value=draft) as gh:
            with self.assertRaisesRegex(RuntimeError, "draft"):
                release.publish(self.output, self.target, tag_exists=False)
        self.assertEqual(gh.call_count, 1)

    def test_owned_draft_resumes_upload_without_creating_another_release(self):
        commit = self.target.commit
        draft = json.dumps({"isDraft": True, "body": f"<!-- CodeCallNavigator release {commit} -->", "targetCommitish": commit})
        with patch.object(release, "gh", side_effect=[draft, "", ""]) as gh:
            release.publish(self.output, self.target, tag_exists=True)
        operations = [call.args[1] for call in gh.call_args_list]
        self.assertEqual(operations, ["view", "upload", "edit"])
        self.assertIn("--clobber", gh.call_args_list[1].args)
        self.assertIn("--draft=false", gh.call_args_list[-1].args)

    def test_already_published_release_does_not_overwrite_assets(self):
        published = json.dumps({"isDraft": False, "body": "Published notes"})
        with patch.object(release, "gh", return_value=published) as gh:
            release.publish(self.output, self.target, tag_exists=False)
        self.assertEqual(gh.call_count, 1)
        self.assertEqual(gh.call_args.args[:2], ("release", "view"))


if __name__ == "__main__":
    unittest.main()
