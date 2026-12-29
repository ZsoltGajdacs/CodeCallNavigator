"""Only live pipes prove cancellation, bounded reads, session replacement and child cleanup.

The peer negotiates the minimum required protocol and then injects faults.
It never serves a successful query. Real engine journeys cover successful reads.
"""
import fcntl
import json
import os
from pathlib import Path
import select
import shlex
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest


GENERATION = 'a' * 64
STATUS = {'kind': 'status'}


def watch_owner(root):
    # Fallback only if the probe itself crashes or a test aborts. The peer
    # terminates itself, never a PID that could have been reused.
    while root.exists() and not (root / 'stop').exists():
        time.sleep(0.05)
    os._exit(79)


def fault(root, cases, command):
    signal.alarm(40)
    if command == 'capabilities' and cases != ['oversized']:
        print(json.dumps({
            'query_version': 2, 'flow_languages': ['java'],
            'operations': ['snapshot', 'inspect', 'render_selection', 'architecture',
                           'live_source', 'explorer', 'flow', 'flow_resources',
                           'search', 'status', 'flow_expansion'],
        }))
        return
    threading.Thread(target=watch_owner, args=(root,), daemon=True).start()
    # Claim exactly one turn per process. An unexpected retry or reusing a
    # poisoned session cannot advance this sequence of independently held locks.
    for index, case in enumerate(cases):
        try:
            lease = (root / f'peer-{index}').open('x')
            break
        except FileExistsError:
            continue
    else:
        (root / 'extra').touch()
        os._exit(71)
    if index:
        # A retry cannot depend on the probe's final shutdown to release
        # its preceding session. Check before accepting the next request.
        with (root / f'peer-{index - 1}').open() as previous:
            fcntl.flock(previous, fcntl.LOCK_EX | fcntl.LOCK_NB)
    with lease:
        fcntl.flock(lease, fcntl.LOCK_EX)
        lease.write(str(os.getpid()))
        lease.flush()
        ready = root / f'ready-{index}'
        if case == 'oversized':
            assert command == 'capabilities'
            ready.touch()
            sys.stdout.buffer.write(b' ' * (1024 * 1024 + 1))
            sys.stdout.buffer.flush()
        elif case == 'blocked':
            assert command == 'query-session'
            assert select.select([0], [], [], 10)[0]
            ready.touch()  # do not consume even one byte
        else:
            assert command == 'query-session'
            request = json.loads(sys.stdin.readline())
            assert request['version'] == 2 and request['expected_generation'] == GENERATION
            assert request['query'] == STATUS
            if case == 'hang':
                signal.signal(signal.SIGTERM, signal.SIG_IGN)
            ready.touch()
            if case == 'exit':
                os._exit(9)
            if case == 'malformed':
                # Saturate stderr first so stdout depends on concurrent draining.
                sys.stderr.buffer.write(b'x' * 1048576)
                sys.stderr.buffer.flush()
                print('{invalid', flush=True)
            elif case == 'stale':
                print(json.dumps({'version': 2, 'generation': 'b' * 64, 'freshness': None,
                                  'result': {'nodes': 0, 'edges': 0}, 'error': None}), flush=True)
            elif case == 'extra-frame':
                os.write(1, b'{}\n{}\n')
            else:
                assert case == 'hang'
        signal.pause()


class BloodDesktopFaults(unittest.TestCase):
    def exercise(self, cases, expected, *, query=STATUS, timeout_ms=10000):
        with tempfile.TemporaryDirectory(prefix='desktop pipes ') as folder:
            root = Path(folder).resolve()
            executable = root / 'fault engine'
            command = shlex.join([sys.executable, str(Path(__file__).resolve()),
                                  '--fault', str(root), ','.join(cases)])
            executable.write_text('#!/bin/sh\nexec ' + command + ' "$@"\n')
            executable.chmod(0o700)
            probe = Path(os.environ['CARGO_TARGET_DIR']) / 'cold/desktop-probe'
            args = [probe, executable, root, '[]', 'session', str(timeout_ms), GENERATION]
            body = (json.dumps(query) + '\n').encode() * len(cases)
            try:
                result = subprocess.run(args, input=body, capture_output=True, timeout=30, cwd=root)
                self.assertEqual(result.returncode, 0, result.stderr[:4096])
                replies = [json.loads(line) for line in result.stdout.splitlines()]
                self.assertEqual([row['error']['code'] for row in replies], expected, replies)
                for index, row in enumerate(replies):
                    self.assertIsNone(row['result'])
                    self.assertTrue(row['error']['message'])
                    self.assertTrue((root / f'ready-{index}').exists(), cases[index])
                    with (root / f'peer-{index}').open() as lease:
                        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
                self.assertFalse((root / 'extra').exists())
            finally:
                (root / 'stop').touch()

    def test_cancel_blocked_write(self):
        query = dict(kind='search', text='x' * (2 * 1024 * 1024), category='methods',
                     offset=0, limit=10, _cancel_ms=1500)
        self.exercise(['blocked'], ['cancelled'], query=query)

    def test_cancel_waiting_response(self):
        self.exercise(['hang'], ['cancelled'], query=dict(STATUS, _cancel_ms=1000))

    def test_request_timeout(self):
        self.exercise(['hang'], ['timeout'], timeout_ms=1000)

    def test_reset_after_malformed_stale_and_exit(self):
        self.exercise(['malformed', 'stale', 'exit', 'extra-frame'],
                      ['protocol', 'stale', 'transport', 'protocol'])

    def test_capabilities_limit(self):
        self.exercise(['oversized'], ['limit'])


if __name__ == '__main__' and sys.argv[1:2] == ['--fault']:
    fault(Path(sys.argv[2]), sys.argv[3].split(','), sys.argv[4])
