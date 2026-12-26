import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const manifest = new Map(read('runtime/host-abi-v1.manifest').trim().split('\n').map(line => {
  const split = line.indexOf('=');
  return [line.slice(0, split), line.slice(split + 1)];
}));
const runtime = read('bootstrap/engine/src/runtime.rs');
const staticSignatures = runtime.match(/^fn infer_static_call_type\(.*?^}/ms)[0];
const messageSignatures = runtime.match(/^fn infer_message_type\(.*?^}/ms)[0];
const staticCalls = [...staticSignatures.matchAll(/"(\w+)\.(\w+)"/g)];
const messages = [...messageSignatures.matchAll(/\("(\w+)",\s*((?:"[\w:]+"\s*\|\s*)*"[\w:]+")\)/g)]
  .flatMap(([, receiver, names]) => [...names.matchAll(/"([\w:]+)"/g)]
    .map(([, name]) => ({ receiver, name })));

// The standard library spells the first label before the parameter name,
// then gives each subsequent parameter an explicit label.
function selectors(source, protocol) {
  const block = source.match(new RegExp('^protocol ' + protocol + ' \\{(.*?)^}', 'ms'));
  assert.ok(block, 'Missing protocol ' + protocol);
  return block[1].split(';').filter(row => row.trim()).map(row => {
    const [, name, parameters] = row.trim().match(/^msg (\w+)(.*)$/s);
    // A bare colon after the selector declares one implicit "value" parameter.
    if (parameters.trimStart().startsWith(':')) return name + ':';
    const labels = [...parameters.matchAll(/(?:(\w+)\s+)?(\w+):\s*&?\w+/g)];
    return name + labels.map(([, label, param], i) => i ? (label ?? param) + ':' : ':').join('');
  }).sort();
}

