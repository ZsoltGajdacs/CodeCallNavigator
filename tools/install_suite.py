#!/usr/bin/env python3
"""Install the local CodeCallNavigator suite or build its developer runtime."""

import argparse
from contextlib import contextmanager, suppress
from dataclasses import dataclass
import json
import os
from pathlib import Path, PurePosixPath
import platform
import plistlib
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time
from urllib.parse import quote
from urllib.request import Request, urlopen
import zipfile

from ci.release import ASSET_NAMES, read_checksums, verify_file_checksum
import install_cli

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "ZsoltGajdacs/CodeCallNavigator"
APP = "CodeCallNavigator.app"
MCP = "codecallnavigator-mcp"
SUITE = "codecallnavigator-suite"
MCP_PACKAGE = "CodeCallNavigatorMcp"
BASE_ASSETS = ("CodeCallNavigator.zip", "CodeCallNavigatorEngine.zip", "CodeCallNavigatorMcp.zip")
CATALOG_MARKER = ".codecallnavigator-suite-catalog"
RUNTIME_MARKER = ".codecallnavigator-suite-runtime"


@dataclass(frozen=True)
class Host:
    key: str
    executable: str
    manifest: str
    catalog: str
    mcp_config: str

    @property
    def package(self):
        return f"codecallnavigator-{self.key}"


HOSTS = {
    "codex": Host("codex", "codex", "plugin.json", ".agents/plugins/marketplace.json", "mcp.json"),
    "claude-code": Host("claude-code", "claude", ".claude-plugin/plugin.json",
                        ".claude-plugin/marketplace.json", ".mcp.json"),
}


@dataclass(frozen=True)
class RuntimePaths:
    cli: Path
    mcp: Path


@dataclass(frozen=True)
class CatalogInstall:
    host: Host
    executable: str
    source: Path
    destination: Path
    name: str
    plugin: str

    def install(self):
        require_catalog_binding(self.host, self.executable, self.name, self.destination)
        publish_catalog(self.source, self.destination)
        print(f"Registering {self.plugin} in {self.host.key}…", flush=True)
        self.register()

    def register(self):
        command = [self.executable, "plugin"]
        subprocess.run([*command, "marketplace", "add", self.destination], check=True)
        if self.host.key == "codex":
            subprocess.run([*command, "add", self.plugin], check=True)
            return
        plugins = host_json(self.executable, "list", "--json")
        installed = any(entry["id"] == self.plugin and entry["scope"] == "user" for entry in plugins)
        operation = "update" if installed else "install"
        if installed:
            subprocess.run([*command, "marketplace", "update", self.name], check=True)
        subprocess.run([*command, operation, self.plugin, "--scope", "user"], check=True)


class CleanupUnconfirmed(RuntimeError):
    """The run workspace may still be in use and must be retained."""


def interrupt(signum, _frame):
    raise KeyboardInterrupt(signal.Signals(signum).name)


@contextmanager
def finish_publication():
    """Deliver a catchable interruption after publication or its rollback."""
    pending = None

    def defer(signum, _frame):
        nonlocal pending
        pending = signum

    signals = (signal.SIGINT, signal.SIGTERM)
    previous = {signum: signal.getsignal(signum) for signum in signals}
    try:
        for signum in signals:
            signal.signal(signum, defer)
        yield
    finally:
        for signum, handler in previous.items():
            signal.signal(signum, handler)
    if pending is not None:
        interrupt(pending, None)


def group_exists(group):
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return False
    return True


def stop_group(process):
    for signum in (signal.SIGTERM, signal.SIGKILL):
        with suppress(ProcessLookupError):
            os.killpg(process.pid, signum)
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            process.poll()
            if not group_exists(process.pid):
                process.wait()
                return
            time.sleep(0.05)
    raise CleanupUnconfirmed(f"Could not reap build process group {process.pid}")


def run_build(arguments, environment):
    with subprocess.Popen(arguments, cwd=ROOT, env=environment, start_new_session=True) as process:
        try:
            status = process.wait()
        finally:
            if group_exists(process.pid):
                stop_group(process)
        if status:
            raise subprocess.CalledProcessError(status, arguments)


