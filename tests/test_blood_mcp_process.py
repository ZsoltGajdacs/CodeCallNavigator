"""Fault-only CLI probe. Actual pipes, process groups and reaping require a running MCP."""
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


def watch_fixture(root):
    # A failed assertion must not strand a detached probe. Only the probe
    # itself exits, so fallback cleanup never signals a recycled numeric PID.
    while root.exists() and not (root / "finished").exists():
        time.sleep(0.05)
    os._exit(79)


def fault(root, mode, command):
    """Minimum negotiation from Rust stdio_failures, extended for serve-once failures."""
    signal.alarm(60)
    if command == "capabilities" and mode != "deadline":
        print(json.dumps({
            "query_version": 2, "generation_binding": True,
            "comparison": {"version": 1, "snapshot_binding": True},
            "operations": ["compare", "status", "search", "symbol", "source",
                           "explorer", "selection", "neighbors", "flow", "snapshot_status"],
            "local_snapshots": {"version": 1, "status_query": "snapshot_status",
                                "prepare_command": "prepare_snapshot", "cancel_command": "cancel"},
        }))
        return

    # A process-bound lock is released even for SIGKILL. A detached child may
    # briefly be a zombie in a container whose PID 1 delays reaping orphans.
    threading.Thread(target=watch_fixture, args=(root,), daemon=True).start()
    name = "child" if command in ("child", "inherited") else "leader"
    handle = (root / (name + ".tmp")).open("w")
    fcntl.flock(handle, fcntl.LOCK_EX)
    handle.write(str(os.getpid()))
    handle.flush()
    Path(handle.name).replace(root / name)
    if command in ("capabilities", "inherited"):
        signal.pause()
    elif command == "child":
        assert os.getsid(0) == os.getpid()
        signal.signal(signal.SIGTERM, signal.SIG_IGN)  # exercise forced escalation
        (root / "detached").touch()
        signal.pause()
    elif command == "query":
        if mode == "blocked":
            assert select.select([0], [], [], 10)[0]
            (root / "writing").touch()
            signal.pause()  # leave all request bytes in the pipe
        request = json.load(sys.stdin)
        assert request["query"]["kind"] == "status"
        if mode == "oversized":
            for _ in range(512):
                sys.stdout.buffer.write(b" " * 65536)
            sys.stdout.buffer.write(b"!")
            sys.stdout.buffer.flush()
        (root / "waiting").touch()
        signal.pause()  # exceeding the bound must interrupt even before EOF
    elif command == "serve-once":
        if mode == "invalid":
            if select.select([0], [], [], 0.25)[0] and os.read(0, 1):
                (root / "leaked").touch()
            print('{"event":"hello","version":999}', flush=True)
            if os.read(0, 1):
                (root / "leaked").touch()
            return
        if mode == "stderr":
            sys.stderr.buffer.write(b"x" * 1048576)
            sys.stderr.buffer.flush()
        print('{"event":"hello","version":2}', flush=True)
        request = json.loads(sys.stdin.readline())
        assert request["command"] == "prepare_snapshot"
        (root / "received").touch()
        if mode == "detach":
            subprocess.Popen([sys.executable, __file__, "--fault", str(root), mode, "child"],
                             start_new_session=True, stdin=subprocess.DEVNULL,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            (root / "shutdown").write_text(sys.stdin.readline())
            return
        if mode == "abrupt":
            # Keep both output pipes open after the CLI leader exits.
            subprocess.Popen([sys.executable, __file__, "--fault", str(root), mode, "inherited"],
                             stdin=subprocess.DEVNULL)
            while not (root / "child").exists():
                time.sleep(0.01)
            os._exit(7)
        print('{"event":"failed","code":"failed","message":"probe failure"}', flush=True)
        sys.exit(7)
    else:
        raise AssertionError(command)


class BloodMcpProcess(unittest.TestCase):
    def start_process(self, mode):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        engine = self.root / "fault"
        command = shlex.join([sys.executable, str(Path(__file__).resolve()),
                              "--fault", str(self.root), mode])
        engine.write_text('#!/bin/sh\nexec ' + command + ' "$@"\n')
        engine.chmod(0o700)
        executable = Path(os.environ["CARGO_TARGET_DIR"]) / "warm" / "mcp"
        self.stderr = tempfile.TemporaryFile()
        self.addCleanup(self.stderr.close)
        self.process = subprocess.Popen(
            [executable, "--engine", engine], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=self.stderr, env={**os.environ, "PATH": str(self.root)})
        self.addCleanup(self.close, mode == "deadline")
        os.set_blocking(self.process.stdin.fileno(), False)
        self.buffer = b""

    def launch(self, mode):
        self.start_process(mode)
        self.send("initialize", {"protocolVersion": "2024-11-05", "capabilities": {},
                                 "clientInfo": {"name": "fault", "version": "1"}}, 1)
        self.assertIn("serverInfo", self.result(1))
        self.send("notifications/initialized", {})

    def close(self, startup_failure):
        (self.root / "finished").touch()
        try:
            self.process.stdin.close()
            self.process.wait(timeout=15)
        finally:
            if self.process.poll() is None:
                self.process.kill()
                self.process.wait(timeout=5)
            self.process.stdout.close()
            for name in ("child", "leader"):
                deadline = time.monotonic() + 5
                while self.running(name):
                    if time.monotonic() >= deadline:
                        self.fail(f"Fault fixture {name} did not stop")
                    time.sleep(0.01)
        if not startup_failure:
            self.assertEqual(self.process.returncode, 0, self.diagnostic())

    def running(self, name):
        path = self.root / name
        if not path.exists():
            return False
        with path.open() as handle:
            try:
                fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                return True
        return False

    def diagnostic(self):
        return os.pread(self.stderr.fileno(), 4096, 0)

    def send(self, method, params, request_id=None):
        data = {"jsonrpc": "2.0", "method": method, "params": params}
        if request_id is not None:
            data["id"] = request_id
        body = memoryview((json.dumps(data) + "\n").encode())
        pipe = self.process.stdin.fileno()
        deadline = time.monotonic() + 15
        while body:
            self.assertTrue(select.select([], [pipe], [], max(0, deadline - time.monotonic()))[1],
                            self.diagnostic())
            try:
                body = body[os.write(pipe, body[:4096]):]
            except BlockingIOError:
                continue

    def result(self, request_id, timeout=20):
        pipe = self.process.stdout.fileno()
        deadline = time.monotonic() + timeout
        while b"\n" not in self.buffer:
            self.assertTrue(select.select([pipe], [], [], max(0, deadline - time.monotonic()))[0],
                            self.diagnostic())
            chunk = os.read(pipe, 65536)
            self.assertTrue(chunk, self.diagnostic())
            self.buffer += chunk
        line, self.buffer = self.buffer.split(b"\n", 1)
        reply = json.loads(line)
        self.assertEqual(reply["id"], request_id, reply)
        self.assertIn("result", reply)
        return reply["result"]

    def call(self, tool="prepare_graph_snapshot", **kwargs):
        if tool == "prepare_graph_snapshot":
            kwargs["revision"] = "HEAD"
        self.send("tools/call", {"name": tool, "arguments": {"project": str(self.root), **kwargs}}, 2)

    def wait_for(self, marker):
        deadline = time.monotonic() + 15
        while not (self.root / marker).exists():
            if time.monotonic() >= deadline:
                self.fail(f"Missing {marker} marker, stderr {self.diagnostic()!r}")
            time.sleep(0.01)

    def stopped(self, name):
        self.wait_for(name)
        deadline = time.monotonic() + 15
        while self.running(name):
            if time.monotonic() >= deadline:
                self.fail(f"Owned {name} survived shutdown")
            time.sleep(0.01)
        if name == "leader":
            pid = int((self.root / name).read_text())
            while time.monotonic() < deadline:
                try:
                    os.kill(pid, 0)
                except ProcessLookupError:
                    return
                time.sleep(0.01)
            self.fail("CLI was not reaped")

    def ping(self):
        self.send("ping", {}, 3)
        self.assertEqual(self.result(3), {})

    def failure(self, code="cli_transport_error", timeout=20):
        reply = self.result(2, timeout)
        self.assertTrue(reply["isError"])
        body = reply["structuredContent"]
        self.assertEqual(body["error"]["code"], code, body)
        self.stopped("leader")
        self.ping()
        return body

    def cancel(self, detached=False):
        self.send("notifications/cancelled", {"requestId": 2, "reason": "fault test"})
        self.stopped("leader")
        if detached:
            self.stopped("child")
        self.ping()  # next response must be 3, never the cancelled request
        self.process.stdin.close()
        self.process.wait(timeout=15)
        self.assertTrue(select.select([self.process.stdout], [], [], 5)[0])
        self.assertEqual(self.buffer + os.read(self.process.stdout.fileno(), 1), b"")

    def test_capabilities_deadline(self):
        """Only a live hanging peer proves startup enforces the negotiated deadline."""
        self.start_process("deadline")
        self.wait_for("leader")
        self.assertNotEqual(self.process.wait(timeout=25), 0)
        self.stopped("leader")
        self.assertIn(b"timed out", self.diagnostic())
        self.assertTrue(select.select([self.process.stdout], [], [], 5)[0])
        self.assertEqual(os.read(self.process.stdout.fileno(), 1), b"")

    def test_cancel_blocked_write(self):
        """A saturated child stdin must not prevent the session reading cancellation."""
        self.launch("blocked")
        self.call("graph_section", selection={"kind": "neighborhood", "direction": "Both",
                  "depth": 1, "symbols": [str(i) + "s" * 8192 for i in range(200)]})
        self.wait_for("writing")
        self.cancel()

    def test_drop_client(self):
        """A client EOF must reap the active child without a cancellation message."""
        self.launch("hung")
        self.call("graph_status")
        self.wait_for("waiting")
        self.process.stdin.close()
        self.process.wait(timeout=15)
        self.stopped("leader")

    def test_stderr_before_hello(self):
        """A pipe full of stderr must not stall analysis protocol negotiation."""
        self.launch("stderr")
        self.call()
        body = self.failure("failed")
        self.assertEqual(body["error"]["message"], "probe failure")
        self.assertIn("independently grouped descendants cannot be confirmed stopped",
                      body["cleanup_diagnostic"])
        self.assertTrue((self.root / "received").exists())

    def test_oversized_reply(self):
        """A still-open stdout pipe must be bounded while receiving the stream."""
        self.launch("oversized")
        self.call("graph_status")
        self.assertIn("32 MiB", self.failure(timeout=55)["error"]["message"])

    def test_invalid_hello(self):
        """Do not transmit a mutation before validating the peer's handshake."""
        self.launch("invalid")
        self.call()
        self.assertIn("Incompatible CLI analysis protocol hello", self.failure()["error"]["message"])
        self.assertFalse((self.root / "leaked").exists())

    def test_abrupt_exit(self):
        """After unexpected analysis exit the adapter must disclose cleanup uncertainty."""
        self.launch("abrupt")
        self.call()
        body = self.failure()
        self.stopped("child")
        self.assertTrue((self.root / "received").exists())
        self.assertIn("independently grouped descendants cannot be confirmed stopped",
                      body["error"]["message"])

    def test_cancel_detached_child(self):
        """Capture a new session before cooperative shutdown, even with no ps in PATH."""
        self.launch("detach")
        self.call()
        self.wait_for("detached")
        self.cancel(detached=True)
        self.assertEqual((self.root / "shutdown").read_bytes(), b"")


if __name__ == "__main__" and sys.argv[1:2] == ["--fault"]:
    fault(Path(sys.argv[2]), sys.argv[3], sys.argv[4])
