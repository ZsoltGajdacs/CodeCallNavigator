#!/usr/bin/env python3
"""Fetch pinned public dependencies without installing any SDKs."""
import hashlib
import argparse
import json
import os
import shutil
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
CALLATLAS_TARGET_FRAMEWORK = "net11.0"


def callatlas_output(root):
    return root / "vendor/callatlas/src/CallAtlas.Cli/bin/Release" / CALLATLAS_TARGET_FRAMEWORK


def build_callatlas():
    project = ROOT / "vendor/callatlas/src/CallAtlas.Cli/CallAtlas.Cli.csproj"
    subprocess.run(["dotnet", "build", str(project), "-c", "Release"], check=True)


def fetch_repository(name, spec):
    destination = ROOT / "vendor" / name
    if not destination.exists():
        subprocess.run(["git", "clone", spec["repository"], str(destination)], check=True)
    command = ["git", "-C", str(destination)]
    revision = subprocess.check_output([*command, "rev-parse", "HEAD"], text=True).strip()
    target = spec["revision"]
    checkout = [*command, "checkout", "--detach", "--no-overwrite-ignore"]
    if revision == target:
        subprocess.run([*checkout, target], check=True)
        return

    previous = spec.get("previous_revision", {})
    old_patch = previous_checkout_patch(command, revision, previous)
    if subprocess.run([*command, "cat-file", "-e", f"{target}^{{commit}}"],
                      stderr=subprocess.DEVNULL).returncode:
        subprocess.run([*command, "fetch", "--no-tags", spec["repository"], target], check=True)
    if old_patch is None:
        subprocess.run([*checkout, target], check=True)
    else:
        migrate_checkout_patch(command, spec, revision, old_patch)


def previous_checkout_patch(command, revision, previous):
    refusal = f"Refusing to overwrite changes in {command[-1]}"
    if subprocess.run([*command, "diff", "--cached", "--quiet"]).returncode or hidden_index_paths(command):
        raise RuntimeError(refusal)
    difference = checkout_patch(command)
    if not difference:
        return None
    if previous.get("revision") == revision:
        patch = matching_patch(previous, difference)
        if patch is not None:
            return patch
    raise RuntimeError(refusal)


def migrate_checkout_patch(command, spec, revision, old_patch):
    new_patch = verified_patch(spec)
    checkout = [*command, "checkout", "--detach", "--no-overwrite-ignore"]
    branch = subprocess.run([*command, "symbolic-ref", "--quiet", "--short", "HEAD"],
                            check=False, capture_output=True, text=True).stdout.strip()
    subprocess.run([*command, "apply", "--reverse", str(old_patch)], check=True)
    try:
        subprocess.run([*checkout, spec["revision"]], check=True)
        subprocess.run([*command, "apply", str(new_patch)], check=True)
    except (subprocess.CalledProcessError, KeyboardInterrupt):
        restore = [*command, "checkout", "--no-overwrite-ignore", branch] if branch else [*checkout, revision]
        subprocess.run(restore, check=True)
        subprocess.run([*command, "apply", str(old_patch)], check=True)
        raise


def verified_patch(spec, prefix=""):
    patch = ROOT / spec[f"{prefix}patch"]
    if hashlib.sha256(patch.read_bytes()).hexdigest() != spec[f"{prefix}patch_sha256"]:
        raise RuntimeError(f"Patch checksum mismatch: {patch}")
    return patch


def apply_patch(spec, name="callatlas"):
    patch = verified_patch(spec)
    repository = ROOT / "vendor" / name
    # Rune's recorded patch uses eight-digit object IDs. Git otherwise varies
    # their width with repository size, breaking byte-for-byte repeat checks.
    command = ["git", "-C", str(repository)]
    if name == "rune":
        command.extend(["-c", "core.abbrev=8"])
    difference = checkout_patch(command)
    if difference == patch.read_bytes():
        return
    if not difference:
        subprocess.run([*command, "apply", str(patch)], check=True)
        return
    upgrade_legacy_patch(command, spec, difference, patch)