@contextmanager
def work_directory():
    path = Path(tempfile.mkdtemp(prefix="codecallnavigator-install-"))
    preserve = False
    try:
        yield path
    except CleanupUnconfirmed:
        preserve = True
        print(f"Preserved workspace with unconfirmed process cleanup: {path}", file=sys.stderr)
        raise
    finally:
        if not preserve:
            shutil.rmtree(path)


def download(url, destination):
    request = Request(url, headers={"User-Agent": SUITE})
    with urlopen(request, timeout=60) as response, destination.open("wb") as stream:
        shutil.copyfileobj(response, stream)


def download_verified_asset(base, stage, name, checksum):
    download(f"{base}/{name}", stage / name)
    verify_file_checksum(stage / name, checksum)


def latest_release(stage):
    metadata = stage / "release.json"
    download(f"https://api.github.com/repos/{REPOSITORY}/releases/latest", metadata)
    release = json.loads(metadata.read_text())
    if release["draft"] or release["prerelease"]:
        raise RuntimeError("The GitHub latest release must be a published stable release")
    expected = set(ASSET_NAMES) | {"SHA256SUMS"}
    available = {asset["name"] for asset in release["assets"]}
    if not expected.issubset(available):
        raise RuntimeError(f"Release {release['tag_name']} does not contain the complete CodeCallNavigator suite")
    return release


def release_assets(stage, hosts):
    release = latest_release(stage)
    tag = release["tag_name"]
    assets = (*BASE_ASSETS, *(f"{host.package}.zip" for host in hosts))
    base = f"https://github.com/{REPOSITORY}/releases/download/{quote(tag, safe='')}"
    download(f"{base}/SHA256SUMS", stage / "SHA256SUMS")
    checksums = read_checksums(stage)
    for name in assets:
        print(f"Downloading {name} from {tag}…", flush=True)
        download_verified_asset(base, stage, name, checksums[name])
    return release


def archive_path(filename, allowed):
    name = PurePosixPath(filename)
    if not name.parts or name.parts[0] not in allowed:
        raise RuntimeError(f"Unexpected archive root: {filename}")
    if ".." in name.parts or "\\" in filename:
        raise RuntimeError(f"Invalid archive path: {filename}")
    return name


def check_zip_member(item, allowed, names):
    name = archive_path(item.filename, allowed)
    kind = stat.S_IFMT(item.external_attr >> 16)
    if name in names or kind not in {0, stat.S_IFREG, stat.S_IFDIR}:
        raise RuntimeError(f"Duplicate or unsupported archive entry: {item.filename}")
    names.add(name)


def unpack(archive, stage, root, *, app=False):
    with zipfile.ZipFile(archive) as contents:
        allowed = {root, "__MACOSX"} if app else {root}
        names = set()
        for item in contents.infolist():
            check_zip_member(item, allowed, names)
    # ditto preserves executable modes and the signed app's AppleDouble metadata.
    subprocess.run(["/usr/bin/ditto", "-x", "-k", archive, stage], check=True)
    directory = stage / root
    if not directory.is_dir():
        raise RuntimeError(f"Missing package directory in {archive.name}: {root}")
    return directory


def combine_runtime(engine, adapter):
    binary = adapter / "bin" / MCP
    install_cli.check_executable(binary)
    install_cli.validate(engine)
    subprocess.run([binary, "--version"], check=True, stdout=subprocess.DEVNULL)
    shutil.copy2(binary, engine / "bin" / MCP)
    metadata = engine / "MCP"
    metadata.mkdir()
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md", "README.md"):
        shutil.copy2(adapter / name, metadata / name)
    if (adapter / "PROTOCOL.md").is_file():
        shutil.copy2(adapter / "PROTOCOL.md", metadata / "PROTOCOL.md")
    shutil.copytree(adapter / "notices", metadata / "notices")
    (engine / RUNTIME_MARKER).write_text(SUITE + "\n")


