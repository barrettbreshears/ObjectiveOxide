import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import test from 'node:test';

const unselected = { OOX_NATIVE_IMAGE: undefined, OOX_NATIVE_VERIFIER: undefined, OOX_NATIVE_MANIFEST_SHA256: undefined };

function setup(t, receipt = "printf 'native image snapshots verified\\n'", status = 0) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-native-select-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const cwd = join(root, 'caller workspace');
  mkdirSync(cwd);
  mkdirSync(join(root, 'bin'));
  copyFileSync(new URL('../bin/oox', import.meta.url), join(root, 'bin/oox'));
  const image = join(root, 'image with spaces;literal');
  mkdirSync(join(image, 'bin'), { recursive: true });
  const marker = join(root, 'rust-used');
  const engine = join(root, 'bootstrap/engine/target/release');
  mkdirSync(engine, { recursive: true });
  writeFileSync(join(engine, 'objective-oxide'), `#!/bin/sh\n: > '${marker}'\nprintf 'rust\\n'\n`, { mode: 0o755 });
  writeFileSync(join(image, 'bin/oox-native'), '#!/bin/sh\nexit 0\n', { mode: 0o755 });
  writeFileSync(join(image, 'bin/oox'), '#!/bin/sh\ntest -z "${OOX_TEST_SECRET-}${OOX_NATIVE_IMAGE-}" || exit 91\nprintf "cwd=<%s>\\n" "$PWD"\nprintf "arg=<%s>\\n" "$@"\nexit 7\n', { mode: 0o755 });
  const verifier = join(root, 'trusted verifier');
  writeFileSync(verifier, `#!/bin/sh\ntest -z "\${OOX_TEST_SECRET-}\${OOX_NATIVE_IMAGE-}" || exit 92\ntest "$#" -eq 2 || exit 93\ntest "$1" = '${image}' || exit 94\ntest "$2" = '${'a'.repeat(64)}' || exit 95\n${receipt}\nexit ${status}\n`, { mode: 0o755 });
  const selection = { OOX_NATIVE_IMAGE: image, OOX_NATIVE_VERIFIER: verifier, OOX_NATIVE_MANIFEST_SHA256: 'a'.repeat(64) };
  const invoke = (args = ['run', 'source with spaces;$(touch injected).oox'], override = {}) => spawnSync('/bin/sh', [join(root, 'bin/oox'), ...args], {
    cwd, env: Object.fromEntries(Object.entries({ PATH: '/usr/bin:/bin', OOX_TEST_SECRET: 'private', ...selection, ...override }).filter(([, value]) => value !== undefined)), encoding: 'utf8', timeout: 10000,
  });
  return { root, cwd, image, verifier, marker, invoke };
}

test('repository native selection preserves cwd, literal argv, clean environment and exit status', t => {
  const { cwd, marker, invoke } = setup(t);
  const result = invoke(['serve', 'source with spaces;$(touch injected).oox', '--', '--listen', '127.0.0.1:0', '100']);
  assert.equal(result.status, 7, result.stderr);
  assert.equal(result.stderr, '');
  assert.match(result.stdout, /arg=<source with spaces;\$\(touch injected\)\.oox>/);
  assert.ok(result.stdout.startsWith(`cwd=<${realpathSync(cwd)}>\n`));
  assert.equal(existsSync(join(cwd, 'injected')), false);
  assert.equal(existsSync(marker), false);
});

for (const [name, receipt, status] of [
  ['failure', "printf 'denied\\n' >&2", 23],
  ['empty receipt', ':', 0],
  ['trailing text', "printf 'native image snapshots verified\\nextra\\n'", 0],
  ['missing newline', "printf 'native image snapshots verified'", 0],
  ['extra newline', "printf 'native image snapshots verified\\n\\n'", 0],
]) {
  test(`repository native selection rejects verifier ${name} without fallback`, t => {
    const { marker, invoke } = setup(t, receipt, status);
    const result = invoke();
    assert.equal(result.status, status || 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /no Rust fallback/);
    assert.equal(existsSync(marker), false);
  });
}

for (const override of [
  { OOX_NATIVE_IMAGE: '' }, { OOX_NATIVE_VERIFIER: '' }, { OOX_NATIVE_MANIFEST_SHA256: '' },
  { OOX_NATIVE_MANIFEST_SHA256: 'A'.repeat(64) }, { OOX_NATIVE_MANIFEST_SHA256: 'a'.repeat(63) },
  { OOX_NATIVE_MANIFEST_SHA256: `${'a'.repeat(63)}\n` }, { OOX_NATIVE_VERIFIER: '/missing/verifier' },
]) {
  test(`repository native selection rejects incomplete/invalid trust configuration ${JSON.stringify(override)}`, t => {
    const { marker, invoke } = setup(t);
    const result = invoke(undefined, override);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /no Rust fallback/);
    assert.equal(existsSync(marker), false);
  });
}

test('repository native selection rejects unsupported lifecycle commands', t => {
  const { marker, invoke } = setup(t);
  const result = invoke(['release']);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /not supported/);
  assert.equal(existsSync(marker), false);
});

