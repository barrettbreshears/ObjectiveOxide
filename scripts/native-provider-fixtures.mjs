// Bounded, explicit local inputs for applications with external dependencies.
// The backend's default executable has no fixture code or provider authority.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';
import { hashPackageBytes as hash } from './native-pipeline-package-artifacts.mjs';
import { verifyApplicationOutput } from './native-application-fixtures.mjs';

const local = path => fileURLToPath(new URL(path, import.meta.url));
const read = path => readCheckedFile(path, 1 << 20);
const adapter = local('fixtures/native-providers.h');
const sqlite = local('fixtures/native-provider-sqlite.h');
const adapterSha256 = hash(read(adapter));
const sqliteAdapterSha256 = hash(read(sqlite));
const usesDatabase = new Set(['examples/commerce-webhook.oox', 'examples/database.oox']);
const loopback = ['--listen', '127.0.0.1:0', '1000'];
const image = { imageModels: 'image', defaultImageModel: 'image', imageInput: 'a happy puppy', modelError: 'offline' };
const models = { textModels: 'fast,vision', imageModels: 'image', embeddingModels: 'embed' };
const core = read(local('../harnesses/core.ooxh')).toString();

export const providerFixtures = new Map();

export function providerLinkArgs(entry) {
  if (!providerFixtures.has(entry)) return [];
  assert.doesNotMatch(adapter, /["\r\n\\]/);
  checkAdapters(entry);
  return ['-DOOX_NATIVE_PROVIDER_HEADER="' + adapter + '"',
    ...(usesDatabase.has(entry) ? ['-DOOX_FIXTURE_SQLITE', '-lsqlite3'] : [])];
}

function checkAdapters(entry) {
  assert.equal(hash(read(adapter)), adapterSha256, 'provider adapter changed during audit');
  if (usesDatabase.has(entry)) {
    assert.equal(hash(read(sqlite)), sqliteAdapterSha256, 'SQLite adapter changed during audit');
  }
}

function coreOutput(name) {
  const parts = core.split('check run ../examples/' + name + '.oox\n');
  assert.equal(parts.length, 2, name);
  const lines = parts[1].split(/^check /m, 1)[0].trim().split('\n');
  return lines.map(line => {
    assert.match(line, /^expect-output ".*"$/, name);
    return JSON.parse(line.slice('expect-output '.length)) + '\n';
  }).join('');
}

function register(name, capabilities, options = {}, grants = [], expected = coreOutput(name), label = 'core.ooxh') {
  const entry = 'examples/' + name + '.oox';
  assert.ok(!providerFixtures.has(entry));
  providerFixtures.set(entry, ({ run, artifact }) => {
    checkAdapters(entry);
    const declared = [...artifact.toString().matchAll(/^capability (.+)$/gm)].map(m => m[1]);
    assert.deepEqual(declared, capabilities.split(' '), 'review changed provider capabilities for ' + entry);
    const denied = run([]);
    assert.ifError(denied.error);
    assert.equal(denied.signal, null);
    assert.equal(denied.status, 1);
    assert.equal(denied.stdout.length, 0);
    assert.equal(denied.stderr.toString(), 'native-error: provider fixture required\n');

    const args = ['--provider-fixture', JSON.stringify(options), ...grants];
    const result = verifyApplicationOutput(run(args), expected, 'local provider fixture, ' + label);
    return { ...result, providerGrantRefused: true, adapterSha256,
      ...(usesDatabase.has(entry) && { sqliteAdapterSha256 }) };
  });
}

register('ai-first', 'configuration models', models,
  ['--config', 'vision_model', 'ollama://llava:13b', '--config', 'model.image', 'diffusion://onnx/models/sdxl']);
register('embeddings', 'configuration models', models,
  ['--config', 'model.embed', 'embedding://ollama/nomic-embed-text']);
register('async-job', 'jobs');
register('durable-jobs', 'jobs');
register('typed-jobs', 'jobs', {}, [], 'done\n', 'typed callback');
register('tools', 'models');
register('image-job', 'models', image);
register('image-worker-job', 'jobs models', image);
register('model-jobs', 'models', {
  ...models, textInput: 'Write one sentence about Objective Oxide.', embeddingInput: 'Objective Oxide',
}, [], 'text-completion\npending\nembedding\npending\n', 'held worker queue');
register('cluster-runtime', 'cluster', {
  peerAddress: '127.0.0.1:1', peerJob: 'image-generation', peerBody: '{}', peerError: 'offline',
});
register('database', 'database', { database: 'sqlite://build/objective-oxide-example.db' });
register('delegates', 'media', { uploadPath: 'media/uploads/delegate.txt', uploadBytes: 'hello' });

// Invoke one real registered handler per application, with no external clients.
register('server', 'server', { port: 3000, method: 'GET', path: '/health' },
  loopback, '200\napplication/json\n{"ok":true}\n', 'GET /health');
register('local-llm', 'configuration jobs media models server', { port: 3000, method: 'GET', path: '/health' },
  [...loopback, '--config', 'server.port', '3000'],
  '200\napplication/json\n{"service":"objective-oxide","status":"ok"}\n', 'imported GET /health');
register('media', 'media server', {
  port: 3001, method: 'POST', path: '/upload', 'form.image': 'aGVsbG8=',
  uploadPath: 'media/uploads/latest.png', uploadBytes: 'hello',
}, loopback, '200\ntext/plain; charset=utf-8\nmedia/uploads/latest.png\n', 'POST /upload, decoded bytes');
const migration = 'migrations/001-commerce.sql';
register('commerce-webhook', 'configuration database filesystem server time_random', {
  port: 3000, method: 'GET', path: '/catalog', database: 'sqlite://fixture', migration: '001-commerce',
}, [...loopback, '--config', 'database.primary', 'sqlite://fixture',
  '--source', migration, local('../' + migration), '--time-random', 'none', 'none'],
  '200\napplication/json\n[]\n', 'migrate in memory, GET /catalog');
