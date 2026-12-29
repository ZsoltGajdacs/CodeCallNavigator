"""Only installed process pairs exercise PATH lookup, negotiation and compiler-backed workflows."""
import os
from pathlib import Path
import shutil
import sys
import tempfile
from types import SimpleNamespace
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
import agent_cli
import agent_mcp_journeys as journeys


class InstalledClient(journeys.Client):
    """Keep the original initialization result for comparison with the installed reference."""

    def request(self, method, parameters):
        reply = super().request(method, parameters)
        if method == 'initialize':
            self.negotiation = reply
        return reply


class BloodMcpJourneys(unittest.TestCase):
    def setUp(self):
        build = Path(os.environ['CARGO_TARGET_DIR']).resolve()
        self.cli = build / 'blood-cli/bin'
        self.adapter = build / 'blood-mcp/bin'
        self.modules = Path(os.environ['CODECALLNAVIGATOR_TS_NODE_MODULES']).resolve(strict=True)
        self.path = os.pathsep.join([str(self.adapter), str(self.cli), os.environ['PATH']])
        for directory, name in [(self.adapter, 'codecallnavigator-mcp'),
                                (self.cli, 'ccnavigator'), (self.cli, 'codecallnavigator-engine')]:
            self.assertEqual(shutil.which(name, path=self.path), str(directory / name))
        self.env = {key: value for key, value in os.environ.items()
                    if not key.startswith(('CODECALLNAVIGATOR_', 'CCN_', 'BLOOD_', 'CARGO_'))}

    def check_expansion(self, client, project):
        # The shipped MCP supports a single function only. Exercise the real
        # expansion contract against that same saved generation through the CLI.
        symbol = next(row['arguments']['symbol'] for row in client.records
                      if row['scenario'] == 'function-flow')
        generation = client.call('pre-expansion', 'graph_status', {})['generation']
        client.call('unsupported-expansion', 'function_flow',
                    dict(symbol=symbol, expected_generation=generation, selections=[]),
                    error='invalid_arguments')
        cli = agent_cli.Client(project.engine, project.root, project.environment)
        request = dict(kind='flow_expansion', expansion_version=1, symbol=symbol, selections=[])
        collapsed = cli.query('collapsed', request, generation)['result']
        choices = [
            dict(caller=[], choice=dict(site=site, target=target))
            for origin, step in zip(collapsed['step_origins'], collapsed['chart']['steps'], strict=True)
            for site, call in zip(origin['calls'], step.get('calls', []), strict=True)
            for target in call['targets']
        ]
        self.assertEqual(len(choices), 1)
        expanded = cli.query('expand-leaf', dict(request, selections=choices), generation)['result']
        self.assertEqual([o['outcome']['kind'] for o in expanded['occurrences']], ['root', 'expanded'])
        self.assertEqual(expanded['occurrences'][1]['symbol'], choices[0]['choice']['target']['symbol'])

    def installed(self, adapter):
        with tempfile.TemporaryDirectory(prefix='installed-mcp-') as folder:
            root = Path(folder).resolve()
            project = root / 'sample project'
            project.mkdir()
            journeys.fixture(project, self.modules)
            library = root / 'library'
            env = dict(self.env, PATH=self.path, TMPDIR=str(root),
                       CARGO_HOME=str(root / 'cargo'), CARGO_NET_OFFLINE='true',
                       CODECALLNAVIGATOR_GRAPH_LIBRARY=str(library),
                       CODECALLNAVIGATOR_TEST_TYPESCRIPT_ROOT=str(self.modules / 'typescript'))
            fixture = journeys.Project(project, 'ccnavigator', env)
            with InstalledClient([adapter, '--engine', 'ccnavigator'], env, project=project) as client:
                catalog = client.request('tools/list', {})
                tools = {item['name']: item for item in catalog['tools']}
                self.assertEqual(len(tools), 22)
                self.assertEqual(len(catalog['tools']), len(tools))
                self.assertFalse(any('expan' in name for name in tools))
                self.assertNotIn('selections', tools['function_flow']['inputSchema']['properties'])
                self.assertTrue(client.negotiation['instructions'])
                journeys.protocol(client, fixture)
                self.assertTrue(fixture.manifest().resolve().is_relative_to(library))
                self.check_expansion(client, fixture)
                journeys.rust_protocol(client, fixture)
                generation = client.call('cargo-status', 'graph_status', {})['generation']
                scenarios = [(row['scenario'], row['tool'], row['response']['isError'])
                             for row in client.records]

            # Resolve the canonical executable explicitly against the same
            # package and store. A second client must observe the saved work.
            command = [adapter, '--engine', str(self.cli / 'codecallnavigator-engine')]
            with InstalledClient(command, env, project=project) as again:
                self.assertEqual(again.request('tools/list', {}), catalog)
                status = again.call('reopen', 'graph_status', dict(expected_generation=generation))
                self.assertEqual(status['generation'], generation)
            journeys.unavailable(SimpleNamespace(mcp=adapter), project, env)
            identity = client.negotiation.pop('serverInfo')
            self.assertTrue(identity['version'])
            self.assertEqual(identity['name'], 'codecallnavigator-mcp' if adapter == 'codecallnavigator-mcp' else 'rmcp')
            return client.negotiation, catalog, scenarios

    def test_installed_agent_journeys(self):
        """Compare real tool definitions in order, annotations, instructions and workflow outcomes."""
        installed = self.installed('codecallnavigator-mcp')
        reference = os.environ.get('CODECALLNAVIGATOR_TEST_RUST_MCP')
        if reference:
            self.assertTrue(Path(reference).is_absolute())
            self.assertEqual(installed, self.installed(reference))
