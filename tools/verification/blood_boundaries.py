"""Check the direct product edges of the pinned five-package Blood workspace."""
import hashlib
from pathlib import Path
import re

from verification.blood_views import check_view_source, code_only

BLOOD_VERSION = '0.0.30'
SDK_COMMIT = 'c28f09053cb2fdabfd3bd6ee6aa8222ad3614309'
# SHA-256 of reviewed UTF-8 locks including every transitive content digest,
# FFI grant and test-only edge. Refresh only after reviewing the SDK diff.
PRODUCT_LOCK = '59a17aa3802ff357a0481c0afea9a4cc044129641875af6bb4a44a9fe6b0e9c8'
PROTOTYPE_LOCK = 'bbd54a74f76b2d5a66b31a041dab07837651c2102952c21da47f0ff0c72aa3ef'
DEPENDENCY = {'core': None, 'engine': 'core', 'mcp': None, 'desktop': 'core', 'ui': 'desktop'}


def _tokens(text):
    # Compare complete manifests, keeping quoted names and paths intact. Any new
    # dependency form, test override or FFI grant needs an explicit policy change.
    return re.findall(r'"[^"\n]*"|\w+|\S', text)


def check_workspace_manifest(text):
    members = ', '.join(f'"{name}"' for name in DEPENDENCY)
    expected = f'Workspace {{ toolchain: "{BLOOD_VERSION}" members: [{members}] }}'
    if _tokens(text) != _tokens(expected):
        raise ValueError(f'Expected pinned Blood workspace: {expected}')


def check_sdk_lock(text, *, prototype=False):
    records = re.findall(r'LockedDep\s*\{([^{}]*)\}', text)
    for record in records:
        fields = dict(re.findall(r'(\w+):\s*"([^"]+)"', record))
        if (fields.get('url') != 'https://github.com/anomalyco/blood.git'
                or fields.get('commit') != SDK_COMMIT
                or fields.get('ref', f'refs/tags/v{BLOOD_VERSION}') != f'refs/tags/v{BLOOD_VERSION}'):
            raise ValueError(f'Expected only Anomaly Blood {BLOOD_VERSION} sources')
    expected = PROTOTYPE_LOCK if prototype else PRODUCT_LOCK
    if hashlib.sha256(text.encode()).hexdigest() != expected:
        raise ValueError('Blood lock differs from the reviewed package graph, hashes or grants')


def _package_spec(member):
    name = f'ccn_{member}'
    dependency = DEPENDENCY[member]
    caps = '[.Stdio, .Env, .Process, .Fs]' if member == 'engine' else '[]'
    if member in ('desktop', 'ui'):
        caps = '[.Stdio, .Env, .Fs, .Scheduler]'
    if member == 'mcp':
        caps = '[.Stdio, .Env]'
    fields = f'name: "{name}" entry: "{name}.main" caps: {caps}'
    dep = f'Dep {{ name: "ccn_{dependency}" }}' if dependency else ''
    if member == 'desktop':
        dep += ', Dep { name: "motion", source: .Blood }, Dep { name: "syntax", source: .Blood }'
        fields += ''' ffi: Ffi {
            symbols: ["ccn_proc_spawn", "ccn_proc_io", "ccn_proc_poll", "ccn_proc_capture",
                      "ccn_proc_close", "ccn_proc_pause", "ccn_sql_open", "ccn_sql_close",
            "ccn_sql_run", "ccn_sql_read", "ccn_sql_free"]
            links: [Link { libs: ["ccn_process", "ccn_sqlite", "m"], lib_dirs: ["native"] }]
        }'''
    if member == 'ui':
        fields += ''' ffi: Ffi {
        symbols: ["ccn_system_dark", "ccn_reduced_motion", "ccn_install_titlebar_drag", "ccn_pinch_next", "ccn_double_click_ms", "ccn_graph_attach", "ccn_graph_upload", "ccn_graph_count", "ccn_graph_detach"]
        links: [
            Link {
                target: "macos"
                c_sources: ["appearance.m", "graph_metal.m"]
                c_flags: ["-fobjc-arc"]
                frameworks: ["AppKit", "Metal"]
            }
            Link { target: "linux", c_sources: ["appearance_linux.c", "graph_metal_linux.c"] }
        ]
    }'''
        dep = 'Dep { name: "ccn_desktop", caps: [.Stdio, .Env, .Fs, .Scheduler], allow_ffi: true }'
        dep += ', Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }'
        dep += ', Dep { name: "ui.desktop", source: .Blood, allow_ffi: true }'
        dep += ', Dep { name: "svg", source: .Blood }'
    if member == 'engine':
        fields += ' ffi: Ffi { symbols: ["ccn_zstd_bound", "ccn_zstd_compress", "ccn_file_dir", "ccn_file_real", "ccn_file_status", "ccn_file_open", "ccn_file_source_open", "ccn_file_source_read", "ccn_file_source_stamp", "ccn_file_close", "ccn_file_size", "ccn_file_read", "ccn_file_write", "ccn_file_list", "ccn_file_companion", "ccn_file_ensure", "ccn_sql_open", "ccn_sql_close", "ccn_sql_run", "ccn_sql_read", "ccn_sql_free", "ccn_proc_spawn", "ccn_proc_io", "ccn_proc_poll", "ccn_proc_close", "ccn_proc_cpus", "ccn_proc_pause", "ccn_proc_disconnected", "ccn_proc_interrupt", "ccn_proc_ready", "ccn_proc_output"] links: [Link { libs: ["ccn_zstd", "ccn_sqlite", "ccn_storage", "ccn_process", "m"] lib_dirs: ["native"] }] }'
    if member == 'mcp' and not dependency:
        fields += ''' ffi: Ffi {
            symbols: ["ccn_proc_spawn", "ccn_proc_io", "ccn_proc_poll", "ccn_proc_capture",
                      "ccn_proc_close", "ccn_proc_pause", "ccn_proc_output", "ccn_proc_interrupt",
                      "ccn_proc_ready", "ccn_proc_disconnected"]
            links: [Link { libs: ["ccn_process"], lib_dirs: ["native"] }]
        }'''
        dep = 'Dep { name: "jsonrpc", source: .Blood }'
    if member == 'core' and not dependency:
        dep = 'Dep { name: "regex", source: .Blood }, Dep { name: "yaml", source: .Blood }, Dep { name: "xml", source: .Blood }'
    tests = 'test_deps: [Dep { name: "fuzzy", source: .Blood }]' if member == 'desktop' else ''
    return f'Package {{ {fields} deps: [{dep}] {tests} }}'


