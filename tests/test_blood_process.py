"""Real pipes and kernel process identities cannot be tested with in-memory jobs."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest


def worker(script, *args):
    return [sys.executable, "-c", script, *args]


class EngineProcesses(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.probe = Path(os.environ["CARGO_TARGET_DIR"]) / "cold/probe"

    def start(self, commands, *, timeout=5000, cancel=60000, protocol=False, watch=False, tool="direct",
              limit=1048576):
        request = dict(commands=commands, cwd=str(self.root), timeout=timeout, cancel=cancel,
                       protocol=protocol, watch=watch, tool=tool, limit=limit)
        child = subprocess.Popen([self.probe], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE, env=dict(os.environ, CCN_PROCESS_PROBE=json.dumps(request)))
        self.addCleanup(self.finish, child)
        return child

    def finish(self, process):
        if process.poll() is None:
            process.kill()
            process.wait(timeout=5)
        for stream in (process.stdin, process.stdout, process.stderr):
            stream.close()

    def result(self, process):
        output, error = process.communicate(timeout=15)
        self.assertEqual(process.returncode, 0, error)
        return json.loads(output)

    def test_pipes_and_schedule(self):
        one = worker("import sys,os;assert not sys.stdin.read();sys.stderr.write('e'*200000);"
                     "sys.stdout.write('o'*200000);open('first','w').close()")
        two = worker("import os;assert os.path.exists('first');print('done')")
        out = self.result(self.start([one, two]))
        self.assertEqual(out["outputs"], ["o"*200000, "done\n"])
        self.assertEqual(out["diagnostics"], ["e"*4000, ""])
        self.assertEqual(out["workers"], max(1, out["cpus"] // 2))
        workers = out["workers"]
        args = worker("import sys;print(' '.join(sys.argv[1:]))")
        env = worker("import os;print(os.environ['DOTNET_PROCESSOR_COUNT'])")
        self.assertEqual(self.result(self.start([args], tool="gradle"))["outputs"],
                         [f"--parallel --max-workers {workers}\n"])
        self.assertEqual(self.result(self.start([env], tool="dotnet"))["outputs"], [f"{workers}\n"])
        duplex = worker("import sys;sys.stdout.write('a'*200000);sys.stdout.flush();"
                        "sys.stderr.write('e'*200000);print(len(sys.stdin.read()))")
        self.assertEqual(self.result(self.start([duplex], protocol=True))["outputs"],
                         ["a"*200000+"200000\n"])
        early = self.result(self.start([worker("import os;os.close(0)")], protocol=True))
        self.assertIn("pipe", early["error"])
        limited = self.result(self.start([worker("print('larger than limit')")], limit=8))
        self.assertIn("limit", limited["error"])
        self.assertNotIn("outputs", limited)
        failed = self.result(self.start([two, worker("import sys;sys.stderr.write('reason');sys.exit(9)")]))
        self.assertIn("reason", failed["error"])
        self.assertNotIn("outputs", failed)

        # A shell can exit with its descendants still holding both output pipes.
        inherited = worker("import subprocess,sys;"
                           "print(subprocess.Popen([sys.executable,'-c','import time;time.sleep(15)']).pid)")
        pid = int(self.result(self.start([inherited]))["outputs"][0])
        with self.assertRaises(ProcessLookupError):
            os.kill(pid, 0)

    def test_cancel_deadline_and_disconnect(self):
        sentinel = self.root / "should-not-run"
        forbidden = worker("open('should-not-run','w').close()")
        for timeout, cancel, reason in [(0, 0, "cancel"), (0, 5000, "deadline")]:
            result = self.result(self.start([forbidden], timeout=timeout, cancel=cancel))
            self.assertIn(reason, result["error"].lower())
            self.assertFalse(sentinel.exists())
        busy = worker("import os,subprocess,sys,time; p=subprocess.Popen([sys.executable,'-c',"
                      "'import signal,time;signal.signal(signal.SIGTERM,signal.SIG_IGN);time.sleep(20)'],"
                      "preexec_fn=os.setpgrp);open('owned','w').write(f'{os.getpid()} {p.pid}');"
                      "exec('while True: pass')")
        with subprocess.Popen(worker("import time;time.sleep(25)")) as unrelated:
            try:
                for reason in ("cancel", "deadline", "disconnect"):
                    path = self.root/"owned"
                    path.unlink(missing_ok=True)
                    process = self.start([busy, forbidden], watch=reason=="disconnect",
                                         cancel=750 if reason=="cancel" else 60000,
                                         timeout=750 if reason=="deadline" else 5000)
                    until = time.monotonic()+3
                    while not path.exists() and time.monotonic()<until:
                        time.sleep(.02)
                    time.sleep(.15)
                    pids = list(map(int, path.read_text().split()))
                    self.assertEqual(len(pids), 2)
                    result = self.result(process)
                    self.assertIn(reason, result["error"].lower())
                    self.assertNotIn("unverified", result["error"].lower())
                    self.assertNotIn("outputs", result)
                    self.assertFalse(sentinel.exists())
                    self.assertIsNone(unrelated.poll())
                    for pid in pids:
                        with self.assertRaises(ProcessLookupError):
                            os.kill(pid, 0)
            finally:
                unrelated.terminate()

        # A new session cannot be killed via the leader's process group.
        # Keep the parent around for observation and let it exit normally.
        detached = worker("import subprocess,sys,time;"
                          "p=subprocess.Popen([sys.executable,'-c','import time;time.sleep(15)'],"
                          "start_new_session=True);print(p.pid,flush=True);time.sleep(.6)")
        pid = int(self.result(self.start([detached]))["outputs"][0])
        with self.assertRaises(ProcessLookupError):
            os.kill(pid, 0)
