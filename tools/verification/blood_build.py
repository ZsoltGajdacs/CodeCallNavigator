"""Isolated paired builds. Keep test-only I/O grants outside the application workspace."""
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

from verification.blood_boundaries import BLOOD_VERSION, check_workspace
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
    native = [build_step(context, 'controls', [])] if 'native-ui' in components else []
    if any(row['category'] == 'performance' and row['file'] == 'src/ui_tests/canvas_gpu_performance.rs'
           for row in rows):
        native.append(build_step(context, 'graph', []))
    if not members:
        return native
    # Desktop integration compares the real CLI and the saved-query probe.
    # A UI-only build just links desktop, without invoking any CLI.
    if context.selection.blood_only:
        steps = [build_step(context, mode, members) for mode in ('cold', 'warm')]
        if 'mcp' in members:
            steps.append(mcp_package_step(context))
        return steps
    if 'desktop' in members and 'engine' not in members:
        members.append('engine')
    modes = ['cold', 'warm']
    if 'core' in members:
        modes.insert(0, 'reference')
    elif 'desktop' in members:
        modes.insert(0, 'projection-reference')
    steps = [build_step(context, mode, members) for mode in modes] + native
    if 'engine' in members or 'mcp' in members:
        env = context.environment()
        command = [sys.executable, str(ROOT / 'tools/package_blood.py'),
                   '--output', str(context.build / 'blood-cli'),
                   '--worker', env['CODECALLNAVIGATOR_TEST_RUST_WORKER'],
                   '--keep-binary', str(context.build / 'packaged/engine')]
        steps.append(Step('compile-blood-package', command, context.selection.timeout, env))
    if 'mcp' in members:
        steps.append(mcp_package_step(context))
    # The full suite already builds the CLI. Blood-only runs must still work
    # without Rune or any other desktop dependency in the checkout.
    if ('engine' in members or 'mcp' in members) and not any('cli' in row['requirements'] for row in rows):
        steps.append(Step('compile-engine-reference',
                          [sys.executable, '-m', 'verification.blood_build', 'engine-reference',
                           context.selection.profile], context.selection.timeout, context.environment()))
    return steps


def mcp_package_step(context):
    command = [sys.executable, str(ROOT / 'tools/package_blood_mcp.py'),
               '--output', str(context.build / 'blood-mcp'),
               '--keep-binary', str(context.build / 'packaged/mcp')]
    return Step('compile-blood-mcp-package', command, context.selection.timeout, context.environment())


def build_step(context, mode, members):
    name = 'compile-reference' if mode == 'reference' else 'compile-blood-' + mode
    command = [sys.executable, '-m', 'verification.blood_build', mode, *members]
    return Step(name, command, context.selection.timeout, context.environment())


def packages(path):
    with path.open('rb') as handle:
        rows = tomllib.load(handle)['package']
    return {(r['name'], r['version'], r.get('source'), r.get('checksum')) for r in rows}


def stage_projection_reference(crate):
    # Compile the actual Rust desktop algorithms against the isolated core
    # without resolving the native application's window/renderer dependencies.
    examples = crate / 'examples'
    shutil.copyfile(ROOT / 'tools/verification/desktop_projection_reference.rs',
                    examples / 'desktop_projection_reference.rs')
    source = examples / 'desktop'
    source.mkdir()
    for name in ('projection.rs', 'source_path.rs'):
        shutil.copyfile(ROOT / 'src' / name, source / name)
    shutil.copytree(ROOT / 'src/projection', source / 'projection')


