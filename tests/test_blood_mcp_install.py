"""Only the deployed launchers can prove quoting, runtime selection and replacement.

Use the real local installer up to catalog publication. Host registration belongs
to the user's agent, and isn't required to run the published stdio commands.
"""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
import zipfile

from agent_mcp import Client
import install_cli
import install_suite
import package_agent_integrations as plugins
from verification.blood_consumers import digest


ROOT = Path(__file__).resolve().parents[1]
MCP = install_suite.MCP


def unpack_plugin(archives, host, stage):
    archive = archives / f'{host.package}.zip'
    if sys.platform == 'darwin':
        shutil.copy2(archive, stage / archive.name)
        return install_suite.unpack_catalog(stage, host)
    # The release installer uses macOS ditto. For portable verification use
    # the identically packaged directory after checking each ZIP member.
    package = archives / host.package
    names = set()
    with zipfile.ZipFile(archive) as contents:
        for item in contents.infolist():
            install_suite.check_zip_member(item, {host.package}, names)
            file = archives / item.filename
            mode = (item.external_attr >> 16) & 0o777
            if contents.read(item) != file.read_bytes() or mode != (file.stat().st_mode & 0o777):
                raise AssertionError(f'Plugin archive differs from distribution: {item.filename}')
    expected = {path.relative_to(archives) for path in package.rglob('*') if path.is_file()}
    if names != expected:
        raise AssertionError('Plugin archive is incomplete')
    return shutil.copytree(package, stage / host.package)