def runtime_paths(prefix):
    package = prefix / "share" / install_cli.PACKAGE
    return RuntimePaths(prefix / "bin" / "ccnavigator", package / "bin" / MCP)


def require_owned_runtime(prefix):
    package = prefix / "share" / install_cli.PACKAGE
    install_cli.check_destination(package, prefix / "bin" / "ccnavigator")
    if package.exists():
        marker = package / RUNTIME_MARKER
        if not install_cli.regular_file(marker) or marker.read_text() != SUITE + "\n":
            raise RuntimeError(f"Refusing to overwrite an unrelated runtime: {package}")


def install_runtime(engine, prefix):
    require_owned_runtime(prefix)
    with finish_publication():
        install_cli.install(engine, prefix)
    runtime = runtime_paths(prefix)
    print(f"Installed engine: {runtime.cli}\nInstalled MCP: {runtime.mcp}")


def receipt_path(app):
    return app.with_name(".CodeCallNavigator.suite-install")


def app_identity(app):
    details = app.stat()
    return f"{SUITE}: {details.st_dev}:{details.st_ino}\n"


def require_owned_app(app):
    receipt = receipt_path(app)
    if not install_cli.exists(app) and not install_cli.exists(receipt):
        return
    failure = f"Refusing to overwrite an unrelated desktop app or receipt: {app}"
    if not plain_directory(app):
        raise RuntimeError(failure)
    if not install_cli.regular_file(receipt) or receipt.read_text() != app_identity(app):
        raise RuntimeError(failure)


def verify_app(app):
    with (app / "Contents" / "Info.plist").open("rb") as stream:
        info = plistlib.load(stream)
    if info.get("CFBundleIdentifier") != "dev.codecallnavigator.app":
        raise RuntimeError(f"Unexpected bundle identity in {app.name}")
    version = tuple(map(int, platform.mac_ver()[0].split(".")[:2]))
    minimum = tuple(map(int, info["LSMinimumSystemVersion"].split(".")[:2]))
    if version < minimum:
        raise RuntimeError(f"{app.name} requires macOS {info['LSMinimumSystemVersion']} or newer")
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)


def publish_app(source, destination):
    install_cli.prepare_directory(destination.parent)
    with install_cli.installation_lock(destination.parent):
        replace_app(source, destination)
    print(f"Installed desktop app: {destination}")


def replace_app(source, destination):
    require_owned_app(destination)
    receipt = receipt_path(destination)
    with finish_publication(), install_cli.staging_directory(destination.parent) as stage:
        staged = stage / APP
        subprocess.run(["/usr/bin/ditto", source, staged], check=True)
        verify_app(staged)
        state = stage / "receipt"
        state.write_text(app_identity(staged))
        previous = stage / "previous"
        if destination.exists():
            os.replace(destination, previous)
        try:
            os.replace(staged, destination)
            os.replace(state, receipt)
        except BaseException:
            if destination.exists():
                os.replace(destination, stage / "failed")
            if previous.exists():
                os.replace(previous, destination)
            raise


def launcher(host, package, runtime):
    if host.key == "codex":
        install_cli.check_executable(package / "launch-mcp")
        return (
            ("./launch-mcp", ["@CCNAVIGATOR_MCP@", "@CCNAVIGATOR_CLI@"]),
            ("./launch-mcp", [str(runtime.mcp), str(runtime.cli)]),
        )
    return (
        ("@CCNAVIGATOR_MCP@", ["--engine", "@CCNAVIGATOR_CLI@"]),
        (str(runtime.mcp), ["--engine", str(runtime.cli)]),
    )


def bind_launcher(host, package, runtime):
    config_path = package / host.mcp_config
    config = json.loads(config_path.read_text())
    server = config["mcpServers"]["codecallnavigator"]
    template, (command, args) = launcher(host, package, runtime)
    if (server["command"], server["args"]) != template:
        raise RuntimeError(f"Unexpected MCP launcher in {package.name}")
    server.update(command=command, args=args)
    config_path.write_text(json.dumps(config, indent=2) + "\n")