def build_reference(engine_profile=None, *, projection=False, incident=True):
    # Resolve the reference crate without fetching desktop-only path dependencies.
    # Cargo prunes the workspace lock. Reject any newly resolved package or checksum.
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        crate = Path('crates/codecallnavigator-core')
        shutil.copytree(ROOT / crate, root / crate)
        shutil.copytree(ROOT / 'docs', root / 'docs')
        if projection:
            stage_projection_reference(root / crate)
        if engine_profile:
            crate = Path('crates/codecallnavigator-engine')
            shutil.copytree(ROOT / crate, root / crate)
            shutil.copyfile(ROOT / 'analyzers.lock.json', root / 'analyzers.lock.json')
        lock = root / crate / 'Cargo.lock'

        shutil.copyfile(ROOT / 'Cargo.lock', lock)
        subprocess.run(['cargo', 'tree', '--offline', '--depth', '0'], cwd=root / crate, check=True)
        if not packages(lock) <= packages(ROOT / 'Cargo.lock'):
            raise RuntimeError('Reference dependencies differ from the workspace lock')
        args = ['--bin', 'codecallnavigator-engine'] if engine_profile else []
        if not engine_profile and incident:
            args.extend(['--example', 'incident'])
        if projection:
            args.extend(['--example', 'desktop_projection_reference'])
        if engine_profile != 'debug':
            args.append('--release')
        subprocess.run(['cargo', 'build', '--frozen', *args], cwd=root / crate, check=True)


def inference_implementation():
    """Invalidate stored decisions when the matcher or its evidence contract changes."""
    digest = hashlib.sha256(b'ccn-blood-boundary-v2')
    for source in sorted((WORKSPACE / 'core').glob('*.blood')):
        if source.stem.endswith('_tests'):
            continue
        if source.stem.startswith(('boundary', 'cache', 'compose', 'runtime_', 'model')):
            digest.update(source.name.encode() + b'\0')
            digest.update(hashlib.sha256(source.read_bytes()).digest())
    return digest.hexdigest()


def stage_build_identity(engine, *, standalone=False):
    """Freeze the engine identity without embedding local paths in a distribution."""
    crate = ROOT / 'crates/codecallnavigator-engine/Cargo.toml'
    version = tomllib.loads(crate.read_text())['package']['version']
    pins = [ROOT / 'analyzers.lock.json', ROOT / 'tools/gradle-metadata.gradle',
            ROOT / 'tools/maven-metadata/build/libs/codecallnavigator-maven-metadata.jar']
    for folder in ('tools/java-bytecode/build/install/codecallnavigator-bytecode/lib',
                   'tools/typescript', 'vendor/callatlas/src/CallAtlas.Cli/bin/Release/net11.0'):
        pins.extend(sorted((ROOT / folder).rglob('*')))
    lines = ['namespace ccn_engine', '', 'priv fn engine_version() -> str { ' +
             json.dumps(os.environ.get('CODECALLNAVIGATOR_RELEASE_VERSION', version)).replace('$', '$$') + ' }',
             f'priv fn inference_implementation() -> str {{ "{inference_implementation()}" }}',
             'priv fn engine_build() -> AnalyzerBuild {', '    let pins = Map.new<str, str>()']
    if standalone:
        pins = [ROOT / 'analyzers.lock.json', WORKSPACE / 'package.lock']
    for path in pins:
        if path.is_file() and not path.is_symlink():
            name = json.dumps(str(path.relative_to(ROOT))).replace('$', '$$')
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            lines.append(f'    pins.insert({name}, "{digest}")')
    # Cargo hardlinks executables into deps/. Keep the engine's single-link
    # storage invariant, even when running against a development checkout.
    candidate = os.environ.get('CODECALLNAVIGATOR_TEST_RUST_WORKER')
    source = Path(candidate) if candidate else ROOT / 'target/release/codecallnavigator-rust-analyzer'
    default_worker = '.None'
    if not standalone and source.is_file() and not source.is_symlink():
        worker = engine.parent / source.name
        shutil.copy2(source, worker)
        with worker.open('rb') as binary:
            digest = hashlib.file_digest(binary, 'sha256').hexdigest()
        name = json.dumps(str(worker.resolve())).replace('$', '$$')
        lines.append(f'    pins.insert({name}, "{digest}")')
        default_worker = f'.Some({name})'
    root = json.dumps('' if standalone else str(ROOT), ensure_ascii=False).replace('$', '$$')
    lines.extend([f'    AnalyzerBuild {{ repository: {root}, worker: {default_worker}, standalone: {str(standalone).lower()}, checksums: pins }}', '}', ''])
    (engine / 'build_identity.blood').write_text('\n'.join(lines))


