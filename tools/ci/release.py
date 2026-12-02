"""Validate main-based releases and publish complete assets through a draft."""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from release_version import STABLE_VERSION, baseline_version, next_version, version_parts

SOURCE_ARCHIVE = "CodeCallNavigator-source.tar.gz"
ASSET_NAMES = (
    "CodeCallNavigator.zip",
    "CodeCallNavigatorEngine.zip",
    "CodeCallNavigatorMcp.zip",
    "codecallnavigator-claude-code.zip",
    "codecallnavigator-codex.zip",
    SOURCE_ARCHIVE,
)


@dataclass(frozen=True)
class ReleaseTarget:
    tag: str
    repository: str
    commit: str


def git(root, *arguments):
    return subprocess.check_output(["git", "-C", str(root), *arguments], text=True).strip()


def verify_main_commit(root, ref, expected_commit):
    if ref != "refs/heads/main":
        raise RuntimeError("The release workflow requires the main branch")
    commit = git(root, "rev-parse", "--verify", "HEAD^{commit}")
    if commit != expected_commit:
        raise RuntimeError("The checkout does not match the workflow's commit")
    if commit not in main_history(root):
        raise RuntimeError("The selected commit is not in main's first-parent history")
    return commit


def main_history(root):
    return git(root, "rev-list", "--first-parent", "origin/main").splitlines()


def tag_commit(root, tag):
    result = subprocess.run(
        ["git", "-C", str(root), "rev-parse", "--verify", "--quiet", f"refs/tags/{tag}^{{commit}}"],
        capture_output=True, text=True, check=False,
    )
    if result.returncode not in (0, 1):
        result.check_returncode()
    return result.stdout.strip()


def stable_tags(tags):
    return [tag for tag in tags if tag.startswith("v") and STABLE_VERSION.fullmatch(tag[1:])]


def last_published_version(root, published_tags, history):
    for tag in sorted(stable_tags(published_tags), key=lambda tag: version_parts(tag[1:]), reverse=True):
        target = tag_commit(root, tag)
        if target in history:
            return tag[1:], target
    return baseline_version(), ""


def release_version(root, commit, published_tags):
    history = main_history(root)
    baseline, previous = last_published_version(root, published_tags, history)
    if previous and history.index(commit) >= history.index(previous):
        return None
    revision = f"{previous}..{commit}" if previous else commit
    messages = git(root, "log", "--no-merges", "-z", "--format=%B", revision).split("\0")
    return next_version(baseline, messages)


def published_release_tags(repository):
    return gh("api", "--paginate", f"repos/{repository}/releases",
              "--jq", ".[] | select(.draft == false and .prerelease == false) | .tag_name").splitlines()


def read_checksums(output):
    checksums = {}
    for line in (output / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (\S+)", line)
        if match is None or match[2] in checksums:
            raise RuntimeError("Release checksums must have one valid entry per archive")
        checksums[match[2]] = match[1]
    if set(checksums) != set(ASSET_NAMES):
        raise RuntimeError("Release checksums must cover the complete release archive set")
    return checksums


def verify_assets(output):
    for name, checksum in read_checksums(output).items():
        verify_file_checksum(output / name, checksum)


def verify_file_checksum(path, checksum):
    with path.open("rb") as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    if actual != checksum:
        raise RuntimeError(f"Release checksum mismatch: {path.name}")


def gh(*arguments, allow_missing=False):
    result = subprocess.run(["gh", *map(str, arguments)], capture_output=True, text=True)
    if result.returncode == 0:
        return result.stdout
    missing = "release not found" in result.stderr.lower() or "HTTP 404" in result.stderr
    if allow_missing and missing:
        return None
    raise RuntimeError(result.stderr.strip())


def release_notes(tag, repository, commit):
    source = f"https://github.com/{repository}/releases/download/{quote(tag, safe='')}/{SOURCE_ARCHIVE}"
    return (f"<!-- CodeCallNavigator release {commit} -->\n\n"
            "Apple Silicon macOS build (macOS 27 or newer). Ad hoc signed, not notarized.\n\n"
            "Run install.sh from the repository to install the app, shared runtime, and selected agent plugins.\n"
            "For a manual app-only install, extract CodeCallNavigator.zip.\n\n"
            f"[Matching complete source archive]({source}) includes pinned upstream sources, "
            "patches, Cargo dependency sources and rebuild instructions. GitHub's automatic "
            "source archives do not include all corresponding dependency sources.\n\n"
            "Verify the downloads against SHA256SUMS. AGPLv3; third-party terms are preserved. "
            "No guaranteed support, response or fixes.\n")


def prepare_draft(tag, repository, commit, notes_path):
    existing = gh("release", "view", tag, "--repo", repository, "--json", "isDraft,body,targetCommitish", allow_missing=True)
    if existing is None:
        gh("release", "create", tag, "--repo", repository, "--target", commit,
           "--title", tag, "--draft", "--notes-file", notes_path)
        return True
    release = json.loads(existing)
    if not release["isDraft"]:
        print(f"Release {tag} is already published; leaving its assets unchanged")
        return False
    if (release["targetCommitish"] != commit
            or f"<!-- CodeCallNavigator release {commit} -->" not in release["body"]):
        raise RuntimeError("Refusing to overwrite an unrelated release draft")
    return True


def publish(output, target, *, tag_exists):
    verify_assets(output)
    with tempfile.TemporaryDirectory(prefix="codecallnavigator-release-notes-") as temporary:
        notes = Path(temporary) / "notes.md"
        notes.write_text(release_notes(target.tag, target.repository, target.commit))
        if not prepare_draft(target.tag, target.repository, target.commit, notes):
            return
        assets = [output / name for name in (*ASSET_NAMES, "SHA256SUMS")]
        gh("release", "upload", target.tag, "--repo", target.repository, "--clobber", *assets)
        if not tag_exists:
            gh("api", "--method", "POST", f"repos/{target.repository}/git/refs",
               "-f", f"ref=refs/tags/{target.tag}", "-f", f"sha={target.commit}")
        gh("release", "edit", target.tag, "--repo", target.repository, "--draft=false")


def plan_version(root, repository, commit):
    manual = os.environ["GITHUB_EVENT_NAME"] == "workflow_dispatch"
    version = baseline_version() if manual else release_version(root, commit, published_release_tags(repository))
    with Path(os.environ["GITHUB_OUTPUT"]).open("a") as stream:
        print(f"version={version or ''}", file=stream)


def publish_version(root, output, target):
    version = target.tag[1:]
    version_parts(version)
    existing_commit = tag_commit(root, target.tag)
    if existing_commit and existing_commit != target.commit:
        raise RuntimeError(f"Release tag {target.tag} already points to {existing_commit}")
    available = release_version(root, target.commit, published_release_tags(target.repository))
    if available is None:
        return
    if available != version:
        raise RuntimeError("The published release baseline changed; rerun the entire workflow")
    publish(output, target, tag_exists=bool(existing_commit))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=("plan", "publish"))
    parser.add_argument("--version")
    args = parser.parse_args()
    commit = verify_main_commit(ROOT, os.environ["GITHUB_REF"], os.environ["GITHUB_SHA"])
    repository = os.environ["GITHUB_REPOSITORY"]
    if args.operation == "plan":
        plan_version(ROOT, repository, commit)
    else:
        if not args.version:
            parser.error("--version is required for publish")
        publish_version(ROOT, ROOT / "dist", ReleaseTarget(f"v{args.version}", repository, commit))


if __name__ == "__main__":
    main()
