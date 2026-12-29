#!/usr/bin/env python3
"""Build a relocatable Blood MCP adapter without the engine or analyzer resources."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import tempfile

from install_blood_mcp import BINARY, inventory
from verification.blood_boundaries import BLOOD_VERSION, check_workspace
from verification.blood_build import ROOT, WORKSPACE, build_entry, stage_mcp
from verification.blood_linkage import inspect_binary
from verification.blood_notices import sdk_notices


def standalone_binary(binary, scratch):
    check_workspace(WORKSPACE)
    workspace = scratch / 'workspace'
    stage_mcp(workspace)
    # The Blood compiler store cannot be inside a Git checkout.
    with tempfile.TemporaryDirectory(prefix='blood-mcp-cache-') as cache:
        build_entry(workspace, 'ccn_mcp.main', binary, Path(cache))
    inspect_binary(binary)


def jsonrpc_notice(notices):
    # Keep the complete frozen lock alongside the SDK notices, but identify
    # only the first-party package linked into this standalone adapter.
    lock = (notices / 'Blood/package.lock').read_text()
    entries = [dict(re.findall(r'(\w+):\s*"([^"]+)"', body))
               for body in re.findall(r'LockedDep\s*\{([^{}]*)\}', lock)]
    pin, = [entry for entry in entries if entry.get('name') == 'jsonrpc']
    if (pin.get('url') != 'https://github.com/anomalyco/blood.git'
            or pin.get('path') != 'pkg/jsonrpc' or not pin.get('version')
            or pin.get('ref') != f'refs/tags/v{BLOOD_VERSION}'
            or not re.fullmatch('[a-f0-9]{40}', pin.get('commit', ''))
            or not re.fullmatch('blake3:[a-f0-9]{64}', pin.get('hash', ''))):
        raise ValueError('Review the changed Blood jsonrpc dependency before redistribution')
    pin.update(license='MIT', license_file='Blood/LICENSE')
    (notices / 'jsonrpc.json').write_text(json.dumps(pin, indent=2) + '\n')


def make_distribution(binary, destination):
    (destination / 'bin').mkdir(parents=True)
    shutil.copy2(binary, destination / BINARY)
    shutil.copy2(ROOT / 'tools/install_blood_mcp.py', destination / 'install.py')
    for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md'):
        shutil.copy2(ROOT / name, destination)
    readme = (ROOT / 'docs/blood-mcp.md').read_text()
    (destination / 'README.md').write_text(readme.replace('](mcp.md)', '](PROTOCOL.md)'))
    shutil.copy2(ROOT / 'docs/mcp.md', destination / 'PROTOCOL.md')
    notices = destination / 'notices'
    notices.mkdir()
    sdk_notices(notices / 'Blood')
    jsonrpc_notice(notices)
    inventory(destination, installed=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New directory for the standalone adapter')
    parser.add_argument('--keep-binary', type=Path, help='Retain a separate binary for verification')
    args = parser.parse_args()
    output = args.output.resolve()
    if os.path.lexists(args.output):
        parser.error('Choose an unused output path')
    if args.keep_binary and (os.path.lexists(args.keep_binary) or args.keep_binary.resolve().is_relative_to(output)):
        parser.error('Choose an unused binary path outside the distribution')
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        scratch = Path(temp)
        binary = scratch / 'adapter'
        standalone_binary(binary, scratch)
        make_distribution(binary, scratch / 'distribution')
        if args.keep_binary:
            args.keep_binary.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(binary, args.keep_binary)
        (scratch / 'distribution').rename(output)


if __name__ == '__main__':
    main()