class BloodMcpInstall(unittest.TestCase):
    def setUp(self):
        build = Path(os.environ['CARGO_TARGET_DIR']).resolve()
        self.engine = build / 'blood-cli'
        self.adapter = build / 'blood-mcp'
        temporary = tempfile.TemporaryDirectory(prefix='isolated MCP installation ', dir=build)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.prefix = self.root / 'suite runtime'
        self.runtime = install_suite.runtime_paths(self.prefix)
        self.catalogs = self.root / 'local marketplaces'
        self.archives = self.root / 'plugin archives'
        self.projects = {}
        for folder in ('first workspace', 'second workspace'):
            project = self.root / folder
            config = project / folder / 'tsconfig.json'
            config.parent.mkdir(parents=True)
            config.write_text('{"files":["entry.ts"]}')
            config.with_name('entry.ts').write_text('export const answer = 42;\n')
            self.projects[project] = config
        self.env = {'HOME': str(self.root), 'PATH': os.defpath, 'TMPDIR': str(self.root),
                    'CODECALLNAVIGATOR_GRAPH_LIBRARY': str(self.root / 'graph library')}

    def check_projects(self, command, environment):
        with Client(command, environment, project=next(iter(self.projects))) as client:
            for project, config in self.projects.items():
                args = {'project': str(project)}
                builds = client.call('switch-project', 'discover_builds', args)
                self.assertEqual([row['path'] for row in builds['targets']], [str(config)])
                client.call('read-only', 'graph_status', args, error='graph_missing')

    def check_runtime(self, package):
        install_suite.require_owned_runtime(self.prefix)
        self.assertEqual(self.runtime.cli.resolve(), package / 'bin/ccnavigator')
        self.assertEqual(digest(self.runtime.cli), digest(self.engine / 'bin/ccnavigator'))
        self.assertEqual(digest(self.runtime.mcp), digest(self.adapter / 'bin' / MCP))
        metadata = package / 'MCP'
        for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md', 'README.md', 'PROTOCOL.md'):
            self.assertGreater((metadata / name).stat().st_size, 0)
            self.assertEqual(digest(metadata / name), digest(self.adapter / name))
        self.assertEqual(digest(metadata / 'LICENSE'), digest(ROOT / 'LICENSE'))
        notice = metadata / 'notices/jsonrpc.json'
        self.assertEqual(digest(notice), digest(self.adapter / 'notices/jsonrpc.json'))
        dependency = json.loads(notice.read_text())
        self.assertEqual(dependency['name'], 'jsonrpc')
        self.assertEqual(dependency['license_file'], 'Blood/LICENSE')
        for sdk in (metadata / 'notices/Blood', package / 'Resources/Licenses/Blood'):
            for name in ('LICENSE', 'THIRD-PARTY-NOTICES.md', 'UNICODE-LICENSE.txt'):
                self.assertGreater((sdk / name).stat().st_size, 0)
            self.assertEqual(digest(sdk / 'package.lock'), digest(ROOT / 'blood/package.lock'))

    def publish_plugin(self, host, stage, release):
        source = unpack_plugin(self.archives, host, stage)
        destination = self.catalogs / host.key
        install_suite.prepare_catalog(host, source, release, self.runtime)
        install_suite.publish_catalog(source, destination)
        install_suite.require_owned_catalog(destination)
        self.assertFalse((destination / 'obsolete').exists())
        manifest = json.loads((destination / host.manifest).read_text())
        self.assertTrue(manifest['version'].endswith(f'+release.{release}'))
        plugins.validate_catalog(host.key, json.loads((destination / host.catalog).read_text()))
        self.assertEqual(digest(destination / 'LICENSE'), digest(ROOT / 'LICENSE'))
        for skill in plugins.SKILLS:
            self.assertEqual((destination / plugins.skill_path(skill)).read_bytes(), plugins.wrapper(ROOT, skill))
        config = json.loads((destination / host.mcp_config).read_text())
        server = config['mcpServers']['codecallnavigator']
        self.assertEqual(server['type'], 'stdio')
        command = [server['command'], *server['args']]
        if host.key == 'codex':
            self.assertEqual(command, ['./launch-mcp', str(self.runtime.mcp), str(self.runtime.cli)])
            command[0] = str(destination / command[0])
        else:
            self.assertEqual(command, [str(self.runtime.mcp), '--engine', str(self.runtime.cli)])
        self.check_projects(command, self.env)

    def test_isolated_runtime_and_both_catalogs_upgrade_switch_projects_and_remove(self):
        # Both standalone packages stay in place as the pre-existing PATH choice.
        separate = self.env | {'PATH': os.pathsep.join([str(self.adapter / 'bin'),
                                                        str(self.engine / 'bin'), os.defpath])}
        self.check_projects([MCP, '--engine', 'ccnavigator'], separate)
        plugins.build(ROOT, plugins.HOSTS, self.archives)
        # Resource validation rejects multiple hard links. Keep the shared
        # input package unchanged for concurrent consumers.
        source = shutil.copytree(self.engine, self.root / 'combined source', symlinks=True)
        install_suite.combine_runtime(source, self.adapter)
        package = self.prefix / 'share' / install_cli.PACKAGE
        for release in (1, 2):
            stage = self.root / f'update {release}'
            stage.mkdir()
            install_suite.install_runtime(source, self.prefix)
            self.check_runtime(package)
            self.assertFalse((package / 'obsolete').exists())
            for host in install_suite.HOSTS.values():
                self.publish_plugin(host, stage, release)
            if release == 1:
                for folder in (package, *self.catalogs.iterdir()):
                    (folder / 'obsolete').touch()
        # The documented removal is directory-based. Only test-owned,
        # receipt-checked locations are removed, without invoking either host.
        for host in install_suite.HOSTS.values():
            destination = self.catalogs / host.key
            install_suite.require_owned_catalog(destination)
            shutil.rmtree(destination)
        install_suite.require_owned_runtime(self.prefix)
        shutil.rmtree(self.prefix)
        self.assertFalse(self.runtime.cli.exists())
        self.assertFalse(self.runtime.mcp.exists())
        self.assertFalse(any(self.catalogs.iterdir()))
        self.check_projects([MCP, '--engine', 'ccnavigator'], separate)