def check_manifest(member, text):
    expected = _package_spec(member)
    if _tokens(text) != _tokens(expected):
        raise ValueError(f'{member}/package.blood must match {expected}')


def check_source(member, text):
    # Blood names public definitions by qualified namespace. Test files and
    # string interpolation can reference the same definitions as production.
    if member == 'ui':
        # Allow only these two exact presentation service declarations.
        # Treat its complete declaration as a unit, including its link name.
        text = text.replace('''priv extern service Appearance {
    fn dark() -> u64 = "ccn_system_dark"
    fn reduced() -> u64 = "ccn_reduced_motion"
    fn install_titlebar_drag() = "ccn_install_titlebar_drag"
    fn pinch(mut data: [f32]) -> u64 = "ccn_pinch_next"
    fn double_click_ms() -> u64 = "ccn_double_click_ms"
}''', '', 1)
        text = text.replace('''priv extern service GraphMetal {
    fn attach(host:u64) -> u64 = "ccn_graph_attach"
    fn upload(handle:u64,items:[f32]) -> u64 = "ccn_graph_upload"
    fn count(handle:u64) -> u64 = "ccn_graph_count"
    fn detach(handle:u64) -> u64 = "ccn_graph_detach"
}''', '', 1)
    check_view_source(member, text)
    allowed = {member, DEPENDENCY[member]}
    text = code_only(text)
    if member == 'desktop':
        # The UI's dependency grant allows linking the bridge, never calling
        # it. Bare declarations are public in Blood.
        private_removed = re.sub(r'\bpriv\s+(?:shareable\s+)?extern\s+service\b', '', text)
        if re.search(r'\bextern\s+service\b', private_removed):
            raise ValueError('Desktop foreign services must be private')
    names = set(re.findall(r'\bccn_(\w+)\b', text))
    forbidden = names.intersection(DEPENDENCY) - allowed
    if forbidden:
        raise ValueError(f'{member} cannot reference {sorted(forbidden)}')
    if re.search(r'\binclude(?:_str|_bytes)?\s*!?\s*[(\"<]|#\s*include\b', text):
        raise ValueError(f'{member} cannot include external sources')


def _read(path):
    return path.read_text(encoding='utf-8')


def _source_owner(root, path):
    member = path.relative_to(root).parts[0]
    if member not in DEPENDENCY:
        raise ValueError(f'Blood source outside a workspace member: {path}')
    if path.name in {'package.blood', 'workspace.blood'}:
        raise ValueError(f'Unexpected nested Blood manifest: {path}')
    return member


def _check_source_file(root, path):
    try:
        check_source(_source_owner(root, path), _read(path))
    except ValueError as error:
        raise ValueError(f'{path}: {error}') from error


def _require_local(path):
    if path.is_symlink():
        raise ValueError(f'Symbolic links are forbidden in Blood packages: {path}')


def _local_sources(root):
    _require_local(root)
    for path in root.rglob('*'):
        _require_local(path)
        if path in {root / 'ui/appearance.m', root / 'ui/appearance_linux.c',
                    root / 'ui/graph_metal.m', root / 'ui/graph_metal_linux.c'}:
            continue
        if path.parent == root / 'engine' and path.name in {'codec.c', 'storage.c'}:
            continue
        if path in {root / 'native/process.c', root / 'native/database.c'}:
            for line in _read(path).splitlines():
                if re.match(r'\s*#\s*include\b', line) and not re.fullmatch(
                        r'\s*#\s*include\s*<(?:sys/)?\w+\.h>\s*', line):
                    raise ValueError(f'Only system headers allowed in shared native library: {line}')
            continue
        if path.suffix.lower() in {'.c', '.m', '.mm', '.cpp', '.h', '.metal', '.swift', '.a', '.dylib', '.so'}:
            raise ValueError(f'Unreviewed native binding inside Blood workspace: {path}')
        if path.suffix == '.blood':
            yield path


def check_workspace(root: Path):
    manifests = {root / 'workspace.blood'}
    manifests.update(root / name / 'package.blood' for name in DEPENDENCY)
    for path in _local_sources(root):
        if path not in manifests:
            _check_source_file(root, path)
    check_workspace_manifest(_read(root / 'workspace.blood'))
    for member in DEPENDENCY:
        check_manifest(member, _read(root / member / 'package.blood'))
    check_sdk_lock(_read(root / 'package.lock'))
    # Staged commands have deliberately smaller lock files. Only inspect the
    # two independent UI prototypes from a source checkout.
    source = Path(__file__).resolve().parents[2]
    experiments = source / 'experiments/blood'
    if root.resolve() == source / 'blood' and experiments.is_dir():
        for prototype in ('canvas-desktop', 'graph-client'):
            lock = experiments / prototype / 'package.lock'
            _require_local(lock)
            check_sdk_lock(_read(lock), prototype=True)