def checkout_patch(command):
    untracked = subprocess.check_output([*command, "ls-files", "--others", "--exclude-standard", "-z"])
    marked = hidden_index_paths(command)
    environment = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}
    if not untracked and not marked:
        return source_diff(command, environment)
    # git apply leaves newly added source files untracked. Include them in the
    # exact-patch comparison without modifying the real index or staging work.
    # Unrelated files make the complete diff differ and are rejected by callers.
    with tempfile.TemporaryDirectory(prefix="codecallnavigator-patch-index-") as temporary:
        original_index = subprocess.check_output([*command, "rev-parse", "--path-format=absolute", "--git-path", "index"],
                                                 env=environment, text=True).strip()
        temporary_index = Path(temporary) / "index"
        shutil.copyfile(original_index, temporary_index)
        environment.update(GIT_INDEX_FILE=str(temporary_index), GIT_LITERAL_PATHSPECS="1")
        clear_index_flags(command, environment, marked)
        if untracked:
            subprocess.run([*command, "add", "--intent-to-add", "--pathspec-from-file=-", "--pathspec-file-nul"],
                           input=untracked, env=environment, check=True)
        return source_diff(command, environment)


def source_diff(command, environment):
    return subprocess.check_output([*command, "diff", "--no-ext-diff", "--no-textconv", "--binary", "HEAD"], env=environment)


def hidden_index_paths(command):
    entries = subprocess.check_output([*command, "ls-files", "-v", "-z"]).split(b"\0")
    paths = [entry[2:] for entry in entries if entry[:1] == b"S" or entry[:1].islower()]
    return b"\0".join(paths) + b"\0" if paths else b""


def clear_index_flags(command, environment, paths):
    if not paths:
        return
    for option in ("--no-assume-unchanged", "--no-skip-worktree"):
        subprocess.run([*command, "update-index", option, "-z", "--stdin"], input=paths, env=environment, check=True)


def matching_patch(spec, difference):
    candidates = [verified_patch(spec, key.removesuffix("patch"))
                  for key in sorted(spec) if key == "patch" or key.endswith("_patch")]
    return next((candidate for candidate in candidates if difference == candidate.read_bytes()), None)


def upgrade_legacy_patch(command, spec, difference, patch):
    legacy = matching_patch(spec, difference)
    if legacy is None:
        raise RuntimeError(f"Dependency source differs from the supported patch (tracked edits or unrelated untracked files); inspect {command[-1]}")
    # Upgrade only the exact previously shipped patch. git apply checks every hunk
    # before writing; restore the legacy patch if applying its replacement fails.
    subprocess.run([*command, "apply", "--reverse", str(legacy)], check=True)
    try:
        subprocess.run([*command, "apply", str(patch)], check=True)
    except subprocess.CalledProcessError:
        subprocess.run([*command, "apply", str(legacy)], check=True)
        raise


def build_java_adapter():
    if sys.platform == "darwin":
        java_home = subprocess.check_output(["/usr/libexec/java_home", "-v", "25"], text=True).strip()
    elif os.environ.get("JAVA_HOME"):
        java_home = os.environ["JAVA_HOME"]
    elif javac := shutil.which("javac"):
        java_home = str(Path(javac).resolve().parents[1])
    else:
        raise RuntimeError("Install JDK 25 and set JAVA_HOME")
    environment = {**os.environ, "JAVA_HOME": java_home}
    subprocess.run([str(ROOT / "fixtures/gradle/gradlew"), "--project-dir", str(ROOT / "tools/java-bytecode"),
                    "installDist", "--console=plain", "--no-configuration-cache"], env=environment, check=True)
    subprocess.run([str(ROOT / "fixtures/gradle/gradlew"), "--project-dir", str(ROOT / "tools/maven-metadata"),
                    "jar", "--console=plain", "--no-configuration-cache"], env=environment, check=True)


