import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { compilerToolPrefix, systemCompiler } from './native-system-compiler.mjs';

const regular = { isFile: () => true, isSymbolicLink: () => false, mode: 0o755 };
const canonical = '/usr/bin/aarch64-linux-gnu-gcc-12';

test('native verification can link with an empty environment', t => {
  assert.deepEqual(compilerToolPrefix('linux'), ['-B/usr/bin/']);
  assert.deepEqual(compilerToolPrefix('darwin'), []);
  assert.throws(() => compilerToolPrefix('other'), /unsupported native compiler platform/);
  const cwd = mkdtempSync(join(tmpdir(), 'oxide-compiler-test-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  const result = spawnSync(systemCompiler(), ['-std=c11', ...compilerToolPrefix(), '-x', 'c', '-', '-o', 'program'],
    { cwd, input: 'int main(void) { return 0; }\n', encoding: 'utf8', env: {}, timeout: 30000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

test('Linux compiler selection resolves only the fixed alias and checks the canonical executable', () => {
  const calls = [];
  assert.equal(systemCompiler('linux', {
    canonicalize(path) { calls.push(path); return canonical; },
    inspect(path) { calls.push(path); return regular; },
  }), canonical);
  assert.deepEqual(calls, ['/usr/bin/cc', canonical]);
});

test('macOS selection is unchanged and unsupported platforms reject before filesystem access', () => {
  const inaccessible = { canonicalize() { assert.fail('unexpected resolution'); }, inspect() { assert.fail('unexpected inspection'); } };
  assert.equal(systemCompiler('darwin', inaccessible), '/usr/bin/cc');
  assert.throws(() => systemCompiler('other', inaccessible), /unsupported native compiler platform/);
});

for (const path of ['', 'gcc', '/bin/gcc', '/usr/bin/../bin/cc', '/usr/bin/.', '/usr/bin/..',
  '/usr/bin/gcc\nextra', '/usr/bin/gcc\n', '/usr/bin/gcc\0', '/usr/bin/compiler with spaces', '/usr/bin/nested/gcc', null]) {
  test(`Linux compiler selection rejects invalid canonical path ${JSON.stringify(path)}`, () => {
    assert.throws(() => systemCompiler('linux', { canonicalize: () => path,
      inspect() { assert.fail('invalid path must not be inspected'); } }), /invalid resolved compiler/);
  });
}

for (const [name, stat] of [
  ['symlink', { ...regular, isSymbolicLink: () => true }],
  ['directory', { ...regular, isFile: () => false }],
  ['non-executable', { ...regular, mode: 0o644 }],
  ['setuid', { ...regular, mode: 0o4755 }],
  ['setgid', { ...regular, mode: 0o2755 }],
]) {
  test(`Linux compiler selection refuses ${name} without fallback`, () => {
    assert.throws(() => systemCompiler('linux', { canonicalize: () => canonical, inspect: () => stat }), /regular non-set-id executable/);
  });
}

test('compiler resolution and inspection failures propagate without fallback', () => {
  for (const failure of ['canonicalize', 'inspect']) {
    const options = { canonicalize: () => canonical, inspect: () => regular };
    options[failure] = () => { throw new Error('lookup failed'); };
    assert.throws(() => systemCompiler('linux', options), /lookup failed/);
  }
});
