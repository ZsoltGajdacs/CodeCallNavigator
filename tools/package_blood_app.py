#!/usr/bin/env python3
"""Build a local, side-by-side Blood macOS application."""
import argparse
import json
import plistlib
import shutil
import tempfile
from pathlib import Path

from dev_blood import stage_sources
from package import bundle_graphviz, copy_analyzers, release_binary, run
from package_blood import standalone_binary
from release_sources import digest, write_build_manifest
from rust_worker import NAME as WORKER
from verification.blood_build import ROOT, build_entry, compiler_cache
from verification.blood_notices import blood_notices


def bundle_node(resources, notices, node):
    # The TypeScript adapter uses the project's own compiler but needs a
    # Node host even when Finder supplies only the system search path.
    license_file = node.parent.parent / 'LICENSE'
    if not license_file.is_file():
        raise ValueError('Use a Node installation with its matching LICENSE at the distribution root')
    runtime = resources / 'Runtime'
    runtime.mkdir()
    shutil.copy2(node, runtime / 'node')
    shutil.copy2(license_file, notices / 'node-LICENSE')
    run(runtime / 'node', '--version', env={'PATH': '/usr/bin:/bin'})


def assemble(app, ui, engine, worker, node):
    contents = app / 'Contents'
    binaries = contents / 'MacOS'
    resources = contents / 'Resources'
    binaries.mkdir(parents=True)
    resources.mkdir()
    shutil.copy2(ui, binaries / 'CodeCallNavigator')
    shutil.copy2(engine, binaries / 'ccnavigator')
    run('cc', '-framework', 'Foundation', '-fobjc-arc', ROOT / 'tools/blood_launcher.m',
        '-o', binaries / 'BloodLauncher')
    with (contents / 'Info.plist').open('wb') as stream:
        plistlib.dump(dict(CFBundleIdentifier='dev.codecallnavigator.blood',
                           CFBundleName=app.stem, CFBundleExecutable='BloodLauncher',
                           CFBundlePackageType='APPL', CFBundleVersion='1',
                           NSHighResolutionCapable=True, LSMinimumSystemVersion='15.0'), stream)
    shutil.copy2(ROOT / 'blood/package.lock', resources)
    analyzers = copy_analyzers(resources, worker=worker)
    prefix = bundle_graphviz(analyzers / 'graphviz')
    blood_notices(resources)
    notices = resources / 'Licenses'
    bundle_node(resources, notices, node)
    shutil.copy2(prefix / 'COPYING', notices / 'graphviz-COPYING')
    shutil.copy2('/opt/homebrew/opt/libtool/share/libtool/COPYING.LIB', notices / 'libltdl-COPYING.LIB')
    fonts = resources / 'Fonts'
    fonts.mkdir()
    assets = ROOT / 'vendor/rune/crates/rune/assets'
    for weight in ('Regular', 'Medium', 'SemiBold'):
        shutil.copy2(assets / f'Inter-{weight}.ttf', fonts)
    shutil.copy2(assets / 'Inter-LICENSE.txt', notices)
    run('/usr/bin/codesign', '--force', '--deep', '--sign', '-', app)
    # Nested signatures change worker bytes. Freeze those checksums first,
    # then seal the launcher and its resources without re-signing helpers.
    inventory = {'Resources/analyzers.lock.json': digest(resources / 'analyzers.lock.json')}
    for file in sorted(analyzers.rglob('*')):
        if file.is_file():
            inventory[str(file.relative_to(contents))] = digest(file)
    (resources / 'BUILD_SOURCE.json').write_text(json.dumps({'files': inventory}, indent=2) + '\n')
    run('/usr/bin/codesign', '--force', '--sign', '-', app)
    run('/usr/bin/codesign', '--verify', '--deep', '--strict', app)
    # The full source manifest is a build record. Analyzer discovery must
    # already work when the user copies only the signed .app into Applications.
    result = run(binaries / 'ccnavigator', 'capabilities', cwd=app.parent,
                 env={'PATH': '/usr/bin:/bin', 'HOME': str(app.parent)}, capture_output=True)
    if json.loads(result.stdout).get('cargo_analysis', {}).get('version') != 1:
        raise RuntimeError('The packaged engine did not discover the Rust analyzer')
    write_build_manifest(ROOT, resources)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New directory for the app and its manifest')
    parser.add_argument('--worker', type=Path, default=release_binary(WORKER))
    parser.add_argument('--node', type=Path, default=shutil.which('node'), help='Node distribution executable')
    args = parser.parse_args()
    output = args.output.absolute()
    if output.exists() or output.is_symlink():
        parser.error('Choose an unused output directory')
    worker = args.worker.resolve(strict=True)
    if not args.node:
        parser.error('Supply --node with a standalone Node distribution')
    node = args.node.resolve(strict=True)
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        scratch = Path(temp)
        ui = scratch / 'CodeCallNavigator'
        workspace = scratch / 'desktop'
        stage_sources(workspace)
        build_entry(workspace, 'ccn_ui.main', ui, compiler_cache('release-ui'), profile='release')
        engine = scratch / 'ccnavigator'
        standalone_binary(engine, scratch)
        distribution = scratch / 'distribution'
        assemble(distribution / 'CodeCallNavigator Blood.app', ui, engine, worker, node)
        distribution.rename(output)


if __name__ == '__main__':
    main()
