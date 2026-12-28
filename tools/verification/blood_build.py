"""Isolated paired builds. Keep test-only I/O grants outside the application workspace."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

from verification.blood_boundaries import check_workspace
from verification.blood_native import stage_native
from verification.blood_sqlite import stage_sqlite
from verification.blood_storage import stage_storage
from verification.inventory import BLOOD_PACKAGES
from verification.runner import Step


ROOT = Path(__file__).resolve().parents[2]
WORKSPACE = ROOT / 'blood'


def compilation_steps(context, rows):
    components = {row['component'] for row in rows if row['category'] == 'integration'}
    members = [name for name in BLOOD_PACKAGES if 'blood-' + name in components]
    if not members:
        return []
    modes = ['cold', 'warm']
    if 'core' in members:
        modes.insert(0, 'reference')
    return [build_step(context, mode, members) for mode in modes]


def build_step(context, mode, members):
    name = 'compile-reference' if mode == 'reference' else 'compile-blood-' + mode
    command = [sys.executable, '-m', 'verification.blood_build', mode, *members]
    return Step(name, command, context.selection.timeout, context.environment())


def packages(path):
    with path.open('rb') as handle:
        rows = tomllib.load(handle)['package']
    return {(r['name'], r['version'], r.get('source'), r.get('checksum')) for r in rows}


def build_reference():
    # Resolve just the real core without fetching desktop-only path dependencies.
    # Cargo prunes the workspace lock. Reject any newly resolved package or checksum.
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        crate = Path('crates/codecallnavigator-core')
        shutil.copytree(ROOT / crate, root / crate)
        shutil.copytree(ROOT / 'docs', root / 'docs')
        lock = root / crate / 'Cargo.lock'
        shutil.copyfile(ROOT / 'Cargo.lock', lock)
        subprocess.run(['cargo', 'tree', '--offline', '--depth', '0'], cwd=root / crate, check=True)
        if not packages(lock) <= packages(ROOT / 'Cargo.lock'):
            raise RuntimeError('Reference dependencies differ from the workspace lock')
        subprocess.run(['cargo', 'build', '--release', '--frozen', '--example', 'incident'], cwd=root / crate, check=True)


def stage_engine(engine):
    # The pinned arm64 Blood linker targets macOS 15, independent of host SDK.
    # This process builds only the disposable verification workspace.
    if sys.platform == "darwin":
        os.environ["MACOSX_DEPLOYMENT_TARGET"] = "15.0"
    stage_native(engine)
    stage_sqlite(engine)
    stage_storage(engine)
    native = engine.resolve() / "native"
    with tempfile.TemporaryDirectory(dir=native) as work:
        obj = Path(work) / "process.o"
        subprocess.run(["cc", "-O2", "-fPIC", "-c", engine / "process.c", "-o", obj], check=True)
        subprocess.run(["ar", "rcs", native / "libccn_process.a", obj], check=True)


def stage_probe_engine(workspace):
    shutil.copytree(WORKSPACE / 'engine', workspace / 'engine')
    stage_engine(workspace / 'engine')


def probe_workspace(build):
    workspace = build / 'probe-workspace'
    package = workspace / 'differential'
    stage_probe_engine(workspace)
    package.mkdir(parents=True)
    shutil.copytree(WORKSPACE / 'core', workspace / 'core')
    shutil.copyfile(WORKSPACE / 'package.lock', workspace / 'package.lock')
    shutil.copyfile(ROOT / 'tools/verification/incident.blood', package / 'main.blood')
    for source in sorted((ROOT / 'tools/verification/probes').glob('*.blood')):
        shutil.copyfile(source, package / source.name)
    (workspace / 'workspace.blood').write_text(
        'Workspace { toolchain: "0.0.25", members: ["core", "engine", "differential"] }\n')
    (package / 'package.blood').write_text(
        'Package { name: "differential", entry: "differential.main", caps: [.Stdio, .Env, .Process], '
        'deps: [Dep { name: "ccn_core" }, Dep { name: "ccn_engine", allow_ffi: true }] }\n')
    return workspace


def blood_environment(cache):
    # Isolate compiler stores and verdicts while retaining frozen package inputs.
    env = dict(os.environ, XDG_CACHE_HOME=str(cache), BLOOD_DB=str(cache / 'store'),
               BLOOD_NO_VERDICT_CACHE='1')
    env.setdefault('BLOOD_PKG_CACHE', str(Path.home() / '.cache/blood/v1/pkgs'))
    env.pop('BLOOD_DAEMON', None)
    return env


def build_entry(workspace, entry, binary, cache):
    env = blood_environment(cache)
    subprocess.run(['blood', 'build', entry, '--frozen', '-o', binary],
                   cwd=workspace, env=env, check=True)


def compile_blood(build, mode, members):
    check_workspace(WORKSPACE)
    scratch = Path(os.environ['TMPDIR'])
    output = build / mode
    output.mkdir(parents=True)
    workspace = scratch / 'probe-workspace'
    probe = 'core' in members or 'engine' in members
    if mode == 'cold' and probe:
        probe_workspace(scratch)
    for member in members:
        build_entry(workspace if member == 'engine' else WORKSPACE, f'ccn_{member}.main', output / member, scratch / 'stores' / member)
    if probe:
        build_entry(workspace, 'differential.main', output / 'probe', scratch / 'stores/probe')


if __name__ == '__main__':
    if sys.argv[1] == 'reference':
        build_reference()
    else:
        compile_blood(Path(os.environ['CARGO_TARGET_DIR']), sys.argv[1], sys.argv[2:])
