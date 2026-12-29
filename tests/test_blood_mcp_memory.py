"""Measure concurrent RSS of an installed MCP, CLI and TypeScript compiler in one session."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
from agent_mcp import Client
from test_blood_mcp_headless import Headless


def tree_sample(pid):
    # Both Darwin and Linux ps report RSS in KiB. PPID follows workers
    # across process groups, and the sampler itself stays outside the tree.
    output = subprocess.run(['/bin/ps', '-A', '-o', 'pid=,ppid=,rss='], check=True,
                            capture_output=True, timeout=5).stdout
    children = {}
    memory = {}
    for line in output.splitlines():
        child, parent, rss = map(int, line.split())
        memory[child] = rss
        children.setdefault(parent, []).append(child)
    root = memory[pid]
    family = {pid}
    frontier = [pid]
    depth = 0
    while frontier:
        frontier = [child for parent in frontier for child in children.get(parent, ())
                    if child not in family]
        if frontier:
            family.update(frontier)
            depth += 1
    total = sum(memory[child] for child in family)
    return dict(adapter_kib=root, descendants_kib=total - root, tree_kib=total,
                descendants=len(family) - 1, depth=depth)


def sample_until(pid, done):
    # Report one simultaneous peak sample, not the sum of separate process
    # high-water marks. RSS may double-count shared pages and miss short spikes.
    samples = []
    while True:
        samples.append(tree_sample(pid))
        if done.wait(0.01):
            break
    return dict(samples=len(samples), peak=max(samples, key=lambda row: row['tree_kib']),
                max_depth=max(row['depth'] for row in samples),
                max_descendants=max(row['descendants'] for row in samples),
                peak_adapter_kib=max(row['adapter_kib'] for row in samples))


class BloodMcpMemory(Headless, unittest.TestCase):
    def measure(self, pair, command, env):
        with ThreadPoolExecutor(max_workers=1) as pool, ExitStack() as stack:
            for phase in ('cold', 'warm'):
                started = time.monotonic_ns()
                if phase == 'cold':
                    client = Client(command, env, project=self.project)
                done = threading.Event()
                observations = pool.submit(sample_until, client.process.pid, done)
                try:
                    if phase == 'cold':
                        stack.enter_context(client)
                    ready = time.monotonic_ns()
                    refresh = client.call(phase, 'refresh_graph', {})
                    published = time.monotonic_ns()
                    generation = refresh['generation']
                    self.assertTrue(generation)
                    status = client.call(phase, 'graph_status', {'expected_generation': generation})
                    finished = time.monotonic_ns()
                    self.assertEqual(status['generation'], generation)
                    self.assertGreater(status['result']['nodes'], 0)
                finally:
                    done.set()
                record = observations.result()
                self.assertGreaterEqual(record['max_depth'], 2, record)
                self.assertGreater(record['peak']['descendants_kib'], 0, record)
                record.update(pair=pair, phase=phase, elapsed_ms=(finished-started)/1e6,
                              startup_ms=(ready-started)/1e6 if phase == 'cold' else None,
                              refresh_ms=(published-ready)/1e6, status_ms=(finished-published)/1e6,
                              adapter_after_status_kib=tree_sample(client.process.pid)['adapter_kib'])
                print('MCP_TREE_RSS ' + json.dumps(record, sort_keys=True), flush=True)

    def test_session_memory(self):
        """Only live refreshes capture simultaneous adapter, engine and compiler allocations."""
        self.assertFalse(self.library.exists())
        self.measure('blood', ['codecallnavigator-mcp', '--engine', 'ccnavigator'], self.env)
        if reference := os.environ.get('CODECALLNAVIGATOR_TEST_RUST_MCP'):
            library = self.root / 'rust-memory-library'
            self.assertFalse(library.exists())
            env = dict(self.env, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(library),
                       CODECALLNAVIGATOR_RESOURCES=str(ROOT))
            self.measure('rust', [reference, '--engine', str(self.build / 'release/codecallnavigator-engine')], env)
