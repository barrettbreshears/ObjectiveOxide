import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { providerFixtures, providerLinkArgs } from './native-provider-fixtures.mjs';
import { systemCompiler } from './native-system-compiler.mjs';

const root = fileURLToPath(new URL('..', import.meta.url));
const invoke = (exe, args, cwd, status = 0) => {
  const result = spawnSync(exe, args, { cwd, env: { PATH: '/usr/bin:/bin' }, timeout: 30000, encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, status, result.stderr);
  if (status) assert.equal(result.stdout, '');
  else assert.equal(result.stderr, '');
  return status ? result.stderr : result.stdout;
};

function prepare(t) {
  mkdirSync(join(root, 'build'), { recursive: true });
  const cwd = mkdtempSync(join(root, 'build', 'local-provider-test-'));
  t.after(() => rmSync(cwd, { force: true, recursive: true }));
  const source = join(cwd, 'app.c'), program = join(cwd, 'app');
  const harness = join(cwd, 'emit.ooxh'), code = join(cwd, 'app.ooxbc');
  writeFileSync(harness, 'name "provider-test"\nset native.input ' + JSON.stringify(relative(root, code)) + '\n');
  return {
    cwd,
    lower(declarations, instructions) {
      writeFileSync(code, ['oox-bytecode 1', ...declarations, 'entry main', 'fn main', ...instructions, 'end'].join('\n'));
      return invoke(join(root, 'bin/oox'), ['vm-bootstrap', 'runtime/native-driver.oox', '--harness', harness], root);
    },
    link(c, entry) {
      assert.match(c, /^#define _POSIX_C_SOURCE 200809L/);
      writeFileSync(source, c);
      invoke(systemCompiler(), ['-std=c11', '-O0', source, ...providerLinkArgs(entry), '-o', program,
        ...(process.platform === 'linux' ? ['-lcrypto'] : [])], cwd);
      return (args, status) => invoke(program, args, cwd, status);
    },
  };
}

test('provider lowering rejects undeclared, duplicate and malformed static calls', t => {
  const { lower } = prepare(t);
  assert.match(lower(['capability jobs', 'capability jobs'], []), /duplicate capability jobs/);
  assert.match(lower(['capability jobs'], ['call Database.open 1']), /unknown name: Database.open/);
  assert.match(lower(['capability jobs'], ['call Job.start 0']), /unknown name: Job.start/);
  assert.match(lower(['capability jobs'], ['send bogus" 0']), /unknown name: bogus"/);
  assert.deepEqual(providerLinkArgs('examples/hello.oox'), []);
  assert.equal(providerFixtures.size, 16);
});

test('unreached commerce handlers still require every declared dependency', t => {
  const { lower } = prepare(t);
  const call = (target, arity, grants) => lower(
    ['capability server', ...grants.map(name => 'capability ' + name),
      'fn unused', 'call ' + target + ' ' + arity, 'pop', 'end'],
    ['call Api.new 0', 'pop']);
  for (const [target, arity, grants] of [
    ['Session.subject', 1, ['configuration']],
    ['Session.validateCsrf', 2, ['configuration']],
    ['Payment.verifyWebhookAt', 3, ['configuration']],
    ['Payment.createCheckout', 4, ['time_random']],
    ['Audit.record', 3, ['configuration', 'time_random']],
    ['Audit.record', 3, ['configuration', 'filesystem']],
  ]) {
    const result = call(target, arity, grants);
    assert.ok(result.startsWith('compiler-error\nnative-c: unknown name: ' + target), target);
  }
});

test('unrelated capabilities cannot admit provider-specific signatures', t => {
  const { lower } = prepare(t);
  for (const type of ['Job<String>', 'Response', 'Request']) {
    const signature = JSON.stringify({ parameters: type, result: '()' });
    const result = lower(['capability media', 'fn probe', 'signature ' + signature, 'param input', 'end'], []);
    assert.ok(result.startsWith('compiler-error\nnative-c: unsupported function signature type: ' + type), type);
  }
});

test('providers require a linked adapter and a separate grant, and preserve dynamic job data', t => {
  const { lower, link } = prepare(t);
  const c = lower(['capability jobs'], [
    'push_string "variable-name"', 'call Job.start 1', 'store_local work',
    'load_local work', 'send name 0', 'call println 1', 'pop',
    'push_string "new-result"', 'send_local work finish: 1', 'pop',
    'load_local work', 'send result 0', 'call println 1', 'pop',
  ]);
  const fixture = ['--provider-fixture', '{}'];
  assert.equal(link(c)(fixture, 1), 'native-error: native provider adapter unavailable\n');
  const run = link(c, 'examples/async-job.oox');
  assert.equal(run([], 1), 'native-error: provider fixture required\n');
  assert.equal(run(['--provider-fixture', '[]'], 1), 'native-error: provider fixture must be an object\n');
  assert.equal(run(fixture), 'variable-name\nnew-result\n');
});

test('in-memory database refuses external stores even through a granted locator', t => {
  const { lower, link, cwd } = prepare(t);
  const c = lower(['capability database'], [
    'push_string "local"', 'call Database.open 1', 'store_local db',
    'push_string "ATTACH DATABASE \'forbidden.db\' AS filedb"', 'push_string "[]"',
    'send_local db execute:parameters: 2', 'pop',
  ]);
  const run = link(c, 'examples/database.oox');
  assert.equal(run(['--provider-fixture', '{"database":"other"}'], 1), 'native-error: ungranted fixture input\n');
  assert.equal(run(['--provider-fixture', '{"database":"local"}'], 1), 'native-error: invalid fixture SQL statement\n');
  assert.equal(existsSync(join(cwd, 'forbidden.db')), false);
});

test('the upload fixture checks decoded bytes and refuses malformed base64', t => {
  const { lower, link, cwd } = prepare(t);
  const build = encoded => link(lower(['capability media'], [
    'push_string "' + encoded + '"', 'push_string "blob"', 'call Media.saveBase64 2', 'call println 1', 'pop',
  ]), 'examples/delegates.oox');
  const grant = ['--provider-fixture', '{"uploadBytes":"ab","uploadPath":"blob"}'];
  assert.equal(build('YWI=')(grant), 'blob\n');
  assert.equal(build('YWM=')(grant, 1), 'native-error: fixture upload bytes differ\n');
  assert.equal(build('YWJ=')(grant, 1), 'native-error: invalid base64 tail\n');
  assert.equal(existsSync(join(cwd, 'blob')), false);
});
