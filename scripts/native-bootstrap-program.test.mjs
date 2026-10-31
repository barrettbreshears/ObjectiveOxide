import assert from 'node:assert/strict';
import test from 'node:test';
import { parseBootstrapProgram, executeBootstrapProgram, parseBootstrapCapture } from './native-bootstrap-program.mjs';

test('bootstrap JSON captures retain valid values and reject shadowed decoded keys', () => {
  const bytes = Buffer.from('[{"exitCode":0,"signal":0,"timedOut":false}]\n');
  const before = Buffer.from(bytes);
  assert.deepEqual(parseBootstrapCapture(bytes), JSON.parse(bytes.toString()));
  assert.deepEqual(bytes, before);
  for (const text of ['[{"exitCode":1,"exitCode":0}]', '[{"ex\\u0069tCode":1,"exitCode":0}]',
    '{"resources":[{"timedOut":true,"timedOut":false}]}']) {
    assert.throws(() => parseBootstrapCapture(Buffer.from(text)), /duplicate JSON object key/);
  }
  assert.deepEqual(parseBootstrapCapture(bytes), [{ exitCode: 0, signal: 0, timedOut: false }]);
});

test('bootstrap JSON captures refuse malformed UTF-8, BOM, incomplete grammar and invalid transport', () => {
  for (const bytes of [Buffer.from([255]), Buffer.concat([Buffer.from('{"note":"'), Buffer.from([255]), Buffer.from('"}')]),
    Buffer.concat([Buffer.from([239, 187, 191]), Buffer.from('{}')]), Buffer.from('{'), Buffer.from('{}{}'),
    Buffer.alloc(0), Buffer.alloc(16 * 1024 * 1024 + 1), '{}', null]) {
    assert.throws(() => parseBootstrapCapture(bytes));
  }
});

test('bootstrap JSON captures accept the exact existing byte ceiling', () => {
  const bytes = Buffer.alloc(16 * 1024 * 1024, 32);
  bytes.write('{}');
  assert.deepEqual(parseBootstrapCapture(bytes), {});
});

function fixture() {
  return { version: 1, stages: [
    { stage: 'opaque-first', generation: 'seed', profile: 'compiler', binary: 'seed',
      configs: { 'example.value': 'requested' }, sources: [{ name: 'main.oox', origin: 'source', key: 'main.oox' }], output: 'first', build: 'child' },
    { stage: 'opaque-second', generation: 'regenerated', profile: 'default', binary: 'child',
      configs: {}, sources: [{ name: 'artifact.ooxbc', origin: 'output', key: 'first' }], output: 'second', build: '' },
  ] };
}
const encode = value => Buffer.from(JSON.stringify(value) + '\n');
function transport(events, overrides = {}) {
  return { binaries: new Map([['seed', '/owned/seed']]), sources: new Map([['main.oox', { path: '/owned/main' }]]),
    preflight: (row, index) => events.push(['preflight', index, row.stage]),
    run: (binary, args, row, index) => { events.push(['run', index, binary, args]); return Buffer.from(row.output); },
    stageOutput: (key, bytes, index) => { events.push(['stage', index, key, bytes.toString()]); return `/owned/${key}`; },
    build: (key, bytes, row, index) => { events.push(['build', key, bytes.toString(), row.stage, index]); return `/owned/${key}`; }, ...overrides };
}

test('bootstrap transport executes language records without owning stage names or compiler modes', () => {
  const events = [], options = transport(events);
  const outputs = executeBootstrapProgram(parseBootstrapProgram(encode(fixture())), options);
  assert.deepEqual(events, [
    ['preflight', 0, 'opaque-first'], ['run', 0, '/owned/seed', [{ origin: 'source', key: 'main.oox', path: '/owned/main' }]],
    ['stage', 0, 'first', 'first'], ['build', 'child', 'first', 'opaque-first', 0],
    ['preflight', 1, 'opaque-second'], ['run', 1, '/owned/child', [{ origin: 'output', key: 'first', path: '/owned/first' }]],
    ['stage', 1, 'second', 'second'],
  ]);
  assert.equal(outputs.get('second').bytes.toString(), 'second');
  assert.equal(options.binaries.get('child'), '/owned/child');
});

