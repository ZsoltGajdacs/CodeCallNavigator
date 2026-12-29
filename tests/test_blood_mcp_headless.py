"""Exercise the standalone pair without a Rust application or a checkout on PATH."""
import json
import os
import re
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
from agent_journeys import fixture


class Headless:
    def setUp(self):
        work = tempfile.TemporaryDirectory(prefix='headless-')
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.build = Path(os.environ['CARGO_TARGET_DIR']).resolve()
        self.project = self.root / 'sample project'
        self.project.mkdir()
        fixture(self.project, Path(os.environ['CODECALLNAVIGATOR_TS_NODE_MODULES']).resolve(strict=True))
        self.library = self.root / 'library'
        runtime = self.root / 'runtime'
        runtime.mkdir()
        for tool in ('git', 'node'):
            (runtime / tool).symlink_to(shutil.which(tool))
        cli = self.build / 'blood-cli/bin'
        mcp = self.build / 'blood-mcp/bin'
        path = os.pathsep.join(map(str, (mcp, cli, runtime)))
        for folder, name in ((mcp, 'codecallnavigator-mcp'), (cli, 'ccnavigator'),
                             (cli, 'codecallnavigator-engine')):
            self.assertEqual(shutil.which(name, path=path), str(folder / name))
            self.assertTrue((folder / name).resolve(strict=True).is_relative_to(folder.parent))
        self.env = dict(PATH=path, HOME=str(self.root), TMPDIR=str(self.root),
                        GIT_CONFIG_NOSYSTEM='1', GIT_TERMINAL_PROMPT='0',
                        CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.library))


class HeadlessNotices(unittest.TestCase):
    def test_paired_source_and_notices(self):
        build = Path(os.environ['CARGO_TARGET_DIR']).resolve()
        adapter = build / 'blood-mcp'
        engine = build / 'blood-cli/Resources/Licenses'
        for notice in (adapter / 'LICENSE', engine / 'CodeCallNavigator-AGPL-3.0.txt'):
            self.assertEqual(notice.read_bytes(), (ROOT / 'LICENSE').read_bytes())
        lock = (ROOT / 'blood/package.lock').read_bytes()
        for folder in (engine, adapter / 'notices'):
            self.assertEqual((folder / 'Blood/package.lock').read_bytes(), lock)
            for name in ('LICENSE', 'THIRD-PARTY-NOTICES.md', 'UNICODE-LICENSE.txt'):
                self.assertGreater((folder / 'Blood' / name).stat().st_size, 0)
        rpc = json.loads((adapter / 'notices/jsonrpc.json').read_text())
        self.assertEqual((rpc['path'], rpc['license_file']), ('pkg/jsonrpc', 'Blood/LICENSE'))
        self.assertEqual((rpc['name'], rpc['license']), ('jsonrpc', 'MIT'))
        pins = [dict(re.findall(r'(\w+):\s*"([^"]+)"', item))
                for item in re.findall(r'LockedDep\s*\{([^{}]*)\}', lock.decode())]
        pin, = [item for item in pins if item['name'] == 'jsonrpc']
        self.assertEqual(rpc, dict(pin, license='MIT', license_file='Blood/LICENSE'))
        for name in ('SQLite/LICENSE', 'zstd/LICENSE', 'rust/inventory.json'):
            self.assertGreater((engine / name).stat().st_size, 0)
