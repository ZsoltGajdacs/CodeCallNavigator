"""Protect the Blood package graph, including test-only and native source edges."""
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
from verification.blood_boundaries import check_manifest, check_sdk_lock, check_source, check_workspace_manifest


def manifest(member, dependency='', extra=''):
    dep = f'Dep {{ name: "ccn_{dependency}" }}' if dependency else ''
    native = 'ffi: Ffi { symbols: ["ccn_zstd_bound", "ccn_zstd_compress", "ccn_file_dir", "ccn_file_real", "ccn_file_status", "ccn_file_open", "ccn_file_source_open", "ccn_file_source_read", "ccn_file_source_stamp", "ccn_file_close", "ccn_file_size", "ccn_file_read", "ccn_file_write", "ccn_file_list", "ccn_file_companion", "ccn_file_ensure", "ccn_sql_open", "ccn_sql_close", "ccn_sql_run", "ccn_sql_read", "ccn_sql_free", "ccn_proc_spawn", "ccn_proc_io", "ccn_proc_poll", "ccn_proc_close", "ccn_proc_cpus", "ccn_proc_pause", "ccn_proc_disconnected", "ccn_proc_interrupt", "ccn_proc_ready", "ccn_proc_output"] links: [Link { libs: ["ccn_zstd", "ccn_sqlite", "ccn_storage", "ccn_process", "m"] lib_dirs: ["native"] }] }' if member == 'engine' else ''
    if member == 'desktop':
        extra = 'test_deps: [Dep { name: "fuzzy", source: .Blood }] ' + extra
        dep += ', Dep { name: "motion", source: .Blood }, Dep { name: "syntax", source: .Blood }'
        native = '''ffi: Ffi {
            symbols: ["ccn_proc_spawn", "ccn_proc_io", "ccn_proc_poll", "ccn_proc_capture",
                      "ccn_proc_close", "ccn_proc_pause", "ccn_sql_open", "ccn_sql_close",
            "ccn_sql_run", "ccn_sql_read", "ccn_sql_free"]
            links: [Link { libs: ["ccn_process", "ccn_sqlite", "m"], lib_dirs: ["native"] }]
        }'''
    if member == 'ui':
        native = '''ffi: Ffi {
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
        dep = f'Dep {{ name: "ccn_{dependency}", caps: [.Stdio, .Env, .Fs, .Scheduler], allow_ffi: true }}'
        dep += ', Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }'
        dep += ', Dep { name: "ui.desktop", source: .Blood, allow_ffi: true }'
        dep += ', Dep { name: "svg", source: .Blood }'
    if member == 'mcp':
        native = '''ffi: Ffi {
            symbols: ["ccn_proc_spawn", "ccn_proc_io", "ccn_proc_poll", "ccn_proc_capture",
                      "ccn_proc_close", "ccn_proc_pause", "ccn_proc_output", "ccn_proc_interrupt",
                      "ccn_proc_ready", "ccn_proc_disconnected"]
            links: [Link { libs: ["ccn_process"], lib_dirs: ["native"] }]
        }'''
        if not dependency:
            dep = 'Dep { name: "jsonrpc", source: .Blood }'
    if member == 'core' and not dependency:
        dep = 'Dep { name: "regex", source: .Blood }, Dep { name: "yaml", source: .Blood }, Dep { name: "xml", source: .Blood }'
    caps = '[.Stdio, .Env, .Process, .Fs]' if member == 'engine' else '[]'
    if member in ('desktop', 'ui'):
        caps = '[.Stdio, .Env, .Fs, .Scheduler]'
    if member == 'mcp':
        caps = '[.Stdio, .Env]'
    return f'''Package {{
        name: "ccn_{member}"
        entry: "ccn_{member}.main"
        caps: {caps}
        {native}
        deps: [{dep}]
        {extra}
    }}'''


class BloodBoundary(unittest.TestCase):
    def test_only_direct_product_dependencies_are_accepted(self):
        for member, dependency in [('core', ''), ('engine', 'core'), ('desktop', 'core'),
                                    ('mcp', ''), ('ui', 'desktop')]:
            with self.subTest(member=member):
                check_manifest(member, manifest(member, dependency))

        ui = manifest('ui', 'desktop')
        for change in (ui.replace('blood_ui_live_relayout_cb', '*'), ui.replace('ccn_system_dark', '*'),
                       ui.replace('ccn_install_titlebar_drag', 'ccn_titlebar_inset'),
                       ui.replace('target: "macos"', 'target: "linux"'),
                       ui.replace('target: "linux", ', ''),
                       ui.replace('links: [', 'links: [Link { libs: ["ccn_engine"] } '),
                       ui.replace('"appearance.m"', '"../engine/storage.c"'),
                       ui.replace('"Metal"', '"Metal", "CoreData"'),
                       ui.replace('"svg"', '"http"'), ui.replace('ccn_desktop', 'ccn_core'),
                       ui.replace('"svg", source: .Blood', '"svg", source: .Blood, allow_ffi: true')):
            with self.assertRaises(ValueError):
                check_manifest('ui', change)

        engine = manifest('engine', 'core')
        for change in (engine.replace('ccn_zstd_bound', '*'), engine.replace('ccn_zstd"', 'other"'),
                       engine.replace('lib_dirs: ["native"]', 'lib_dirs: ["../desktop/native"]')):
            with self.assertRaises(ValueError):
                check_manifest('engine', change)

        mcp = manifest('mcp')
        for change in (mcp.replace('ccn_proc_capture', 'ccn_file_read'),
                       mcp.replace('ccn_proc_capture', '*'),
                       mcp.replace('ccn_process', 'ccn_engine'),
                       mcp.replace('links: [Link { libs: ["ccn_process"], lib_dirs: ["native"] }]',
                                   'common: Link { lib_dirs: ["native"], libs: ["ccn_process"] }'),
                       mcp.replace('.Env', '.Env, .Fs')):
            with self.assertRaises(ValueError):
                check_manifest('mcp', change)

        core = manifest('core')
        for change in (core.replace('regex', 'http'), core.replace('.Blood', '.Path'),
                       core.replace('source: .Blood', 'source: .Blood, allow_ffi: true')):
            with self.assertRaises(ValueError):
                check_manifest('core', change)

    def test_core_and_mcp_cannot_depend_on_consumers_even_in_tests(self):
        for member in ('core', 'mcp'):
            for dependency in ('core', 'engine', 'desktop', 'ui', 'mcp'):
                if dependency == member:
                    continue
                with self.subTest(member=member, dependency=dependency):
                    with self.assertRaises(ValueError):
                        check_manifest(member, manifest(member, dependency))
                    extra = f'test_deps: [Dep {{ name: "ccn_{dependency}" }}]'
                    with self.assertRaises(ValueError):
                        check_manifest(member, manifest(member, extra=extra))

    def test_desktop_cannot_link_engine_by_dependency_or_native_link(self):
        check_source('desktop', 'priv extern service Processes {}')
        for declaration in ('pub extern service Processes {}', 'extern service Other {}'):
            with self.assertRaises(ValueError):
                check_source('desktop', declaration)
        desktop = manifest('desktop', 'core')
        for change in (desktop.replace('ccn_proc_io', 'ccn_file_read'),
                       desktop.replace('ccn_proc_spawn', 'ccn_proc_*'),
                       desktop.replace('ccn_process', 'ccn_engine'),
                       desktop.replace('caps: [.Stdio, .Env, .Fs, .Scheduler]', 'caps: [.Process]')):
            with self.subTest(change=change), self.assertRaises(ValueError):
                check_manifest('desktop', change)
        for dependency in ('engine', 'core'):
            with self.assertRaises(ValueError):
                check_manifest('ui', manifest('ui', dependency))
        with self.assertRaises(ValueError):
            check_manifest('ui', manifest('ui', 'desktop', 'ffi: Ffi { symbols: ["ccn_proc_io"] }'))
        with self.assertRaises(ValueError):
            check_manifest('desktop', manifest('desktop', 'engine'))
        ffi = 'ffi: Ffi { links: [Link { target: "macos", libs: ["ccn_engine"] }] }'
        with self.assertRaises(ValueError):
            check_manifest('desktop', manifest('desktop', 'core', ffi))

    def test_forbidden_product_references_and_source_inclusion_are_rejected(self):
        cases = [('core', 'ccn_desktop.open()'), ('desktop', 'ccn_engine.analyze()'),
                 ('mcp', 'test "helpers" { ccn_core.query() }'),
                 ('mcp', 'include("../../core/main.blood")'),
                 ('mcp', 'namespace ccn_engine')]
        for member, source in cases:
            with self.subTest(source=source), self.assertRaises(ValueError):
                check_source(member, f'namespace ccn_{member}\n{source}')

    def test_allowed_qualified_calls_are_accepted(self):
        check_source('desktop', 'namespace ccn_desktop\nfn run() { ccn_core.query() }')

    def test_workspace_rejects_extra_members_and_toolchain_drift(self):
        workspace = 'Workspace { toolchain: "0.0.30" members: ["core", "engine", "mcp", "desktop", "ui"] }'
        check_workspace_manifest(workspace)
        with self.assertRaises(ValueError):
            check_workspace_manifest(workspace.replace('"ui"', '"ui", "other"'))
        for version in ('0.0.28', '0.0.29', '0.0.31'):
            with self.subTest(version=version), self.assertRaises(ValueError):
                check_workspace_manifest(workspace.replace('0.0.30', version))

        # Reject unapproved sources even when the change is transitive.
        for url in ('https://example.org/blood.git', 'file:///local/blood'):
            with self.assertRaisesRegex(ValueError, 'Anomaly'):
                check_sdk_lock(f'Lock {{ deps: [LockedDep {{ url: "{url}" }}] }}')

    def test_public_views_do_not_expose_core_types_or_handles(self):
        check_source('desktop', 'pub fn main() -> u8 needs { std.sys.Stdio, std.sys.Env, std.sys.Fs } {}')
        for declaration in (
            'pub fn other() -> u8 needs { std.sys.Stdio, std.sys.Env, std.sys.Fs } {}',
            'pub fn edges() -> Vec<ccn_core.Edge> { [] }',
            'fn accept(\n e: ccn_core.Edge\n) {}',
            'pub type ResultEdge = ccn_core.Edge',
            'fn current() {} pub const sample: ccn_core.Edge = make()',
            'pub struct Preview { links: Vec<ccn_core.Edge> }',
            'pub enum State { Ready { source: ccn_core.Edge } }',
            'pub struct Surface { texture: std.ffi.Ptr<u8> }',
            'pub struct Surface { window: NativeHandle }',
            'pub struct Surface { window_handle: u64 }',
            'pub struct FileView { file: std.os.BorrowedFd }',
            'pub fn job() -> std.sys.Child {}',
            'pub struct Card { image: ui.Image }',
        ):
            with self.subTest(declaration=declaration), self.assertRaises(ValueError):
                check_source('desktop', declaration)

    def test_presentation_cannot_start_processes_or_access_stores(self):
        for operation in ('std.sys.Env.arg(0)', 'std.sys.Stdio.read_in(data)', 'std.sys.SystemFs',
                          'std.sys.Process.run(cmd)', 'std.sys.Fs.read_text(path)',
                          'std.sys.spawn_io(cmd)', 'std.os.Libc', 'sqlite.open(path)',
                          'provide { std.sys.Host } {}', 'std.ffi.Ptr<u8>'):
            with self.subTest(operation=operation), self.assertRaises(ValueError):
                check_source('ui', operation)
        check_source('desktop', 'priv fn invoke() { std.sys.Process.run(cmd) }')
        check_source('mcp', 'priv fn invoke() { std.sys.Process.run(cmd) }')

    def test_only_ui_can_require_window_services(self):
        for member in ('desktop', 'core'):
            for service in ('ui.WindowHost', 'AppKit', 'Metal', 'objc.ObjcBlock'):
                with self.subTest(member=member, service=service), self.assertRaises(ValueError):
                    check_source(member, f'fn run() needs {{ {service} }} {{}}')
        check_source('ui', 'pub fn main() { ccn_desktop.supports_query(2) }')
        check_source('desktop', 'pub fn current() -> u32 { ccn_core.query_version() }')
        check_source('desktop', '// ui.WindowHost\nfn label() -> str { "Metal" }')

    def test_ui_rejects_direct_and_interpolated_bypasses(self):
        for text in ('priv extern service Appearance { fn dark() -> u64 = "ccn_proc_spawn" }',
                     'priv extern service Appearance { fn inset() -> u64 = "ccn_titlebar_inset" }',
                     'ccn_core.query_version()', 'ccn_engine.main()', 'ccn_mcp.main()',
                     'include("../engine/run.blood")', '"${std.sys.Process.run(cmd)}"',
                     """let ch = '}' ; std.sys.Fs.read_text(path)""",
                     """let ch = '"' ; std.sys.Fs.read_text(path)""",
                     'std.sys.run_batch(commands)', 'std.sys.exec_replace(cmd)',
                     'std.sys.ProcSys', 'bsqlite.Database.open(path)'):
            with self.subTest(text=text), self.assertRaises(ValueError):
                check_source('ui', text)

    def test_indirect_toolkit_and_unknown_bridges_are_rejected(self):
        from verification.blood_linkage import check_libraries
        check_manifest('desktop', manifest('desktop', 'core'))
        with self.assertRaises(ValueError):
            check_manifest('core', manifest('core', extra='ffi: Ffi { links: [Link { target: "macos", frameworks: ["Metal"] }] }'))
        for dependency in ('@rpath/Bridge.dylib', 'libgtk-4.so.1', '/System/Library/Frameworks/AppKit.framework/AppKit'):
            with self.subTest(dependency=dependency), self.assertRaises(ValueError):
                check_libraries([dependency])
        check_libraries(['/usr/lib/libSystem.B.dylib'])
        check_libraries(['libc.so.6', 'libm.so.6'])