def jdt_present(destination):
    launchers = list((destination / "plugins").glob("org.eclipse.equinox.launcher_*.jar"))
    return len(launchers) == 1 and (destination / "config_mac_arm" / "config.ini").is_file()


def download_verified(specification, destination):
    urllib.request.urlretrieve(specification["url"], destination)
    if hashlib.sha256(destination.read_bytes()).hexdigest() != specification["sha256"]:
        raise RuntimeError(f"Downloaded artifact checksum mismatch: {destination.name}")


def fetch_lombok(spec):
    destination = ROOT / "vendor" / f"lombok-{spec['version']}.jar"
    if destination.is_file() and hashlib.sha256(destination.read_bytes()).hexdigest() == spec["sha256"]:
        return
    with tempfile.TemporaryDirectory(prefix="codecallnavigator-lombok-") as temporary:
        download = Path(temporary) / "lombok.jar"
        download_verified(spec, download)
        destination.write_bytes(download.read_bytes())


def fetch_jdt(spec):
    destination = ROOT / "vendor" / "jdtls"
    marker = destination / ".codecallnavigator-sha256"
    if verified_jdt_cache(destination, spec["sha256"]):
        return
    if destination.exists() and any(destination.iterdir()):
        raise RuntimeError(f"Unverified existing JDT directory: {destination}; use a fresh vendor directory")
    with tempfile.TemporaryDirectory(prefix="codecallnavigator-download-") as temporary:
        archive = Path(temporary) / "jdt.tar.gz"
        download_verified(spec, archive)
        destination.mkdir(parents=True, exist_ok=True)
        with tarfile.open(archive) as bundle:
            bundle.extractall(destination, filter="data")
        marker.write_text(spec["sha256"] + "\n")


def verified_jdt_cache(destination, checksum):
    marker = destination / ".codecallnavigator-sha256"
    if not marker.is_file():
        return False
    return marker.read_text().strip() == checksum and jdt_present(destination)


def check_typescript_adapter():
    """Validate shipped bridge syntax without installing Node or project dependencies."""
    node = shutil.which("node")
    if node:
        for source in sorted((ROOT / "tools/typescript").glob("*.js")):
            subprocess.run([node, "--check", source], check=True)


def bootstrap_selected(lock, languages, *, desktop=True):
    """Headless adapter checks can run without the Rust desktop checkout."""
    if desktop:
        fetch_repository('rune', lock['rune'])
        apply_patch(lock['rune'], 'rune')
    if 'csharp' in languages:
        fetch_repository('callatlas', lock['callatlas'])
        apply_patch(lock['callatlas'])
        build_callatlas()
    if 'java' in languages:
        fetch_repository('java-callgraph2', lock['java-callgraph2'])
        build_java_adapter()
    if 'typescript' in languages:
        check_typescript_adapter()


def main():
    if sys.version_info < (3, 12):
        raise SystemExit("Dependency bootstrap requires Python 3.12+ for safe archive extraction.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jdt-investigation", action="store_true", help="Also fetch the rejected JDT/Lombok setup for reproducing its acceptance failure")
    parser.add_argument('--language', action='append', choices=('csharp', 'java', 'typescript'),
                        help='Prepare selected adapters only; repeat to combine (default: all)')
    parser.add_argument('--fonts-only', action='store_true', help='Prepare the pinned Inter assets for Blood')
    parser.add_argument('--adapters-only', action='store_true', help='Prepare compiler adapters without Rune')
    args = parser.parse_args()
    lock = json.loads((ROOT / "analyzers.lock.json").read_text())
    (ROOT / "vendor").mkdir(exist_ok=True)
    if args.fonts_only:
        bootstrap_selected(lock, set())
        return
    if args.jdt_investigation:
        fetch_jdt(lock["jdtls"])
        fetch_lombok(lock["lombok"])
    bootstrap_selected(lock, set(args.language or ('csharp', 'java', 'typescript')), desktop=not args.adapters_only)


if __name__ == "__main__":
    main()
