"""Cross-language inference and incremental cache parity need both real publishing engines."""
import subprocess
import unittest

from blood_inference import InferenceFixture, target
from test_blood_java import copy_sources


BOUNDARY = 'codecallnavigator.boundary.v1'
SPRING = 'codecallnavigator.spring.event.v1'
OBSERVER = 'codecallnavigator.observer.v1'
CALLABLE = 'codecallnavigator.callable.v1'
POLICY = '.codecallnavigator/boundaries.yml'


def relationships(graph, provenance):
    nodes = graph['nodes']
    return [(nodes[e['from']], nodes[e['to']], e) for e in graph['edges'] if e['provenance'] == provenance]


def calls(value):
    if isinstance(value, dict):
        if 'span' in value and 'targets' in value and 'label' in value:
            yield value
        for child in value.values():
            yield from calls(child)
    elif isinstance(value, list):
        for child in value:
            yield from calls(child)


class InferenceGraph(InferenceFixture, unittest.TestCase):
    def assert_sites(self, pairs):
        # A caller can contain multiple identical invocations. Matching just
        # the caller and target would miss a misplaced or duplicated flow site.
        flows = {}
        for caller, handler, edge in pairs:
            self.assertEqual(edge['certainty'], 'possible')
            self.assertEqual(len(edge['evidence']), edge['count'])
            self.assertGreater(edge['count'], 0)
            symbol = caller['id']
            if symbol not in flows:
                flows[symbol] = self.paired(dict(kind='flow', symbol=symbol))
            result = flows[symbol]
            self.assertEqual(result['function']['symbol'], symbol)
            content = result['source']['content'].encode()
            sites = set()
            for fact in edge['evidence']:
                site = fact['invocation']
                self.assertEqual(site['file'], caller['file'])
                span = site['span']
                start, end = span['start'], span['end']
                self.assertTrue(0 <= start < end <= len(content))
                self.assertEqual(content[:start].count(b'\n') + 1, site['line'])
                sites.add((start, end))
                if edge['provenance'] == SPRING:
                    self.assertIn(b'publishEvent(', content[start:end])
                    self.assertEqual(fact['registration']['file'], handler['file'])
                if edge['provenance'] == BOUNDARY:
                    self.assertEqual(fact['registration']['file'], handler['file'])
                    self.assertCountEqual(fact['supporting_symbols'], [symbol, handler['id']])
                for field in ('function', 'chart'):
                    matched = [t for call in calls(result[field]) if call['span'] == span
                               for t in call['targets'] if t['symbol'] == handler['id']
                               and t['provenance'] == edge['provenance']]
                    self.assertEqual(len(matched), 1, (field, caller['label'], handler['label'], span))
                    self.assertEqual(matched[0]['certainty'], edge['certainty'])
                    if edge['provenance'] == BOUNDARY:
                        self.assertEqual(matched[0]['kind'], edge['kind'])
            self.assertEqual(len(sites), edge['count'])

    def test_spring_events_and_http(self):
        # The Maven directory and the selected POM must resolve to one owner.
        # Neither server selection nor Java annotations alone connect web requests.
        api = self.project / 'api'
        copy_sources('spring-events', api)
        web = self.web("""
export function listItems() { return fetch('/api/items?sort=name'); }
export function getItem() { return fetch('/api/items/123'); }
export function createItem() { return fetch('/api/items', {method:'POST'}); }
export function ambiguous() { return fetch('/api/ambiguous'); }
export function constrained() { return fetch('/api/constrained'); }
export function pretendMapping() { return fetch('/api/pretend'); }
export function wrongVerb() { return fetch('/api/items', {method:'DELETE'}); }
export function dynamic(path:string) { return fetch(path); }
export function shadowed() { const fetch = (path:string) => path; return fetch('/api/items'); }
function invoke(callback: () => number) { return callback(); }
function leaf() { return 7; }
export function forward() { return invoke(leaf); }
""")
        targets = [web, target('maven', 'java', api)]
        self.analyze(targets)
        previous = self.paired(dict(kind='snapshot'))
        self.assertEqual(relationships(previous, BOUNDARY), [])
        self.write(POLICY, 'version: 1\nhttp:\n  - client: web/tsconfig.json\n    servers:\n      - api/pom.xml\n')
        self.analyze(targets)
        graph = self.paired(dict(kind='snapshot'))
        http = relationships(graph, BOUNDARY)
        self.assertCountEqual([(a['label'], b['label']) for a, b, _ in http],
                              [('listItems', 'items'), ('getItem', 'item'), ('createItem', 'create')])
        for caller, handler, edge in http:
            self.assertEqual((caller['language'], handler['language'], edge['kind']), ('typescript', 'java', 'http'))
            self.assertEqual(edge['evidence'][0]['qualifiers']['boundary.framework'], 'spring')
        self.assert_sites(http)
        callable_edges = relationships(graph, CALLABLE)
        self.assertEqual([(a['label'], b['label']) for a, b, _ in callable_edges], [('invoke', 'leaf')])
        self.assert_sites(callable_edges)
        nodes = graph['nodes']
        self.assertEqual([edge['kind'] for edge in graph['edges'] if nodes[edge['from']]['label'] == 'forward'
                          and nodes[edge['to']]['label'] == 'leaf'], ['reference'])
        listeners = {'onPayload', 'onExplicitPayload', 'onConditionalPayload', 'onCommittedPayload',
                     'onAsyncPayload', 'onPayloadEnvelope', 'onAnyApplicationEvent'}
        expected = {(caller, handler) for caller in ('publishPayload', 'publishPayloadTwice') for handler in listeners}
        expected.update(('publishApplicationEvent', name) for name in ('onApplicationEvent', 'onAnyApplicationEvent'))
        events = relationships(graph, SPRING)
        self.assertCountEqual([(a['label'], b['label']) for a, b, _ in events], expected)
        entries = set(graph['entry_points']['framework_entries'])
        catalog = {n['label'] for n in graph['nodes'] if n['id'] in entries}
        self.assertTrue(listeners | {'onOtherCreated', 'onApplicationEvent', 'items', 'item', 'create'} <= catalog)
        for publisher, listener, edge in events:
            self.assertEqual(edge['count'], 2 if publisher['label'] == 'publishPayloadTwice' else 1)
            for fact in edge['evidence']:
                self.assertEqual(fact['rule'], 'codecallnavigator.spring:event')
                if listener['label'] == 'onAsyncPayload':
                    self.assertEqual(fact['semantics'], 'async-boundary')
                if listener['label'] == 'onCommittedPayload':
                    self.assertEqual(fact['semantics'], 'deferred')
        self.assert_sites(events)

    def counters(self, events):
        rows = []
        for event, progress in zip(events, self.progress):
            counters = event['metrics']['counters']
            counts = tuple(counters.get('inference.cache_' + key, 0) for key in ('hits', 'misses', 'rejected'))
            self.assertIn('Inference cache: {} hits, {} recomputed, {} rejected'.format(*counts), progress)
            rows.append(counts)
        self.assertEqual(rows[0], rows[1])
        return rows[1]

    def cached(self, targets):
        events = self.analyze(targets)
        counts = self.counters(events)
        return [event['digest'] for event in events], counts

    def assert_clean(self, targets, digests):
        results = self.analyze(targets, disabled=True)
        for event, digest, progress in zip(results, digests, self.progress):
            self.assertEqual(event['metrics']['counters']['inference.cache_disabled'], 1)
            self.assertFalse(any(line.startswith('Inference cache:') for line in progress))
            self.assertEqual(event['digest'], digest)

    def test_next_cache_and_policy(self):
        # Cache hit counts and publication atomicity are not observable in a
        # pure matcher test. Compare each changed epoch with disabled inference caching.
        web = self.web("""
import {redirect} from 'next/navigation';
export function request(){return fetch('/api')}
export function missing(){return fetch('/missing')}
export function go(){redirect('/about')}
""")
        targets = [web]
        api = self.write('web/src/app/api/route.ts', 'export function GET(){return new Response("api")}')
        self.write('web/src/app/about/page.tsx', 'export default function About(){return null}')
        observers = self.write('web/src/observers.ts', """
type Listener=()=>number;
const callbacks=new Set<Listener>();
export function subscribe(callback:Listener){callbacks.add(callback)}
export function notify(){for(const callback of callbacks)callback()}
export function redraw(){return 1}
export function logUpdate(){return 2}
subscribe(redraw);
subscribe(logUpdate);
""")
        policy = self.write(POLICY, '{"version":1,"http":[]}')
        initial, (hits, misses, rejected) = self.cached(targets)
        self.assertGreaterEqual(misses, 3)
        self.assertEqual((hits, rejected), (0, 0))
        graph = self.paired(dict(kind='snapshot'))
        links = relationships(graph, BOUNDARY)
        self.assertCountEqual([(a['label'], b['label']) for a, b, _ in links],
                              [('request', 'GET'), ('go', 'About')])
        self.assert_sites(links)
        callbacks = relationships(graph, OBSERVER)
        self.assertCountEqual([(a['label'], b['label']) for a, b, _ in callbacks],
                              [('notify', 'redraw'), ('notify', 'logUpdate')])
        self.assert_sites(callbacks)
        warm, (hits, misses, rejected) = self.cached(targets)
        self.assertEqual(warm, initial)
        self.assertGreaterEqual(hits, 3)
        self.assertEqual((misses, rejected), (0, 0))
        caches = []
        for binary, library in self.binaries:
            cache, = library.glob('state/*/inference.sqlite3')
            caches.append(cache)
            cleared = subprocess.run([binary, 'clear-cache', '--project', self.project],
                                     cwd=self.root, timeout=30, capture_output=True,
                                     env=dict(self.env, CODECALLNAVIGATOR_GRAPH_LIBRARY=str(library)))
            self.assertEqual(cleared.returncode, 0, cleared.stderr)
            self.assertFalse(cache.exists())
        self.assertEqual(policy.read_text(), '{"version":1,"http":[]}')
        self.assert_fields(graph, self.paired(dict(kind='snapshot')), 'preserved')
        rebuilt, (hits, misses, _) = self.cached(targets)
        self.assertEqual(rebuilt, initial)
        self.assertEqual(hits, 0)
        self.assertGreaterEqual(misses, 3)
        self.assert_clean(targets, rebuilt)

        blocker = self.write('web/next.config.js', "module.exports={basePath:'/deployment'};")
        blocked, _ = self.cached(targets)
        self.assertNotEqual(blocked, initial)
        self.assert_clean(targets, blocked)
        self.assertEqual(relationships(self.paired(dict(kind='snapshot')), BOUNDARY), [])
        blocker.unlink()
        self.write('web/src/app/missing/route.ts', 'export function GET(){return new Response("new")}')
        api.write_text('export function POST(){return new Response("changed")}')
        observers.write_text(observers.read_text().replace('subscribe(logUpdate);', ''))
        changed, _ = self.cached(targets)
        self.assert_clean(targets, changed)
        updated = self.paired(dict(kind='snapshot'))
        self.assertCountEqual([(a['label'], b['label']) for a, b, _ in relationships(updated, BOUNDARY)],
                              [('missing', 'GET'), ('go', 'About')])
        self.assertEqual([b['label'] for _, b, _ in relationships(updated, OBSERVER)], ['redraw'])

        previous = [cache.read_bytes() for cache in caches]
        policy.write_text('{"version":1,"http":[],"wrong":true}')
        for event in self.analyze(targets, failure=True):
            self.assertEqual(event['code'], 'failed')
            self.assertTrue(event['message'])
        self.assertEqual(previous, [cache.read_bytes() for cache in caches])
        self.assert_fields(updated, self.paired(dict(kind='snapshot')), 'retained')
        policy.write_text('{"version":1,"http":[]}')
        for cache in caches:
            cache.write_bytes(b'corrupt derived cache')
        recovered, (_, _, rejected) = self.cached(targets)
        self.assertGreater(rejected, 0)
        self.assertEqual(recovered, changed)