for (const [name, edit] of [
  ['version', p => { p.version = 2; }], ['unknown top field', p => { p.extra = true; }],
  ['no stages', p => { p.stages = []; }], ['too many stages', p => { p.stages = Array(65).fill(p.stages[0]); }],
  ['missing stage field', p => { delete p.stages[0].configs; }], ['unknown stage field', p => { p.stages[0].fallback = true; }],
  ['empty stage', p => { p.stages[0].stage = ''; }], ['generation', p => { p.stages[0].generation = 'host'; }],
  ['profile', p => { p.stages[0].profile = 'unlimited'; }], ['absolute binary', p => { p.stages[0].binary = '/bin/sh'; }],
  ['build traversal', p => { p.stages[0].build = '../outside'; }], ['duplicate build', p => { p.stages[1].build = 'child'; }],
  ['duplicate output', p => { p.stages[1].output = 'first'; }], ['configs array', p => { p.stages[0].configs = []; }],
  ['too many configs', p => { p.stages[0].configs = Object.fromEntries(Array.from({ length: 17 }, (_, i) => [`k${i}`, 'v'])); }],
  ['config flag injection', p => { p.stages[0].configs = { '--source': 'outside' }; }],
  ['config value type', p => { p.stages[0].configs = { key: 1 }; }], ['NUL', p => { p.stages[0].configs = { key: '\0' }; }],
  ['unpaired high surrogate', p => { p.stages[0].configs = { key: '\ud800' }; }],
  ['unpaired low surrogate', p => { p.stages[0].configs = { key: '\udfff' }; }],
  ['oversized string', p => { p.stages[0].configs = { key: 'x'.repeat(257) }; }],
  ['sources type', p => { p.stages[0].sources = {}; }], ['too many sources', p => { p.stages[0].sources = Array(17).fill(p.stages[0].sources[0]); }],
  ['unknown source field', p => { p.stages[0].sources[0].ambient = true; }],
  ['source traversal', p => { p.stages[0].sources[0].name = '../main'; }],
  ['source origin', p => { p.stages[0].sources[0].origin = 'ambient'; }],
  ['source key traversal', p => { p.stages[0].sources[0].key = '../main'; }],
  ['duplicate grant', p => { p.stages[0].sources.push(p.stages[0].sources[0]); }],
]) test(`bootstrap program rejects ${name}`, () => {
  const value = fixture(); edit(value); assert.throws(() => parseBootstrapProgram(encode(value)));
});

for (const [name, bytes] of [
  ['invalid UTF-8', Buffer.from([255])], ['empty bytes', Buffer.alloc(0)], ['oversized bytes', Buffer.alloc(16385)],
  ['byte order mark', Buffer.concat([Buffer.from([239, 187, 191]), encode(fixture())])],
  ['missing newline', Buffer.from(JSON.stringify(fixture()))], ['extra whitespace', Buffer.from(' ' + JSON.stringify(fixture()) + '\n')],
  ['duplicate JSON keys', Buffer.from(JSON.stringify(fixture()).replace('"version":1', '"version":0,"version":1') + '\n')],
  ['wrong transport type', '{}'],
]) test(`bootstrap program rejects ${name}`, () => assert.throws(() => parseBootstrapProgram(bytes)));

for (const [name, edit] of [
  ['unbound binary', p => { p.stages[1].binary = 'missing'; }],
  ['unbound original source', p => { p.stages[1].sources = [{ name: 'missing', origin: 'source', key: 'missing' }]; }],
  ['forward artifact reference', p => { p.stages[0].sources = [{ name: 'later', origin: 'output', key: 'second' }]; }],
  ['self artifact reference', p => { p.stages[0].sources = [{ name: 'self', origin: 'output', key: 'first' }]; }],
  ['seed overwrite', p => { p.stages[0].build = 'seed'; }],
]) test(`bootstrap transport rejects ${name} before any process`, () => {
  const value = fixture(), events = []; edit(value);
  assert.throws(() => executeBootstrapProgram(parseBootstrapProgram(encode(value)), transport(events)));
  assert.deepEqual(events, []);
});

for (const operation of ['preflight', 'run', 'stageOutput', 'build'])
  test(`bootstrap ${operation} rejection stops dependent work without fallback`, () => {
    const events = [], options = transport(events, { [operation]: () => { events.push(['rejected', operation]); throw Error('rejected'); } });
    assert.throws(() => executeBootstrapProgram(parseBootstrapProgram(encode(fixture())), options), /rejected/);
    assert.equal(events.at(-1)[0], 'rejected');
    assert.ok(!events.some(event => event[1] === 1));
    assert.equal(options.binaries.has('child'), false);
  });

for (const bytes of [undefined, '', Buffer.alloc(0), Buffer.alloc(16 * 1024 * 1024 + 1)])
  test(`bootstrap rejects invalid accepted-output transport ${typeof bytes}:${bytes?.length}`, () => {
    const events = []; assert.throws(() => executeBootstrapProgram(parseBootstrapProgram(encode(fixture())),
      transport(events, { run: () => bytes })), /invalid bootstrap output transport/);
    assert.ok(!events.some(event => ['stage', 'build'].includes(event[0])));
  });