def prepare_catalog(host, package, release_id, runtime):
    manifest = package / host.manifest
    plugin = json.loads(manifest.read_text())
    # The host uses the version to decide whether to reuse its installed copy.
    version = plugin["version"].split("+", 1)[0]
    plugin["version"] = f"{version}+release.{release_id}"
    manifest.write_text(json.dumps(plugin, indent=2) + "\n")
    bind_launcher(host, package, runtime)

    catalog = json.loads((package / host.catalog).read_text())
    if not any(item["name"] == plugin["name"] for item in catalog["plugins"]):
        raise RuntimeError(f"Catalog does not identify its plugin: {package.name}")
    (package / CATALOG_MARKER).write_text(SUITE + "\n")
    return catalog["name"], f"{plugin['name']}@{catalog['name']}"


def plain_directory(path):
    return path.is_dir() and not path.is_symlink()


def require_owned_catalog(path):
    if not install_cli.exists(path):
        return
    marker = path / CATALOG_MARKER
    failure = f"Refusing to overwrite an unrelated marketplace directory: {path}"
    if not plain_directory(path):
        raise RuntimeError(failure)
    if not install_cli.regular_file(marker) or marker.read_text() != SUITE + "\n":
        raise RuntimeError(failure)


def publish_catalog(source, destination):
    install_cli.prepare_directory(destination.parent)
    require_owned_catalog(destination)
    with finish_publication(), install_cli.staging_directory(destination.parent) as stage:
        staged = stage / "catalog"
        shutil.copytree(source, staged)
        previous = stage / "previous"
        if destination.exists():
            os.replace(destination, previous)
        try:
            os.replace(staged, destination)
        except BaseException:
            if previous.exists():
                os.replace(previous, destination)
            raise


def host_json(executable, *args):
    return json.loads(subprocess.check_output([executable, "plugin", *args], text=True))


def require_catalog_binding(host, executable, name, destination):
    markets = host_json(executable, "marketplace", "list", "--json")
    if host.key == "codex":
        markets = markets["marketplaces"]
    for entry in markets:
        if entry["name"] == name:
            path = entry.get("root") if host.key == "codex" else entry.get("path")
            if not path or Path(path).resolve() != destination:
                raise RuntimeError(f"{host.executable} marketplace {name} is already registered elsewhere")


def require_host(host):
    executable = shutil.which(host.executable)
    if executable:
        return executable
    if host.key == "codex":
        bundled = bundled_codex()
        if bundled:
            return str(bundled)
    raise RuntimeError(f"Install {host.executable} before selecting the {host.key} plugin")


def bundled_codex():
    relative = Path("ChatGPT.app/Contents/Resources/codex-cli/bin/codex")
    for applications in (Path("/Applications"), Path.home() / "Applications"):
        candidate = applications / relative
        if install_cli.regular_file(candidate) and os.access(candidate, os.X_OK):
            return candidate
    return None


def unpack_runtime(stage):
    engine = unpack(stage / BASE_ASSETS[1], stage, install_cli.PACKAGE)
    adapter = unpack(stage / BASE_ASSETS[2], stage, MCP_PACKAGE)
    combine_runtime(engine, adapter)
    return engine


def require_suite_directories(suite, runtime, marketplace):
    for path in (suite, runtime, marketplace):
        if install_cli.exists(path) and not plain_directory(path):
            raise RuntimeError(f"Expected an ordinary suite directory: {path}")


def stage_catalogs(packages, marketplace, release_id, runtime):
    plans = []
    for host, executable, package in packages:
        path = marketplace / host.key
        require_owned_catalog(path)
        name, plugin = prepare_catalog(host, package, release_id, runtime)
        require_catalog_binding(host, executable, name, path)
        plans.append(CatalogInstall(host, executable, package, path, name, plugin))
    return plans


def unpack_catalog(stage, host):
    return unpack(stage / f"{host.package}.zip", stage, host.package)


