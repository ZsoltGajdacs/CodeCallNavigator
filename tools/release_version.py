"""Version rules shared by release automation and packaging."""
import re
import tomllib
from pathlib import Path

STABLE_VERSION = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
HEADER = re.compile(r"([a-z][a-z0-9-]*)(?:\([^)]+\))?(!)?: \S", re.IGNORECASE)
TRAILER = re.compile(r"(?:[A-Za-z0-9-]+|BREAKING CHANGE)(?:: | #)\S")
BREAKING = re.compile(r"(?:^|\n)(?:BREAKING CHANGE|BREAKING-CHANGE): \S")
ROOT = Path(__file__).resolve().parents[1]


def version_parts(version):
    match = STABLE_VERSION.fullmatch(version)
    if not match:
        raise ValueError(f"Expected a stable MAJOR.MINOR.PATCH version, got {version!r}")
    return tuple(map(int, match.groups()))


def baseline_version():
    return tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]


def commit_bump(message):
    header = HEADER.match(message)
    if not header:
        return 0
    footer = message.rstrip().rpartition("\n\n")[2]
    if header[2] or (TRAILER.match(footer) and BREAKING.search(footer)):
        return 3
    return {"fix": 1, "feat": 2}.get(header[1].lower(), 0)


def next_version(baseline, messages):
    bump = max(map(commit_bump, messages), default=0)
    if not bump:
        return None
    parts = list(version_parts(baseline))
    index = 3 - bump
    parts[index] += 1
    parts[index + 1:] = [0] * (bump - 1)
    return ".".join(map(str, parts))
