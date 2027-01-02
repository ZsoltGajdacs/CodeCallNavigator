"""Build and launch the Blood UI with its own local engine and workspace."""
import argparse
import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from verification.blood_boundaries import check_workspace
from verification.prerequisites import dotnet_supported
from verification.blood_build import (ROOT, WORKSPACE, build_entry, compiler_cache,
                                      stage_engine)


def stage_sources(workspace):
    # Recopy current sources so a renamed or deleted file cannot survive a rebuild.
    shutil.copytree(WORKSPACE, workspace, ignore=shutil.ignore_patterns('native'))
    stage_engine(workspace / 'engine')
    for member in ('desktop', 'mcp'):
        shutil.copytree(workspace / 'engine/native', workspace / member / 'native')


def build(profile):
    check_workspace(WORKSPACE)
    if sys.platform == 'darwin':
        os.environ['MACOSX_DEPLOYMENT_TARGET'] = '15.0'
    output = ROOT / 'target/blood' / profile
    output.mkdir(parents=True, exist_ok=True)
    ui = output / 'CodeCallNavigator'
    cli = output / 'ccnavigator'
    with (output / 'build.lock').open('a') as lock, tempfile.TemporaryDirectory(dir=output) as temp:
        fcntl.flock(lock, fcntl.LOCK_EX)
        workspace = Path(temp) / 'workspace'
        stage_sources(workspace)
        for member, binary in (('engine', cli), ('ui', ui)):
            cache = compiler_cache(f'{profile}-{member}')
            build_entry(workspace, f'ccn_{member}.main', Path(temp) / binary.name, cache, profile=profile)
        for binary in (cli, ui):
            (Path(temp) / binary.name).replace(binary)
            print(f'Built {binary}', flush=True)
    return ui, cli


def select_dotnet():
    """Homebrew may shadow the macOS SDK installer with a different major."""
    if sys.platform != 'darwin':
        return
    for executable in (shutil.which('dotnet'), '/usr/local/share/dotnet/dotnet'):
        if not executable or not Path(executable).is_file():
            continue
        result = subprocess.run([executable, '--list-sdks'], capture_output=True, text=True)
        if dotnet_supported(result.stdout):
            root = str(Path(executable).resolve().parent)
            os.environ.update(DOTNET_ROOT=root, PATH=root + os.pathsep + os.environ['PATH'])
            return


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--release', action='store_true', help='Build optimized Blood binaries')
    parser.add_argument('--build-only', action='store_true', help='Compile without starting a window')
    parser.add_argument('--workspace', type=Path, metavar='DIRECTORY',
                        default=Path.home() / 'Library/Application Support/CodeCallNavigatorBlood',
                        help='Directory for the Blood workspace database')
    args = parser.parse_args()
    fonts = ROOT / 'vendor/rune/crates/rune/assets'
    resources = [fonts / f'Inter-{weight}.ttf' for weight in ('Regular', 'Medium', 'SemiBold')]
    resources.extend([ROOT / 'vendor/callatlas/src/CallAtlas.Cli/bin/Release/net11.0/callatlas.dll',
                      ROOT / 'tools/java-bytecode/build/install/codecallnavigator-bytecode/lib/codecallnavigator-bytecode.jar',
                      ROOT / 'tools/maven-metadata/build/libs/codecallnavigator-maven-metadata.jar'])
    if not args.build_only:
        select_dotnet()
    if not args.build_only and not all(resource.is_file() for resource in resources):
        subprocess.run([sys.executable, ROOT / 'tools/bootstrap.py'], cwd=ROOT, check=True)
    ui, cli = build('release' if args.release else 'dev')
    if not args.build_only:
        folder = args.workspace.expanduser().resolve()
        folder.mkdir(parents=True, exist_ok=True)
        os.execv(ui, [ui, cli, folder / 'ccn-blood-v1.sqlite3', fonts])


if __name__ == '__main__':
    main()
