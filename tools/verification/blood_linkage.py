"""Audit the native edges of a headless Blood executable without loading its libraries."""
import re
import subprocess
import sys

# These system runtime leaves are the entire allowed dynamic surface. Reject
# helper libraries too, since they could introduce toolkit dependencies indirectly.
RUNTIMES = frozenset({
    '/usr/lib/libSystem.B.dylib', '/usr/lib/libc++.1.dylib',
    'libc.so.6', 'libm.so.6', 'libgcc_s.so.1', 'libpthread.so.0', 'libdl.so.2',
})


def check_libraries(libraries):
    unexpected = set(libraries) - RUNTIMES
    if unexpected:
        raise ValueError(f'Unexpected headless runtime dependencies: {sorted(unexpected)}')


def inspect_binary(binary):
    if sys.platform == 'darwin':
        output = subprocess.check_output(['otool', '-L', binary], text=True)
        libraries = [line.strip().split(' (compatibility')[0] for line in output.splitlines()[1:]]
    else:
        output = subprocess.check_output(['readelf', '-d', binary], text=True, env={'LC_ALL': 'C'})
        libraries = re.findall(r'\(NEEDED\).*?\[([^\]]+)\]', output)
    if not libraries:
        raise ValueError(f'Could not identify runtime dependencies for {binary.name}')
    check_libraries(libraries)