def cached_archive(member, name, compile_archive, inputs, *, optimize=True):
    """Reuse complete archives across disposable workspaces and publish atomically."""
    digest = hashlib.sha256(subprocess.check_output(['cc', '--version']))
    digest.update(str(optimize).encode())
    for source in [Path(__file__), *inputs]:
        digest.update(hashlib.sha256(source.read_bytes()).digest())
    filename = f'libccn_{name}.a'
    destination = member / 'native' / filename
    destination.parent.mkdir(exist_ok=True)
    cache = ROOT / 'target/blood/native' / digest.hexdigest()
    archive = cache / filename
    if archive.is_file():
        shutil.copyfile(archive, destination)
        return
    compile_archive(member)
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=cache) as temporary:
        candidate = Path(temporary) / filename
        shutil.copyfile(destination, candidate)
        candidate.replace(archive)


def stage_database(member, optimize=True):
    sources = [Path(__file__).with_name('blood_sqlite.py'), WORKSPACE / 'native/database.c']
    cached_archive(member, 'sqlite', lambda path: stage_sqlite(path, optimize=optimize),
                   sources, optimize=optimize)


def stage_engine(engine, *, standalone=False):
    # The pinned arm64 Blood linker targets macOS 15, independent of host SDK.
    # This process builds only the disposable verification workspace.
    if sys.platform == "darwin":
        os.environ["MACOSX_DEPLOYMENT_TARGET"] = "15.0"
    stage_build_identity(engine, standalone=standalone)
    cached_archive(engine, 'zstd', stage_native, [Path(__file__).with_name('blood_native.py'), engine / 'codec.c'])
    stage_database(engine)
    schemas = [ROOT / 'docs' / name for name in ('graph.manifest.schema.json', 'graph.schema.json', 'graph-bundle.md')]
    cached_archive(engine, 'storage', stage_storage,
                   [Path(__file__).with_name('blood_storage.py'), engine / 'storage.c', *schemas])
    stage_process(engine)


def stage_process(member: Path):
    cached_archive(member, 'process', compile_process, [WORKSPACE / 'native/process.c'])


def compile_process(member: Path):
    native = member.resolve() / "native"
    native.mkdir(exist_ok=True)
    env = os.environ.copy()
    if sys.platform == "darwin":
        env["MACOSX_DEPLOYMENT_TARGET"] = "15.0"
    with tempfile.TemporaryDirectory(dir=native) as work:
        obj = Path(work) / "process.o"
        subprocess.run(["cc", "-O2", "-fPIC", "-c", WORKSPACE / "native/process.c", "-o", obj],
                       env=env, check=True)
        subprocess.run(["ar", "rcs", native / "libccn_process.a", obj], check=True)


def headless_lock(workspace: Path):
    # Blood checks all locked FFI grants even for a workspace containing
    # only a single headless root. Copy the original records verbatim, never
    # granting toolkit privileges to satisfy an unrelated build.
    lock = (WORKSPACE / 'package.lock').read_text()
    required = {'fuzzy', 'jsonrpc', 'motion', 'regex', 'syntax', 'xml', 'yaml'}
    blocks = re.findall(r'(?ms)^    LockedDep \{\n.*?^    \}\n', lock)
    records = []
    for block in blocks:
        name = re.search(r'^      name: "([^"]+)"$', block, re.M)
        if name and name[1] in required:
            required.remove(name[1])
            records.append(block)
    if required:
        raise ValueError(f'Missing headless Blood lock records: {sorted(required)}')
    (workspace / 'package.lock').write_text('Lock {\n  deps: [\n' + ''.join(records) + '  ]\n}\n')


def stage_mcp(workspace: Path):
    """Keep MCP's build independent of the engine, its sources and its archives."""
    shutil.copytree(WORKSPACE / 'mcp', workspace / 'mcp', ignore=shutil.ignore_patterns('native'))
    headless_lock(workspace)
    (workspace / 'workspace.blood').write_text(
        f'Workspace {{ toolchain: "{BLOOD_VERSION}", members: ["mcp"] }}\n')
    stage_process(workspace / 'mcp')


def stage_desktop(workspace: Path, *, optimize=True):
    """Stage the desktop library and its UI consumer with shared archives."""
    for member in ('core', 'desktop', 'ui'):
        shutil.copytree(WORKSPACE / member, workspace / member, ignore=shutil.ignore_patterns('native'))
    shutil.copyfile(WORKSPACE / 'package.lock', workspace / 'package.lock')
    (workspace / 'workspace.blood').write_text(
        f'Workspace {{ toolchain: "{BLOOD_VERSION}", members: ["core", "desktop", "ui"] }}\n')
    stage_process(workspace / 'desktop')
    stage_database(workspace / 'desktop', optimize=optimize)


