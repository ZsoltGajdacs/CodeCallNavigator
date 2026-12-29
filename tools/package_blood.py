#!/usr/bin/env python3
"""Build a relocatable Blood CLI from frozen inputs and a prebuilt Rust analyzer."""
import argparse
import os
from pathlib import Path
import shutil
import tempfile

from package import copy_analyzers, release_binary
from release_sources import write_build_manifest
from rust_worker import NAME as WORKER
from verification.blood_boundaries import BLOOD_VERSION, check_workspace
from verification.blood_build import ROOT, WORKSPACE, build_entry, stage_engine
from verification.blood_linkage import inspect_binary
from verification.blood_notices import blood_notices


def standalone_binary(binary, scratch):
    check_workspace(WORKSPACE)
    workspace = scratch / 'workspace'
    for member in ('core', 'engine'):
        shutil.copytree(WORKSPACE / member, workspace / member, ignore=shutil.ignore_patterns('native'))
    shutil.copyfile(WORKSPACE / 'package.lock', workspace / 'package.lock')
    (workspace / 'workspace.blood').write_text(
        f'Workspace {{ toolchain: "{BLOOD_VERSION}", members: ["core", "engine"] }}\n')
    stage_engine(workspace / 'engine', standalone=True)
    # The compiler rejects stores inside Git checkouts, including target/.
    with tempfile.TemporaryDirectory(prefix='blood-cli-cache-') as cache:
        build_entry(workspace, 'ccn_engine.main', binary, Path(cache))
    inspect_binary(binary)


def make_distribution(binary, worker, destination):
    resources = destination / 'Resources'
    resources.mkdir(parents=True)
    (destination / 'bin').mkdir()
    for name in ('ccnavigator', 'codecallnavigator-engine'):
        shutil.copy2(binary, destination / 'bin' / name)
    shutil.copy2(ROOT / 'tools/install_cli.py', destination / 'install.py')
    shutil.copy2(ROOT / 'docs/cli-installation.md', destination / 'INSTALL.md')
    shutil.copy2(WORKSPACE / 'package.lock', resources)
    copy_analyzers(resources, worker=worker)
    blood_notices(resources)
    write_build_manifest(ROOT, resources)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New directory for the standalone CLI')
    parser.add_argument('--worker', type=Path, default=release_binary(WORKER))
    parser.add_argument('--keep-binary', type=Path, help='Retain a separate binary for verification')
    args = parser.parse_args()
    output = args.output.absolute()
    if os.path.lexists(output):
        parser.error('Choose an unused output path')
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        scratch = Path(temp)
        binary = scratch / 'engine'
        standalone_binary(binary, scratch)
        make_distribution(binary, args.worker.resolve(strict=True), scratch / 'distribution')
        if args.keep_binary:
            args.keep_binary.parent.mkdir(parents=True, exist_ok=False)
            shutil.copy2(binary, args.keep_binary)
        (scratch / 'distribution').rename(output)


if __name__ == '__main__':
    main()
