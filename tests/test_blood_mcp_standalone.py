"""Only the actual published installer can prove standalone ownership and rollback safety."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from verification.blood_linkage import inspect_binary
from verification.blood_consumers import digest


class StandaloneMcp(unittest.TestCase):
    def test_isolated_upgrade_and_removal(self):
        build = Path(os.environ['CARGO_TARGET_DIR'])
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            source = folder / 'Relocated adapter'
            shutil.copytree(build / 'blood-mcp', source)
            prefix = folder / 'Tools with spaces'
            link = prefix / 'bin/codecallnavigator-mcp'
            link.parent.mkdir(parents=True)
            sentinel = link.with_name('unrelated')
            sentinel.write_text('leave me')
            command = [sys.executable, source / 'install.py', '--prefix', prefix]

            def install(*flags, success=True):
                result = subprocess.run([*command, *flags], cwd=folder, capture_output=True, timeout=30)
                self.assertEqual(result.returncode == 0, success, result.stderr)

            link.write_text('unmanaged')
            install(success=False)
            self.assertEqual(link.read_text(), 'unmanaged')
            link.unlink()
            install()
            updated = (source / 'README.md').read_text() + '\nUpgrade verification\n'
            (source / 'README.md').write_text(updated)
            install()
            self.assertTrue(link.is_symlink())
            installed = link.resolve(strict=True)
            self.assertTrue(installed.is_relative_to(prefix.resolve()))
            self.assertEqual(digest(installed), digest(build / 'packaged/mcp'))
            inspect_binary(installed)
            root = installed.parents[1]
            self.assertFalse((root / 'Resources').exists())
            self.assertEqual((root / 'README.md').read_text(), updated)
            extra = root / 'unrelated'
            extra.write_text('leave me')
            install('--remove', success=False)
            self.assertEqual(extra.read_text(), 'leave me')
            extra.unlink()
            (root / 'README.md').write_text('local edit')
            install(success=False)
            self.assertEqual((root / 'README.md').read_text(), 'local edit')
            (root / 'README.md').write_text(updated)
            for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md', 'README.md', 'PROTOCOL.md',
                         'notices/Blood/LICENSE', 'notices/Blood/UNICODE-LICENSE.txt',
                         'notices/Blood/THIRD-PARTY-NOTICES.md', 'notices/Blood/package.lock'):
                self.assertGreater((root / name).stat().st_size, 0)
            self.assertIn('jsonrpc', json.dumps(json.loads((root / 'notices/jsonrpc.json').read_text())))
            source.rename(folder / 'Moved again')
            result = subprocess.check_output(['codecallnavigator-mcp', '--version'], cwd=folder,
                                             env={'PATH': str(link.parent)}, timeout=10)
            self.assertIn(b'codecallnavigator-mcp', result)
            command[1] = folder / 'Moved again/install.py'
            install('--remove')
            self.assertFalse(os.path.lexists(link))
            self.assertFalse(root.exists())
            self.assertEqual(sentinel.read_text(), 'leave me')