def stage_graph_fixture(workspace, *, executable=False):
    shutil.copyfile(ROOT / 'tools/verification/desktop_graph_fixture.blood', workspace / 'desktop/graph_fixture.blood')
    directory = ROOT / 'tools/verification'
    shutil.copyfile(directory / 'desktop_graph_boundary.blood', workspace / 'desktop/graph_boundary.blood')
    for part in ('edges', 'swap'):
        shutil.copyfile(directory / f'ui_graph_{part}_probe.blood', workspace / f'ui/graph_{part}_probe.blood')
    probe = directory / 'ui_graph_probe.blood'
    shutil.copyfile(probe, workspace / 'ui/graph_probe.blood')
    if executable:
        (workspace / 'ui/main.blood').write_text('namespace ccn_ui\n\n'
            'pub fn main() -> u8 needs { std.sys.Stdio,std.sys.Env } { provide { ui.WindowHost,GraphMetal } { graph_probe() } }\n')


def stage_desktop_command(source: Path, workspace: Path):
    # Blood 0.0.30 requires a main with services to be a root. As for the
    # engine command, reuse the exact library sources and native archives.
    shutil.copytree(source, workspace, ignore=shutil.ignore_patterns('ui'))
    headless_lock(workspace)
    (workspace / 'workspace.blood').write_text(
        f'Workspace {{ toolchain: "{BLOOD_VERSION}", members: ["core", "desktop"] }}\n')


def stage_consumer(desktop: Path, consumer: Path, entry: str):
    # Model a standalone headless consumer. No production UI sources,
    # toolkit, platform grants or callbacks are needed for this contract.
    shutil.copytree(desktop, consumer, ignore=shutil.ignore_patterns('ui'))
    headless_lock(consumer)
    (consumer / 'ui').mkdir()
    (consumer / 'ui/package.blood').write_text("""Package {
    name: "ccn_ui"
    entry: "ccn_ui.main"
    caps: [.Stdio, .Env, .Fs, .Scheduler]
    deps: [Dep { name: "ccn_desktop", caps: [.Stdio, .Env, .Fs, .Scheduler], allow_ffi: true }]
}
""")
    shutil.copyfile(ROOT / 'tools/verification' / entry, consumer / 'ui/main.blood')


def stage_desktop_probe(source: Path, workspace: Path):
    # The probe exercises package-private operations. Keep its process entry
    # out of both production binaries.
    stage_desktop_command(source, workspace)
    desktop = workspace / 'desktop'
    for probe in ('desktop_probe.blood', 'desktop_jobs_probe.blood', 'desktop_browse_probe.blood', 'desktop_fuzzy_probe.blood',
                  'desktop_lookup_probe.blood', 'desktop_flow_probe.blood', 'desktop_compare_probe.blood',
                  'desktop_snapshot_probe.blood', 'desktop_pair_probe.blood', 'desktop_pan_probe.blood', 'desktop_session_probe.blood',
                  'desktop_workflow_probe.blood', 'desktop_observe_probe.blood', 'desktop_projection_probe.blood'):
        shutil.copyfile(ROOT / 'tools/verification' / probe, desktop / probe)
    manifest = desktop / 'package.blood'
    # Only the benchmark executable imports the test-only fuzzy matcher.
    manifest.write_text(manifest.read_text().replace(']\n    test_deps: [Dep { name: "fuzzy"', ', Dep { name: "fuzzy"'))
    lock = workspace / 'package.lock'
    lock.write_text(lock.read_text().replace('path: "pkg/fuzzy"\n      test_only: true', 'path: "pkg/fuzzy"'))
    main = desktop / 'main.blood'
    entry = """provide { Processes, SessionDb, std.tasks.PoolTasks } {
        match std.sys.Env.arg(0) {
            .Some("browse") => browse_probe(),
            .Some("lookup") => lookup_probe(),
            .Some("flow") => flow_probe(),
            .Some("compare") => compare_probe(),
            .Some("snapshots") => snapshot_probe(),
            .Some("pair") => pair_probe(),
            .Some("pan") => pan_probe(),
            .Some("fuzzy") => fuzzy_probe(),
            .Some("jobs") => jobs_probe(),
            .Some("workspace") => workspace_probe(),
            .Some("workflow") => workflow_probe(),
            .Some("observe") => observe_probe(),
            .Some("projection") => projection_probe(),
            _ => desktop_probe(),
        }
    }"""
    production = 'provide { Processes, SessionDb } { desktop_main() }'
    if main.read_text().count(production) != 1:
        raise ValueError('Expected the headless desktop entry point')
    main.write_text(main.read_text().replace(production, entry))


