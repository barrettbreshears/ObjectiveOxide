import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const manifest = new Map(read('runtime/host-abi-v1.manifest').trim().split('\n').map(line => {
  const split = line.indexOf('=');
  return [line.slice(0, split), line.slice(split + 1)];
}));
const signatures = read('bootstrap/engine/src/runtime.rs')
  .match(/^fn infer_static_call_type\([^]*?^}/m)[0];

// The standard library spells the first label before the parameter name,
// then gives each subsequent parameter an explicit label.
function selectors(source, protocol) {
  const block = source.match(new RegExp('^protocol ' + protocol + ' \\{([^]*?)^}', 'm'));
  assert.ok(block, 'Missing protocol ' + protocol);
  return block[1].split(';').filter(row => row.trim()).map(row => {
    const [, name, parameters] = row.trim().match(/^msg (\w+)(.*)$/s);
    const labels = [...parameters.matchAll(/(?:(\w+)\s+)?\w+:\s*&?\w+/g)];
    return name + labels.map(([_, label], i) => i ? label + ':' : ':').join('');
  }).sort();
}

function inventory(family, protocols, namespaces) {
  test(family + ' inventory covers public declarations and typed host calls', () => {
    const doc = read('docs/providers/' + family + '.md');
    assert.equal(manifest.get('owner.' + family), 'platform-providers');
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
      const calls = [...signatures.matchAll(/"(\w+)\.(\w+)"/g)].filter(m => m[1] === name);
      assert.ok(calls.length, 'Missing typed host namespace ' + name);
      for (const [, receiver, method] of calls) {
        const call = receiver + '.' + method;
        assert.ok(doc.includes('`' + call + '`'), 'Missing ' + call);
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
}, ['Database']);

inventory('time_random', { core: ['ClockSource', 'IdentifierFactory'] }, ['Clock', 'Id']);

inventory('models', {
  ai: ['ModelRegistry', 'TextModel', 'VisionModel', 'EmbeddingGenerator',
    'ImageGenerator', 'ImageGenerationDelegate', 'ToolRegistry', 'ToolInvocation'],
}, ['Model', 'EmbeddingModel', 'ImageModel', 'Tool']);

inventory('jobs', {
  jobs: ['JobQueue', 'JobProgressDelegate', 'ScheduledJob', 'DurableJob'],
  ai: ['AsyncJob'],
}, ['Job']);

inventory('media', {
  http: ['MediaStore', 'UploadProgressDelegate'],
  security: ['UploadPolicy'],
}, ['Media']);