def release_install(args, stage):
    hosts = [HOSTS[key] for key in (HOSTS if args.agent == "both" else (args.agent,))]
    selected = [(host, require_host(host)) for host in hosts]
    release = release_assets(stage, hosts)
    app = unpack(stage / BASE_ASSETS[0], stage, APP, app=True)
    verify_app(app)
    engine = unpack_runtime(stage)
    packages = [(host, executable, unpack_catalog(stage, host)) for host, executable in selected]

    app_destination = args.applications.expanduser().resolve() / APP
    suite = args.prefix.expanduser().resolve() / "share" / SUITE
    runtime = suite / "runtime"
    marketplace = suite / "marketplaces"
    require_suite_directories(suite, runtime, marketplace)
    suite.mkdir(parents=True, exist_ok=True)
    with install_cli.installation_lock(suite):
        require_owned_app(app_destination)
        require_owned_runtime(runtime)
        catalogs = stage_catalogs(packages, marketplace, release["id"], runtime_paths(runtime))
        install_runtime(engine, runtime)
        publish_app(app, app_destination)
        for catalog in catalogs:
            catalog.install()
    print(f"Installed CodeCallNavigator {release['tag_name']}. Start a new agent session to load the plugin.")


def developer_install(args, stage):
    output = stage / "dist"
    worker = args.worker.expanduser().resolve()
    if not worker.is_file():
        raise RuntimeError(f"Missing prebuilt Rust language analyzer at {worker}. Pass --worker PATH.")
    environment = os.environ | {
        "MSBUILDDISABLENODEREUSE": "1",
        "GRADLE_OPTS": f"{os.environ.get('GRADLE_OPTS', '')} -Dorg.gradle.daemon=false".strip(),
    }
    engine = output / install_cli.PACKAGE
    run_build([sys.executable, "tools/bootstrap.py", "--adapters-only"], environment)
    run_build([sys.executable, "tools/package_blood.py", "--worker", worker, "--output", engine], environment)
    run_build([sys.executable, "tools/package_blood_mcp.py", "--output", output / MCP_PACKAGE], environment)
    combine_runtime(engine, output / MCP_PACKAGE)
    install_runtime(engine, args.prefix.expanduser().resolve())


def select_agent():
    choices = {"1": "codex", "2": "claude-code", "3": "both"}
    print("Which coding agent should receive the plugin?\n  1. Codex\n  2. Claude Code\n  3. Both")
    choice = input("Select 1, 2, or 3: ").strip()
    if choice not in choices:
        raise RuntimeError("Select 1, 2, or 3, or specify --agent")
    return choices[choice]


def default_agent(parser, args):
    if args.mode == "release" and not args.agent:
        if not sys.stdin.isatty():
            parser.error("--agent is required without an interactive terminal")
        args.agent = select_agent()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    release = modes.add_parser("release", help="Install the latest stable GitHub release")
    release.add_argument("--agent", choices=(*HOSTS, "both"), help="Select the plugin hosts")
    release.add_argument("--prefix", type=Path, default=Path.home() / ".local")
    release.add_argument("--applications", type=Path, default=Path.home() / "Applications")
    developer = modes.add_parser("developer", help="Build and install the checkout runtime")
    developer.add_argument("--worker", type=Path, default=ROOT / "target/release/codecallnavigator-rust-analyzer",
                           help="Prebuilt Rust language analyzer for the Blood CLI distribution")
    developer.add_argument("--prefix", type=Path, default=Path.home() / ".local" / "codecallnavigator-dev")
    args = parser.parse_args()
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        parser.error("CodeCallNavigator supports Apple Silicon macOS")
    if sys.version_info < (3, 12):
        parser.error("Python 3.12 or newer is required")
    default_agent(parser, args)
    with work_directory() as stage:
        if args.mode == "developer":
            developer_install(args, stage)
        else:
            release_install(args, stage)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, interrupt)
    signal.signal(signal.SIGINT, interrupt)
    try:
        main()
    except KeyboardInterrupt as error:
        raise SystemExit(f"Installation interrupted: {error}") from None
    except (OSError, RuntimeError, ValueError, KeyError, EOFError,
            subprocess.SubprocessError, zipfile.BadZipFile) as error:
        raise SystemExit(f"Installation failed: {error}. Earlier completed steps are reported above.") from None
