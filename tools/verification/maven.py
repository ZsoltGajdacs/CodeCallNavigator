"""Use the repository's Maven Central settings for project-owned builds."""
import os
from pathlib import Path
import shutil
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[2]


def maven_home(root):
    return root / "target/verification-maven"


def prepare(root):
    home = maven_home(root)
    home.mkdir(parents=True, exist_ok=True)
    # The offline image carries the same repository mirror used by this launcher.
    seed = os.environ.get("CODECALLNAVIGATOR_MAVEN_SEED")
    if seed and not (home / "repository").exists():
        shutil.copytree(seed, home / "repository")
    settings = (root / "tools/verification/maven-settings.xml").read_bytes()
    files = {"settings.xml": settings, "toolchains.xml": b"<toolchains/>\n"}
    for name, contents in files.items():
        path = home / name
        if path.is_file() and path.read_bytes() == contents:
            continue
        with tempfile.NamedTemporaryFile(dir=home, delete=False) as pending:
            temporary = Path(pending.name)
            try:
                pending.write(contents)
                pending.close()
                temporary.replace(path)
            finally:
                temporary.unlink(missing_ok=True)
    return home


def maven_environment(home):
    return {"MAVEN_USER_HOME": str(home), "MAVEN_ARGS": "", "MAVEN_OPTS": "",
            "MAVEN_CONFIG": "", "MAVEN_BASEDIR": "", "MAVEN_SKIP_RC": "1"}


def command(maven, home, arguments):
    settings = str(home / "settings.xml")
    toolchains = str(home / "toolchains.xml")
    return [maven, "--global-settings", settings, "--settings", settings,
            "--global-toolchains", toolchains, "--toolchains", toolchains,
            f"-Dmaven.project.settings={settings}", *arguments]


def configure(root, steps):
    if not any(step.name.startswith(("integration-", "acceptance-", "performance-")) for step in steps):
        return
    maven = shutil.which("mvn")
    if maven is None:
        return  # The suite preflight reports a missing required Maven.
    launcher = root / "tools/verification/maven-bin"
    values = maven_environment(prepare(root)) | {
        "CODECALLNAVIGATOR_VERIFY_MAVEN": str(Path(maven).resolve()),
        "CODECALLNAVIGATOR_VERIFY_PYTHON": sys.executable,
        "CODECALLNAVIGATOR_TEST_MAVEN": str(launcher / "mvn"),
    }
    for step in steps:
        path = step.environment.get("PATH", os.environ.get("PATH", os.defpath))
        step.environment.update(values | {"PATH": os.pathsep.join((str(launcher), path))})


def main(arguments):
    executable = os.environ.get("CODECALLNAVIGATOR_VERIFY_MAVEN") or shutil.which("mvn")
    launcher = ROOT / "tools/verification/maven-bin/mvn"
    if not executable or Path(executable).resolve() == launcher.resolve():
        sys.exit("Install Maven 3.9+ or 4 and expose its executable on PATH.")
    executable = str(Path(executable).resolve())
    home = prepare(ROOT)
    environment = os.environ | maven_environment(home)
    environment.pop("MAVEN_REPO_CENTRAL", None)
    os.execve(executable, command(executable, home, arguments), environment)


if __name__ == "__main__":
    main(sys.argv[1:])