function inventory(family, protocols, namespaces, receivers = []) {
  test(family + ' inventory covers public declarations and typed host calls', () => {
    const doc = read('docs/providers/' + family + '.md');
    const [owner, phase] = ({
      packaging: ['release-engineering', '5'],
      runtime: ['compiler-runtime', '2'],
      server: ['server-runtime', '3'],
    })[family] ?? ['platform-providers', '4'];
    assert.equal(manifest.get('owner.' + family), owner);
    assert.equal(manifest.get('removal_phase.' + family), phase);
    assert.ok(doc.includes(manifest.get('contract_harness.' + family)), 'Missing contract harness');
    for (const [file, names] of Object.entries(protocols)) {
      const source = read('stdlib/' + file + '.oox');
      for (const name of names) {
        const rows = doc.split('\n').filter(row => row.startsWith('| `' + name + '` |'));
        const listed = rows.flatMap(row => [...row.split('|')[2].matchAll(/`([^`]+)`/g)].map(m => m[1]));
        assert.deepEqual(listed.sort(), selectors(source, name), name);
      }
    }
    for (const name of namespaces) {
      const calls = staticCalls.filter(m => m[1] === name);
      assert.ok(calls.length, 'Missing typed host namespace ' + name);
      for (const [, receiver, method] of calls) {
        const call = receiver + '.' + method;
        assert.ok(doc.includes('`' + call + '`'), 'Missing ' + call);
      }
    }
    // Compare typed receiver selectors separately. A dispatch spelling can
    // differ from the protocol, as it does for direct sends to a Peer.
    for (const name of receivers) {
      const calls = messages.filter(m => m.receiver === name);
      assert.ok(calls.length, 'Missing typed receiver ' + name);
      for (const { name: selector } of calls) {
        assert.ok(doc.includes('`' + selector + '`'), 'Missing ' + name + ' selector ' + selector);
      }
    }
  });
}

inventory('configuration', {
  core: ['ConfigStore'],
  security: ['SecretStore', 'SessionFactory', 'PaymentWebhookVerifier'],
  ai: ['HarnessProfile'],
}, ['Config', 'Secret', 'Harness', 'Session', 'Payment']);

inventory('database', {
  database: ['DatabaseFactory', 'DatabaseConnection'],
}, ['Database'], ['Database']);

inventory('time_random', { core: ['ClockSource', 'IdentifierFactory'] }, ['Clock', 'Id']);

inventory('models', {
  ai: ['ModelRegistry', 'TextModel', 'VisionModel', 'EmbeddingGenerator',
    'ImageGenerator', 'ImageGenerationDelegate', 'ToolRegistry', 'ToolInvocation'],
}, ['Model', 'EmbeddingModel', 'ImageModel', 'Tool'],
  ['LocalModel', 'EmbeddingModel', 'ImageModel', 'Tool']);

inventory('jobs', {
  jobs: ['JobQueue', 'JobProgressDelegate', 'ScheduledJob', 'DurableJob'],
  ai: ['AsyncJob'],
}, ['Job']);

inventory('media', {
  http: ['MediaStore', 'UploadProgressDelegate'],
  security: ['UploadPolicy'],
}, ['Media']);

inventory('cluster', {
  cluster: ['ServiceDiscovery', 'ServerPeer', 'DistributedJobDelegate'],
  http: ['ServerPeerDelegate'],
}, ['Service'], ['Peer']);

inventory('filesystem', {}, ['File', 'Directory']);

// The native emitter compares exact call targets. Require the audit to
// account for additions on either side, including native-only operations.
function emittedCalls(source, namespaces) {
  return [...new Set([...source.matchAll(/String\.equals\(target, "(\w+)\.(\w+)"\)/g)]
    .filter(m => namespaces.includes(m[1])).map(m => m[1] + '.' + m[2]))].sort();
}

test('file and directory operations agree across the type table, C emitter and inventory', () => {
  const names = ['File', 'Directory'];
  const typed = staticCalls.filter(m => names.includes(m[1])).map(m => m[1] + '.' + m[2]).sort();
  const listed = [...read('docs/providers/filesystem.md').matchAll(/^\| `((?:File|Directory)\.\w+)` \|/gm)];
  assert.deepEqual(listed.map(m => m[1]).sort(), typed);
  assert.deepEqual(emittedCalls(read('runtime/native-c.oox'), names), typed);
});

inventory('server', {
  http: ['RequestReadable', 'ResponseFactory', 'OutboundHttp', 'Router'],
  streams: ['StreamReader', 'StreamWriter', 'StreamDelegate'],
}, ['Api', 'Tcp', 'Response', 'Http'], ['Api', 'Request', 'Response']);

test('the C backend supports the typed TCP operations', () => {
  const typed = staticCalls.filter(m => m[1] === 'Tcp').map(m => 'Tcp.' + m[2]).sort();
  assert.deepEqual(emittedCalls(read('runtime/native-c.oox'), ['Tcp']), typed);
});

const values = ['Result', 'Runtime', 'Number', 'String', 'Bytes', 'Json',
  'TokenBuffer', 'SourceCursor', 'TokenCursor'];
inventory('runtime', {
  core: ['StringFactory', 'NumberValidator', 'TokenBuffer', 'TokenBufferFactory',
    'SourceCursor', 'SourceCursorFactory', 'TokenCursor', 'TokenCursorFactory',
    'Runnable', 'Describable'],
  json: ['JsonFactory', 'JsonReadable', 'JsonWritable'],
  security: ['AuditTrail'],
}, [...values, 'Process', 'Compiler', 'Audit'], ['Json', 'TokenBuffer', 'SourceCursor', 'TokenCursor']);

test('runtime value calls have scalar and native dispatch names', () => {
  const typed = staticCalls.filter(m => values.includes(m[1])).map(m => m[1] + '.' + m[2]).sort();
  const scalar = [...read('runtime/scalar-vm.oox').matchAll(/String\.equals\(target, "(\w+)\.(\w+) \d+"\)/g)];
  const supported = scalar.filter(m => values.includes(m[1])).map(m => m[1] + '.' + m[2]);
  assert.deepEqual([...new Set(supported)].sort(), typed);
  assert.deepEqual(emittedCalls(read('runtime/native-c.oox'), values), typed);
  assert.deepEqual(emittedCalls(read('runtime/native-c.oox'), ['Process']),
    staticCalls.filter(m => m[1] === 'Process').map(m => 'Process.' + m[2]).sort());
});

inventory('packaging', {
  core: ['Package', 'Dependency'],
  devtools: ['Formatter', 'DiagnosticsReporter', 'LanguageServer'],
}, []);

test('every bootstrap command is assigned once in the package inventory', () => {
  const main = read('bootstrap/engine/src/main.rs').match(/^fn main\(\) \{.*?^}/ms)[0];
  const commands = [...main.matchAll(/(?:if command == "([a-z-]+)"|^        "([a-z-]+)" =>)/gm)]
    .map(m => m[1] ?? m[2]);
  const rows = read('docs/providers/packaging.md').split('\n').filter(row => row.startsWith('| CLI |'));
  const documented = rows.flatMap(row => [...row.split('|')[2].matchAll(/`([a-z-]+)`/g)].map(m => m[1]));
  assert.deepEqual(documented.sort(), commands.sort());
});

test('the index links every host ABI family to a named contract harness', () => {
  const index = read('docs/providers/README.md');
  for (const key of manifest.keys()) {
    if (!key.startsWith('owner.')) continue;
    const family = key.slice('owner.'.length);
    const path = family === 'compiler' ? '../compiler-contracts.md' : family + '.md';
    assert.ok(index.includes('](' + path + ')'), 'Missing ' + family + ' inventory');
    const harness = manifest.get('contract_harness.' + family);
    assert.ok(read('docs/providers/' + path).includes(harness), 'Missing ' + harness);
    assert.match(read(harness), /^check /m, 'No checks in ' + harness);
  }
});
