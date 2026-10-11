import assert from 'node:assert/strict';
import test from 'node:test';
import { systemStrip } from './native-system-compiler.mjs';

const regular = { isFile: () => true, isSymbolicLink: () => false, mode: 0o755 };
const canonical = '/usr/bin/aarch64-linux-gnu-strip';

test('Linux strip selection resolves only the fixed alias and inspects the canonical executable', () => {
  const calls = [];
  assert.equal(systemStrip('linux', {
    canonicalize(path) { calls.push(path); return canonical; },
    inspect(path) { calls.push(path); return regular; },
  }), canonical);
  assert.deepEqual(calls, ['/usr/bin/strip', canonical]);
});

test('macOS strip selection is unchanged and unsupported platforms reject before lookup', () => {
  const inaccessible = { canonicalize() { assert.fail('unexpected resolution'); }, inspect() { assert.fail('unexpected inspection'); } };
  assert.equal(systemStrip('darwin', inaccessible), '/usr/bin/strip');
  assert.throws(() => systemStrip('other', inaccessible), /unsupported native strip platform/);
});

for (const path of ['', 'strip', '/bin/strip', '/usr/bin/../bin/strip', '/usr/bin/.', '/usr/bin/..',
  '/usr/bin/strip\nextra', '/usr/bin/strip\n', '/usr/bin/strip\0', '/usr/bin/tool with spaces', '/usr/bin/nested/strip', null]) {
  test(`Linux strip selection rejects invalid canonical path ${JSON.stringify(path)}`, () => {
    assert.throws(() => systemStrip('linux', { canonicalize: () => path,
      inspect() { assert.fail('invalid path must not be inspected'); } }), /invalid resolved strip/);
  });
}

for (const [name, stat] of [
  ['symlink', { ...regular, isSymbolicLink: () => true }],
  ['directory', { ...regular, isFile: () => false }],
  ['non-executable', { ...regular, mode: 0o644 }],
  ['setuid', { ...regular, mode: 0o4755 }],
  ['setgid', { ...regular, mode: 0o2755 }],
]) {
  test(`Linux strip selection refuses ${name} without fallback`, () => {
    assert.throws(() => systemStrip('linux', { canonicalize: () => canonical, inspect: () => stat }), /regular non-set-id executable/);
  });
}

test('strip resolution and inspection failures propagate without fallback', () => {
  for (const failure of ['canonicalize', 'inspect']) {
    const options = { canonicalize: () => canonical, inspect: () => regular };
    options[failure] = () => { throw new Error('strip lookup failed'); };
    assert.throws(() => systemStrip('linux', options), /strip lookup failed/);
  }
});