for (const target of ['verifier', 'launcher', 'compiler']) {
  test(`repository native selection rejects symlinked ${target}`, t => {
    const { image, verifier, marker, invoke } = setup(t);
    const path = target === 'verifier' ? verifier : join(image, 'bin', target === 'launcher' ? 'oox' : 'oox-native');
    const saved = `${path}.saved`;
    copyFileSync(path, saved);
    rmSync(path);
    symlinkSync(saved, path);
    assert.equal(invoke().status, 1);
    assert.equal(existsSync(marker), false);
  });
}

test('repository launcher retains explicit unselected Rust behavior', t => {
  const { marker, invoke } = setup(t);
  const result = invoke(['release'], unselected);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, 'rust\n');
  assert.equal(existsSync(marker), true);
});

for (const key of Object.keys(unselected)) {
  for (const value of ['', 'selected']) {
    test(`repository launcher rejects a lone ${key}=${JSON.stringify(value)} without selecting Rust`, t => {
      const { marker, invoke } = setup(t);
      const result = invoke(['run', 'app.oox'], { ...unselected, [key]: value });
      assert.equal(result.status, 1);
      assert.equal(result.stdout, '');
      assert.match(result.stderr, /native selection requires image, verifier and trusted manifest digest/);
      assert.equal(existsSync(marker), false);
    });
  }
}

test('repository launcher rejects three empty exported native settings without selecting Rust', t => {
  const { marker, invoke } = setup(t);
  const result = invoke(['run', 'app.oox'], { OOX_NATIVE_IMAGE: '', OOX_NATIVE_VERIFIER: '', OOX_NATIVE_MANIFEST_SHA256: '' });
  assert.equal(result.status, 1);
  assert.equal(result.stdout, '');
  assert.match(result.stderr, /no Rust fallback/);
  assert.equal(existsSync(marker), false);
});

test('repository native selection forwards cancellation and waits for its verifier', { timeout: 10000 }, async t => {
  const { root, image, verifier, marker } = setup(t);
  const started = join(root, 'verifier-started');
  writeFileSync(verifier, `#!/bin/sh\nprintf '%s\\n' "$$" > '${started}'\nexec /bin/sleep 30\n`, { mode: 0o755 });
  const child = spawn('/bin/sh', [join(root, 'bin/oox'), 'run', 'app.oox'], {
    cwd: root, env: { PATH: '/usr/bin:/bin', OOX_NATIVE_IMAGE: image, OOX_NATIVE_VERIFIER: verifier, OOX_NATIVE_MANIFEST_SHA256: 'a'.repeat(64) },
    stdio: 'ignore',
  });
  const closed = new Promise(resolve => child.once('close', (code, signal) => resolve({ code, signal })));
  t.after(async () => { child.kill('SIGTERM'); await closed; });
  for (let attempt = 0; attempt < 100 && !existsSync(started); attempt++) await delay(20);
  assert.equal(existsSync(started), true);
  const verifierPid = Number(readFileSync(started, 'utf8').trim());
  child.kill('SIGTERM');
  const result = await closed;
  assert.equal(result.code, 143);
  assert.equal(result.signal, null);
  assert.throws(() => process.kill(verifierPid, 0), { code: 'ESRCH' });
  assert.equal(existsSync(marker), false);
});

for (const [signal, status] of [['SIGHUP', 129], ['SIGINT', 130], ['SIGTERM', 143]]) {
  test(`repository selection forwards exact ${signal} and reaps its verifier`, { timeout: 10000 }, async t => {
    const { root, image, verifier, marker } = setup(t);
    const started = join(root, 'verifier-started');
    const observed = join(root, 'verifier-signal');
    const program = join(root, 'signal-verifier.mjs');
    writeFileSync(program, `import {writeFileSync} from 'node:fs';
for (const signal of ['SIGHUP', 'SIGINT', 'SIGTERM']) process.on(signal, () => {
  writeFileSync(${JSON.stringify(observed)}, signal); process.exit(0);
});
writeFileSync(${JSON.stringify(started)}, String(process.pid));
setInterval(() => {}, 1000);
`);
    writeFileSync(verifier, `#!/bin/sh\nexec '${process.execPath}' '${program}'\n`, { mode: 0o755 });
    const child = spawn('/bin/sh', [join(root, 'bin/oox'), 'run', 'app.oox'], {
      cwd: root, env: { PATH: '/usr/bin:/bin', OOX_NATIVE_IMAGE: image, OOX_NATIVE_VERIFIER: verifier, OOX_NATIVE_MANIFEST_SHA256: 'a'.repeat(64) },
      stdio: 'ignore',
    });
    const closed = new Promise(resolve => child.once('close', (code, signal) => resolve({ code, signal })));
    let verifierPid;
    t.after(async () => {
      if (verifierPid) { try { process.kill(verifierPid, 'SIGKILL'); } catch {} }
      child.kill('SIGTERM'); await closed;
    });
    for (let attempt = 0; attempt < 200 && !existsSync(started); attempt++) await delay(20);
    assert.equal(existsSync(started), true, 'verifier did not become ready');
    verifierPid = Number(readFileSync(started, 'utf8'));
    child.kill(signal);
    const result = await closed;
    assert.deepEqual(result, { code: status, signal: null });
    assert.equal(readFileSync(observed, 'utf8'), signal);
    assert.throws(() => process.kill(verifierPid, 0), { code: 'ESRCH' });
    verifierPid = undefined;
    assert.equal(existsSync(marker), false);
  });
}
