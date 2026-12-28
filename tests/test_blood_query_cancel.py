"""Signal cancellation while a real shared catalog lock prevents flow loading."""
import fcntl
import json
import select
import subprocess
import unittest

from blood_saved_query import SavedQuery


class QueryCancellation(SavedQuery, unittest.TestCase):
    def test_cancel_pending_load(self):
        generation = self.publish(self.graph())
        status = self.request(dict(kind='flow_resources', action='status'), generation)
        load = self.request(dict(kind='flow_resources', action='load'), generation)
        with subprocess.Popen([self.engine, 'query-session'], env=self.env, cwd=self.root,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as p:
            try:
                p.stdin.write(json.dumps(status).encode() + b'\n')
                p.stdin.flush()
                self.assertFalse(self.read_response(p)['result']['loaded'])
                with (self.library / 'library.lock').open('rb') as guard:
                    fcntl.flock(guard, fcntl.LOCK_EX)
                    p.stdin.write(json.dumps(load).encode() + b'\n')
                    p.stdin.flush()
                    self.assertFalse(select.select([p.stdout], [], [], .25)[0])
                    p.terminate()
                    reply = self.read_response(p)
                    self.assertEqual(reply['error']['code'], 'cancelled')
                    self.assertIsNone(reply['result'])
                    self.assertEqual(p.wait(timeout=5), 2)
            finally:
                if p.poll() is None:
                    p.kill()
        self.assertFalse(self.compare(status['query'], generation)['result']['loaded'])
