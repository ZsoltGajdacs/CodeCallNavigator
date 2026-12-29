#!/usr/bin/env python3
"""Install, upgrade or remove this Blood MCP adapter under an explicit prefix."""
import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import stat
import subprocess
import tempfile


PACKAGE = 'CodeCallNavigatorBloodMcp'
COMMAND = 'codecallnavigator-mcp'
BINARY = 'bin/' + COMMAND
RECEIPT = '.ccnavigator-blood-mcp-install.json'
FILES = {
    BINARY, 'install.py', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'README.md', 'PROTOCOL.md',
    'notices/jsonrpc.json', 'notices/Blood/LICENSE', 'notices/Blood/THIRD-PARTY-NOTICES.md',
    'notices/Blood/UNICODE-LICENSE.txt', 'notices/Blood/package.lock',
}


def inventory(package, installed):
    """Refuse extra paths as well as replaced payloads before retiring an install."""
    if package.is_symlink() or not package.is_dir():
        raise ValueError(f'Expected an ordinary package directory: {package}')
    expected = FILES | ({RECEIPT} if installed else set())
    directories = {str(Path(name).parent) for name in expected} - {'.'}
    hashes = {}
    for entry in package.rglob('*'):
        name = str(entry.relative_to(package))
        info = entry.lstat()
        if stat.S_ISDIR(info.st_mode) and name in directories:
            continue
        if name not in expected or not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or not info.st_size:
            raise ValueError(f'Unrecognized or invalid package entry: {entry}')
        if name != RECEIPT:
            with entry.open('rb') as stream:
                hashes[name] = hashlib.file_digest(stream, 'sha256').hexdigest()
    if hashes.keys() != FILES or not os.access(package / BINARY, os.X_OK):
        raise ValueError(f'Incomplete or non-executable MCP package: {package}')
    receipt = {'owner': PACKAGE, 'version': 1, 'files': hashes}
    if installed and json.loads((package / RECEIPT).read_text()) != receipt:
        raise ValueError(f'Refusing to replace a modified installation: {package}')
    return receipt


def check_destination(destination, command):
    if not os.path.lexists(destination) and not os.path.lexists(command):
        return False
    if not command.is_symlink() or command.readlink() != destination / BINARY:
        raise ValueError(f'Refusing unrelated or missing command: {command}')
    inventory(destination, installed=True)
    return True


@contextmanager
def locked_prefix(prefix, remove):
    # Serialize installers without leaving a lock file or modifying a shared PATH.
    if not remove:
        prefix.mkdir(parents=True, exist_ok=True)
    descriptor = os.open(prefix, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        fcntl.flock(descriptor, fcntl.LOCK_EX)
        for directory in (prefix / 'share', prefix / 'bin'):
            if directory.is_symlink():
                raise ValueError(f'Refusing linked installation directory: {directory}')
            if not remove:
                directory.mkdir(exist_ok=True)
        yield
    finally:
        os.close(descriptor)


def stage(source, staged):
    inventory(source, installed=(source / RECEIPT).exists())
    shutil.copytree(source, staged, symlinks=True, ignore=shutil.ignore_patterns(RECEIPT))
    receipt = inventory(staged, installed=False)
    result = subprocess.run([staged / BINARY, '--help'], capture_output=True, check=True, timeout=30)
    if COMMAND.encode() not in result.stdout:
        raise ValueError('Invalid MCP executable')
    (staged / RECEIPT).write_text(json.dumps(receipt, sort_keys=True) + '\n')


@contextmanager
def publication():
    # Keep both the owned directory and its public symlink consistent when
    # interrupted. Do not mask signals while running the staged executable.
    previous = signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT, signal.SIGTERM})
    try:
        yield
    finally:
        signal.pthread_sigmask(signal.SIG_SETMASK, previous)


def publish(source, destination, command, remove):
    existing = check_destination(destination, command)
    if remove and not existing:
        raise ValueError(f'No owned installation at {destination}')
    scratch = Path(tempfile.mkdtemp(prefix='.blood-mcp-', dir=destination.parent))
    previous, staged = scratch / 'previous', scratch / 'new'
    try:
        if not remove:
            stage(source, staged)
        with publication():
            if existing:
                destination.rename(previous)
            try:
                if remove:
                    command.unlink()
                else:
                    staged.rename(destination)
                    if not existing:
                        command.symlink_to(destination / BINARY)
            except BaseException:
                if not remove and not staged.exists():
                    destination.rename(staged)
                if existing:
                    previous.rename(destination)
                raise
    except BaseException as error:
        if previous.exists():
            raise RuntimeError(f'Rollback failed. Previous installation retained at {previous}') from error
        raise
    finally:
        # Never erase a previous installation if rollback itself failed.
        if not previous.exists():
            shutil.rmtree(scratch)
    if existing:
        shutil.rmtree(scratch)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--prefix', type=Path, required=True, help='Use PREFIX/bin and PREFIX/share')
    parser.add_argument('--remove', '--uninstall', action='store_true', help='Remove this owned adapter only')
    args = parser.parse_args()
    source = Path(__file__).resolve().parent
    prefix = args.prefix.expanduser()
    if prefix.is_symlink():
        parser.error('Choose an ordinary installation prefix')
    prefix = prefix.resolve()
    destination = prefix / 'share' / PACKAGE
    command = prefix / 'bin' / COMMAND
    if prefix.is_relative_to(source) or (source != destination and source.is_relative_to(destination)):
        parser.error('Choose a prefix separate from the distribution')
    with locked_prefix(prefix, args.remove):
        publish(source, destination, command, args.remove)
    print('Removed' if args.remove else 'Installed', command)


if __name__ == '__main__':
    try:
        main()
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(f'MCP installation failed: {error}') from error
