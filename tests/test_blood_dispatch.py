"""Only a real Roslyn solution and TS compiler can establish application and receiver identity."""
from pathlib import Path
import shutil
import subprocess
import unittest

from blood_inference import InferenceFixture, ROOT, target


MEDIATR = 'codecallnavigator.mediatr.v1'
BOUNDARY = 'codecallnavigator.boundary.v1'
CLIENT = """export function loadItems() { return fetch('/api/items'); }
export function collision() { return fetch('/api/items/CASEONLY'); }
export function constrained() { return fetch('/api/items/constraint/42'); }
export function ordered() { return fetch('/api/items/ordered'); }
export function pretend() { return fetch('/pretend'); }
export function shadow(fetch: (path: string) => string) { return fetch('/api/items'); }
"""


def name(node):
    return node['container'] + '.' + node['label']


class DispatchInference(InferenceFixture, unittest.TestCase):
    def solution(self):
        directory = self.project / 'api'
        shutil.copytree(ROOT / 'fixtures/mediatr-dispatch', directory,
                        ignore=shutil.ignore_patterns('obj', 'bin', '.codecallnavigator'))
        # This registered handler has no exact request dispatch. Registration
        # and a derived request alone must never create an invocation.
        self.write('api/AppA/Registration.cs', """using DispatchContracts;
using MediatR;
using Microsoft.Extensions.DependencyInjection;
namespace DispatchAppA;
public static class Registration {
    public static void Register(IServiceCollection services) {
        services.AddTransient<IRequestHandler<BaseRequest, int>, BaseRequestHandler>();
    }
}
""")
        dotnet = Path(shutil.which('dotnet')).resolve()
        self.env.update(DOTNET_ROOT=str(dotnet.parent), DOTNET_NOLOGO='1',
                        DOTNET_CLI_TELEMETRY_OPTOUT='1', DOTNET_CLI_WORKLOAD_UPDATE_NOTIFY_DISABLE='1',
                        DOTNET_CLI_USE_MSBUILD_SERVER='0', MSBUILDDISABLENODEREUSE='1',
                        UseSharedCompilation='false', NuGetAudit='false')
        solution = directory / 'MediatRDispatch.sln'
        restore = subprocess.run([dotnet, 'restore', solution, '--locked-mode', '--ignore-failed-sources',
                                  '-p:NuGetAudit=false'], cwd=directory, env=self.env,
                                 capture_output=True, timeout=180, text=True)
        self.assertEqual(restore.returncode, 0, (restore.stdout[-2000:], restore.stderr[-2000:]))
        return target('solution', 'csharp', solution)

    def scope(self, *applications):
        servers = ', '.join('{target: api/MediatRDispatch.sln, application: ' + app + '}'
                            for app in applications)
        self.write('.codecallnavigator/boundaries.yml',
                   f'version: 1\nhttp:\n  - client: web/tsconfig.json\n    servers: [{servers}]\n')

    def check_dispatch(self, graph):
        nodes = graph['nodes']
        entries = set(graph['entry_points']['framework_entries'])
        handlers = {name(n) for n in nodes if n['id'] in entries and name(n).endswith('.Handle')}
        self.assertEqual(len(handlers), 7)
        self.assertIn('DispatchAppA.BaseRequestHandler.Handle', handlers)
        self.assertTrue(any(name(n) == 'DispatchAppA.Registration.Register' for n in nodes))
        edges = [e for e in graph['edges'] if e['provenance'] == MEDIATR]
        expected = {
            ('DispatchAppA.Dispatch.' + caller, 'DispatchAppA.PingHandler.Handle')
            for caller in ('SendPing', 'Conditional', 'NamedArguments', 'Invoke')
        }
        expected.update({
            ('DispatchAppA.Dispatch.SendReset',
             'DispatchAppA.ResetHandler.MediatR.IRequestHandler<DispatchContracts.Reset>.Handle'),
            ('DispatchAppA.Dispatch.PublishChanged', 'DispatchAppA.FirstChangedHandler.Handle'),
            ('DispatchAppA.Dispatch.PublishChanged', 'DispatchAppA.ChangedHandlerBase.Handle'),
            ('DispatchAppB.Dispatch.SendPing', 'DispatchAppB.PingHandler.Handle'),
            ('DispatchAppB.Dispatch.PublishChanged', 'DispatchAppB.ChangedHandler.Handle'),
        })
        self.assertCountEqual([(name(nodes[e['from']]), name(nodes[e['to']])) for e in edges], expected)
        for edge in edges:
            caller, handler = nodes[edge['from']], nodes[edge['to']]
            self.assertEqual((edge['kind'], edge['certainty'], edge['count']), ('call', 'possible', 1))
            fact, = edge['evidence']
            operation = 'Publish' if caller['label'] == 'PublishChanged' else 'Send'
            self.assertEqual(fact['rule'], 'codecallnavigator.mediatr:' + operation.lower())
            self.assertEqual((fact['version'], fact['semantics']), (1, 'possible-invocation'))
            self.assertIsNone(fact.get('registration'))
            self.assertEqual(fact['invocation']['file'], caller['file'])
            self.assertGreater(fact['invocation']['line'], 0)
            self.assertIn(handler['id'], fact['supporting_symbols'])
            qualifiers = fact['qualifiers']
            self.assertEqual(qualifiers['mediatr.operation'], operation)
            self.assertEqual(qualifiers['mediatr.completion'], 'task')
            for value in qualifiers.values():
                self.assertNotRegex(value, r'(Version|Culture|PublicKeyToken)=')
            if caller['label'] == 'Conditional':
                self.assertEqual(qualifiers['mediatr.direct_await'], 'true')
                self.assertEqual(qualifiers['mediatr.conditional_context'], 'true')
        deferred = [d for d in graph['diagnostics'] if d.startswith('MediatR dispatch deferred')]
        self.assertEqual(len(deferred), 6)
        self.assertTrue(any('anonymous callable has no native identity' in d for d in deferred))

    def check_routes(self, graph):
        routes = [r for r in graph['boundaries']['routes'] if r['framework'] == 'aspnet']
        self.assertEqual(len(routes), 18)
        entries = set(graph['entry_points']['framework_entries'])
        for route in routes:
            if route.get('symbol'):
                self.assertIn(route['symbol'], entries)
            self.assertNotRegex(route.get('path') or '', r'pretend|excluded|/(hidden|generic|private|static)$')
        shared = [r for r in routes if r.get('path') == '/api/items' and r['methods'] == ['GET']]
        self.assertCountEqual([r['application'] for r in shared], ['AppA', 'AppB'])
        return next(r for r in shared if r['application'] == 'AppA')

    def check_client(self, graph, selected):
        route = self.check_routes(graph)
        nodes = graph['nodes']
        caller, = [n for n in nodes if n['label'] == 'loadItems']
        uses = [u for u in graph['boundaries']['uses'] if u['build'] == caller['build']]
        self.assertEqual(len(uses), 5)
        usage, = [u for u in uses if u['symbol'] == caller['id']]
        flow = self.paired(dict(kind='flow', symbol=caller['id']))
        call, = [c for step in flow['chart']['steps'] for c in step['calls'] if c['span'] == usage['site']['span']]
        span = call['span']
        self.assertEqual(flow['source']['content'].encode()[span['start']:span['end']], b"fetch('/api/items')")
        targets = [t for t in call['targets'] if t['provenance'] == BOUNDARY]
        edges = [e for e in graph['edges'] if e['provenance'] == BOUNDARY]
        if not selected:
            self.assertEqual((targets, edges), ([], []))
            self.assertTrue(any(message.startswith('http boundary unresolved at ') and
                                '/web/src/client.ts:1:' in message for message in graph['diagnostics']))
            return
        edge, = edges
        self.assertEqual((edge['kind'], edge['certainty'], edge['count']), ('http', 'possible', 1))
        self.assertEqual((nodes[edge['from']]['id'], nodes[edge['to']]['id']), (caller['id'], route['symbol']))
        self.assertEqual(targets, [dict(kind='http', symbol=route['symbol'], certainty='possible', provenance=BOUNDARY)])
        fact, = edge['evidence']
        self.assertEqual(fact['invocation'], usage['site'])
        self.assertEqual(fact['registration'], route['site'])
        self.assertEqual(fact['qualifiers']['boundary.framework'], 'aspnet')
        self.assertEqual(fact['channel'], 'GET /api/items')
        self.assertCountEqual(fact['supporting_symbols'], [caller['id'], route['symbol']])

    def test_scoped_dispatch_and_http_flows(self):
        # Reuse the same stores so the ambiguous result must be invalidated
        # when only the deployment policy changes.
        targets = [self.solution(), self.web(CLIENT)]
        self.scope('AppA', 'AppB')
        self.analyze(targets)
        graph = self.paired(dict(kind='snapshot'))
        self.check_dispatch(graph)
        self.check_client(graph, False)
        self.scope('AppA')
        self.analyze(targets)
        graph = self.paired(dict(kind='snapshot'))
        self.check_dispatch(graph)
        self.check_client(graph, True)