def stage_probe_engine(workspace):
    shutil.copytree(WORKSPACE / 'engine', workspace / 'engine')
    shutil.copyfile(ROOT / 'tools/verification/rust_locked_probe.blood', workspace / 'engine/rust_locked_probe.blood')
    shutil.copyfile(ROOT / 'tools/verification/java_build_probe.blood', workspace / 'engine/java_build_probe.blood')
    shutil.copyfile(ROOT / 'tools/verification/ts_session_probe.blood', workspace / 'engine/ts_session_probe.blood')
    stage_engine(workspace / 'engine')


def probe_workspace(build):
    workspace = build / 'probe-workspace'
    package = workspace / 'differential'
    stage_probe_engine(workspace)
    package.mkdir(parents=True)
    shutil.copytree(WORKSPACE / 'core', workspace / 'core')
    headless_lock(workspace)
    shutil.copyfile(ROOT / 'tools/verification/incident.blood', package / 'main.blood')
    for source in sorted((ROOT / 'tools/verification/probes').glob('*.blood')):
        shutil.copyfile(source, package / source.name)
    (workspace / 'workspace.blood').write_text(
        f'Workspace {{ toolchain: "{BLOOD_VERSION}", members: ["core", "engine", "differential"] }}\n')
    (package / 'package.blood').write_text(
        'Package { name: "differential", entry: "differential.main", caps: [.Stdio, .Env, .Process, .Fs], '
        'deps: [Dep { name: "ccn_core" }, Dep { name: "ccn_engine", caps: [.Stdio, .Env, .Process, .Fs], allow_ffi: true }] }\n')
    return workspace


def pinned_environment():
    # Version checks and builds must use the same workspace pin and bundled std.
    env = os.environ.copy()
    env.pop('BLOOD_TOOLCHAIN', None)
    env.pop('BLOOD_STD_STORE', None)
    return env


def compiler_cache(key: str) -> Path:
    # Blood rejects stores inside Git checkouts. Staging directories are temporary,
    # so identify each logical workspace by checkout, toolchain and build purpose.
    checkout = hashlib.sha256(os.fsencode(ROOT)).hexdigest()[:16]
    return Path.home() / '.cache/codecallnavigator/blood' / checkout / BLOOD_VERSION / key


def blood_environment(cache):
    env = pinned_environment()
    env.update(XDG_CACHE_HOME=str(cache), BLOOD_DB=str(cache / 'store'),
               BLOOD_NO_VERDICT_CACHE='1')
    env.setdefault('BLOOD_PKG_CACHE', str(Path.home() / '.cache/blood/v1/pkgs'))
    return env


def build_entry(workspace, entry, binary, cache, *, profile=None):
    command = ['blood', 'build', entry, '--frozen', '-o', binary]
    if profile is not None:
        command.append('--' + profile)
    subprocess.run(command, cwd=workspace, env=blood_environment(cache), check=True)


def compile_blood(build, mode, members):
    check_workspace(WORKSPACE)
    scratch = Path(os.environ['TMPDIR'])
    output = build / mode
    output.mkdir(parents=True)
    workspace = scratch / 'probe-workspace'
    engine = scratch / 'engine-workspace'
    mcp = scratch / 'mcp-workspace'
    desktop = scratch / 'desktop-workspace'
    command = scratch / 'desktop-command'
    if mode == 'cold' and ('desktop' in members or 'ui' in members):
        stage_desktop(desktop)
        if 'ui' in members:
            stage_consumer(desktop, scratch / 'contract-workspace', 'ui_contract.blood')
        if 'desktop' in members:
            stage_desktop_command(desktop, command)
            consumer = scratch / 'desktop-consumer-workspace'
            stage_consumer(desktop, consumer, 'desktop_consumer.blood')
            build_entry(consumer, 'ccn_ui.main', output / 'desktop-consumer', compiler_cache('desktop-consumer'))
            probe_root = scratch / 'desktop-probe-workspace'
            stage_desktop_probe(desktop, probe_root)
            build_entry(probe_root, 'ccn_desktop.main', output / 'desktop-probe', compiler_cache('desktop-probe'))
    if mode == 'cold' and 'mcp' in members:
        stage_mcp(mcp)
    probe = 'core' in members or 'engine' in members
    if mode == 'cold' and probe:
        probe_workspace(scratch)
        if 'engine' in members:
            # A main with services must be a root. The probe
            # imports the engine, so build its CLI from the same staged inputs
            # without the differential package. Reuse the native archives.
            shutil.copytree(workspace, engine, ignore=shutil.ignore_patterns('differential', 'codecallnavigator-rust-analyzer', 'rust_locked_probe.blood', 'java_build_probe.blood', 'ts_session_probe.blood'))
            (engine / 'workspace.blood').write_text(
                f'Workspace {{ toolchain: "{BLOOD_VERSION}", members: ["core", "engine"] }}\n')
    if 'ui' in members:
        build_entry(scratch / 'contract-workspace', 'ccn_ui.main', output / 'ui-contract', compiler_cache('contract'))
    staged = {'engine': engine, 'mcp': mcp, 'desktop': command, 'ui': desktop}
    for member in members:
        build_entry(staged.get(member, WORKSPACE), f'ccn_{member}.main', output / member, compiler_cache(member))
    if probe:
        build_entry(workspace, 'differential.main', output / 'probe', compiler_cache('probe'))


if __name__ == '__main__':
    if sys.argv[1] in ('graph', 'controls'):
        check_workspace(WORKSPACE)
    if sys.argv[1] == 'graph':
        scratch = Path(os.environ['TMPDIR'])
        workspace = scratch / 'graph-workspace'
        stage_desktop(workspace)
        stage_graph_fixture(workspace, executable=True)
        build_entry(workspace, 'ccn_ui.main', Path(os.environ['CARGO_TARGET_DIR']) / 'ui-graph',
                    compiler_cache('graph'))
    elif sys.argv[1] == 'controls':
        scratch = Path(os.environ['TMPDIR'])
        workspace = scratch / 'control-workspace'
        stage_desktop(workspace)
        shutil.copyfile(ROOT / 'tools/verification/ui_controls.blood', workspace / 'ui/main.blood')
        shutil.copyfile(ROOT / 'tools/verification/ui_shell_probe.blood', workspace / 'ui/shell_probe.blood')
        shutil.copyfile(ROOT / 'tools/verification/ui_access.m', workspace / 'ui/ui_access.m')
        manifest = workspace / 'ui/package.blood'
        manifest.write_text(manifest.read_text().replace(
            '"ccn_system_dark"', '"ccn_system_dark", "ccn_probe_appearance", "ccn_probe_controls", "ccn_probe_shell", "ccn_probe_dialog"'
        ).replace('"appearance.m"', '"appearance.m", "ui_access.m"'))
        from blood_controls_desktop_acceptance import NATIVE_SOURCES, retain
        for name in NATIVE_SOURCES:
            package = name.split('_', 1)[0]
            shutil.copyfile(ROOT / 'tools/verification' / name, workspace / package / name)
        probe = Path(os.environ['CARGO_TARGET_DIR']) / 'ui-controls'
        probe.parent.mkdir(parents=True, exist_ok=True)
        build_entry(workspace, 'ccn_ui.main', probe, compiler_cache('controls'))
        retain(probe)
    elif sys.argv[1] == 'engine-reference':
        build_reference(sys.argv[2])
    elif sys.argv[1] == 'reference':
        build_reference(projection='desktop' in sys.argv[2:])
    elif sys.argv[1] == 'projection-reference':
        build_reference(projection=True, incident=False)
    else:
        compile_blood(Path(os.environ['CARGO_TARGET_DIR']), sys.argv[1], sys.argv[2:])
