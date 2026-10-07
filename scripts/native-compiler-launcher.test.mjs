import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import test from 'node:test';

// Mock compilers exercise launcher behavior; the image smoke uses the real native compiler.
function setup(t, body = 'printf "oox-bytecode 1\\nfixture\\n"') {
  const root = mkdtempSync(join(tmpdir(), 'oxide-cli-unit-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'image with spaces', 'bin');
  mkdirSync(bin, { recursive: true });
  const launcher = join(bin, 'oox');
  copyFileSync(new URL('./native-compiler-launcher.sh', import.meta.url), launcher);
  writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
  const source = join(root, 'hello.oox');
  writeFileSync(source, 'fixture source');
  const invoke = args => spawnSync('/bin/sh', [launcher, ...args], {
    cwd: root, env: { ...process.env, OOX_TEST_SECRET: 'must-not-leak' },
    encoding: 'utf8', timeout: 10000,
  });
  return { root, launcher, bin, source, invoke };
}

test('native launcher preserves literal paths and grants and clears compiler environment', t => {
  const { root, invoke } = setup(t, 'test -z "${OOX_TEST_SECRET-}" || exit 9\nprintf "oox-bytecode 1\\n"\nprintf "<%s>\\n" "$@"');
  const input = 'source with spaces;$(touch injected).oox';
  const result = invoke(['bytecode', input, '--source', 'nested/lib.oox', 'library with spaces.oox']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  assert.equal(result.stdout, `oox-bytecode 1\n<--config>\n<compiler.mode>\n<bytecode>\n<--config>\n<compiler.input>\n<${input}>\n<--source>\n<${input}>\n<${join(realpathSync(root), input)}>\n<--source>\n<nested/lib.oox>\n<library with spaces.oox>\n`);
  assert.equal(existsSync(join(root, 'injected')), false);
});

for (const mode of ['bytecode', 'compile', 'lower', 'run', 'build', 'serve']) {
  test(`native launcher rejects compiler-result errors in ${mode}`, t => {
    const { source, root, invoke } = setup(t, 'printf "compiler-error\\nfixture diagnostic\\n"');
    const destination = join(root, 'new-build');
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : []),
      ...(mode === 'serve' ? ['--', '--listen', '127.0.0.1:0', '100'] : [])]);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, 'compiler-error\nfixture diagnostic\n');
    assert.equal(existsSync(destination), false);
  });
}

test('native launcher preserves native runtime failure status and diagnostics', t => {
  const { source, invoke } = setup(t, 'printf "partial output"\nprintf "native-error: fixture\\n" >&2\nexit 7');
  const result = invoke(['compile', source]);
  assert.equal(result.status, 7);
  assert.equal(result.stdout, '');
  assert.equal(result.stderr, 'native-error: fixture\n');
});

test('native serve selects service only for application and keeps compiler grants separate', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { source, invoke } = setup(t, `if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\n'; else printf '%s\\n' '${c}'; fi`);
  const result = invoke(['serve', source, '--config', 'compiler.only', 'secret', '--',
    '--listen', '127.0.0.1:0', '100', '--config', 'application.key', 'literal value']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  assert.equal(result.stdout, '<--resource-profile>\n<service>\n<--listen>\n<127.0.0.1:0>\n<100>\n<--config>\n<application.key>\n<literal value>\n');
});

test('native serve rejects missing, duplicate or overridden listener/profile grants before compiling', t => {
  const { source, invoke } = setup(t, 'exit 99');
  for (const options of [[], ['--'], ['--', '--listen', '127.0.0.1:0', '100', '--listen', '127.0.0.1:0', '100'],
    ['--', '--listen', '127.0.0.1:0', '100', '--resource-profile', 'default'],
    ['--', '--listen', '127.0.0.1:0'], ['--', '--unknown']]) {
    const result = invoke(['serve', source, ...options]);
    assert.ok([1, 64].includes(result.status), result.stderr);
    assert.equal(result.stdout, '');
  }
});

for (const [signal, status, observed] of [['SIGINT', 130, 'TERM'], ['SIGTERM', 143, 'TERM']]) {
  test(`native serve normalizes ${signal} to TERM, reaps the application and removes scratch`, async t => {
    const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\n#include <signal.h>\n#include <unistd.h>\nstatic volatile sig_atomic_t stopped;static void stop(int s){stopped=s;}\nint main(void){signal(SIGINT,stop);signal(SIGTERM,stop);printf("ready:%s\\n",__FILE__);fflush(stdout);while(!stopped)pause();puts(stopped==SIGINT?"INT":"TERM");return 0;}';
    const { root, launcher, source } = setup(t, `if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\n'; else printf '%s\\n' '${c}'; fi`);
    const child = spawn('/bin/sh', [launcher, 'serve', source, '--', '--listen', '127.0.0.1:0', '100'], { cwd: root, env: {} });
    let stdout = '', stderr = '';
    child.stdout.on('data', data => { stdout += data; });
    child.stderr.on('data', data => { stderr += data; });
    const closed = new Promise((resolve, reject) => {
      child.once('error', reject);
      child.once('close', (status, signal) => resolve({ status, signal }));
    });
    try {
      for (let i = 0; i < 500 && !stdout.includes('\n'); i++) await delay(10);
      assert.ok(stdout.startsWith('ready:'), stderr);
      const temporarySource = stdout.split('\n')[0].slice('ready:'.length);
      child.kill(signal);
      assert.deepEqual(await closed, { status, signal: null });
      assert.equal(stdout, `ready:${temporarySource}\n${observed}\n`);
      assert.equal(stderr, '');
      assert.equal(existsSync(dirname(temporarySource)), false);
    } finally {
      if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
      await closed;
    }
  });
}

for (const payload of ['empty', 'wrong-header', 'truncated-error']) {
  test(`native launcher rejects invalid output envelope ${payload}`, t => {
    const body = payload === 'empty' ? ':' : `printf '${payload}'`;
    const { source, invoke } = setup(t, body);
    const result = invoke(['compile', source]);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /invalid output envelope/);
  });
}

test('native launcher missing executable never falls back to Rust', t => {
  const { source, bin, invoke } = setup(t);
  rmSync(join(bin, 'oox-native'));
  const result = invoke(['bytecode', source]);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /no Rust fallback/);
});

test('native launcher validates usage before invoking the compiler', t => {
  const { invoke } = setup(t, 'exit 99');
  for (const args of [[], ['serve'], ['run'], ['build', 'source.oox']]) {
    const result = invoke(args);
    assert.equal(result.status, 64, result.stderr);
    assert.equal(result.stdout, '');
  }
  const help = invoke(['--help']);
  assert.equal(help.status, 0);
  assert.match(help.stdout, /usage:/);
});

test('native run isolates compiler options from literal application grants and clears application environment', t => {
  const { root, bin, source, invoke } = setup(t);
  const log = join(root, 'compiler-arguments');
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\n#include <stdlib.h>\nint main(int argc,char **argv){if(getenv("OOX_TEST_SECRET")||getenv("TMPDIR"))return 9;for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\ntest -z "\${OOX_TEST_SECRET-}" || exit 9\nprintf '<%s>\\n' "$@" >> '${log}'\nif [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\n'; else printf '%s\\n' '${c}'; fi\n`);
  const application = ['--config', 'app.secret', 'literal\n;$(touch injected)', '--source', 'data.txt', 'path with spaces', '--resource-profile', 'default'];
  const result = invoke(['run', source, '--config', 'compiler.setting', '--', '--resource-profile', 'compiler', '--', ...application]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, application.map(value => `<${value}>\n`).join(''));
  const compilerArgs = readFileSync(log, 'utf8');
  assert.ok(compilerArgs.includes('<compiler.setting>\n<-->\n'));
  assert.equal(compilerArgs.match(/<compiler>\n/g)?.length, 2);
  assert.equal(compilerArgs.includes('app.secret'), false);
  assert.equal(compilerArgs.includes('literal'), false);
  assert.equal(existsSync(join(root, 'injected')), false);
});

test('native run does not forward compiler grants when no application separator is present', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\nint main(int argc,char **argv){return argc==1?0:9;}';
  const { source, invoke } = setup(t, `if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\n'; else printf '%s\\n' '${c}'; fi`);
  const result = invoke(['run', source, '--config', 'compiler.only', 'value']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '');
});

test('native run preserves application failure status', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\nint main(void){return 7;}';
  const { source, invoke } = setup(t, `if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\n'; else printf '%s\\n' '${c}'; fi`);
  const result = invoke(['run', source, '--']);
  assert.equal(result.status, 7, result.stderr);
  assert.equal(result.stdout, '');
});

test('native run rejects malformed compiler options before invoking a native stage', t => {
  const { source, invoke } = setup(t, 'exit 99');
  for (const options of [['--config', 'key'], ['--source', 'key'], ['--resource-profile'], ['--unknown']]) {
    const result = invoke(['run', source, ...options]);
    assert.equal(result.status, 64);
    assert.equal(result.stdout, '');
  }
});

test('native build refuses existing directories, files and dangling symlinks', t => {
  const { root, source, invoke } = setup(t, 'exit 99');
  for (const kind of ['directory', 'file', 'symlink']) {
    const path = join(root, kind);
    if (kind === 'directory') mkdirSync(path);
    if (kind === 'file') writeFileSync(path, 'untouched');
    if (kind === 'symlink') symlinkSync(join(root, 'absent'), path);
    const result = invoke(['build', source, path]);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /destination already exists/);
  }
  assert.equal(readFileSync(join(root, 'file'), 'utf8'), 'untouched');
});

test('native build linker failure publishes nothing and cleans its private staging directory', t => {
  const { root, source, invoke } = setup(t, 'if [ "$3" = bytecode ]; then printf "oox-bytecode 1\\n"; else printf "#define _POSIX_C_SOURCE 200809L\\ninvalid C\\n"; fi');
  const destination = join(root, 'failed-build');
  const result = invoke(['build', source, destination]);
  assert.notEqual(result.status, 0);
  assert.equal(result.stdout, '');
  assert.equal(existsSync(destination), false);
  assert.equal(readdirSync(root).some(path => path.startsWith('.oox-build.')), false);
});

for (const mode of ['build', 'run']) {
  test(`native ${mode} validates lower-stage errors and hides intermediate IR`, t => {
    const { root, source, invoke } = setup(t, 'if [ "$3" = bytecode ]; then printf "oox-bytecode 1\\nfixture\\n"; else printf "compiler-error\\nlowering failed\\n"; fi');
    const destination = join(root, 'new-build');
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : [])]);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, 'compiler-error\nlowering failed\n');
    assert.equal(existsSync(destination), false);
    assert.equal(readdirSync(root).some(path => path.startsWith('.oox-build.')), false);
  });
  test(`native ${mode} preserves lower-stage runtime failures without publishing output`, t => {
    const { root, source, invoke } = setup(t, 'if [ "$3" = bytecode ]; then printf "oox-bytecode 1\\nfixture\\n"; else printf "partial C"; printf "native-error: lower quota\\n" >&2; exit 7; fi');
    const destination = join(root, 'new-build');
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : [])]);
    assert.equal(result.status, 7);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, 'native-error: lower quota\n');
    assert.equal(existsSync(destination), false);
  });
}

test('native launcher termination stops and reaps its active compiler child', async t => {
  const { root, bin, launcher, source } = setup(t);
  const pidFile = join(root, 'child.pid');
  writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\nprintf '%s' "$$" > '${pidFile}'\nexec /bin/sleep 30\n`);
  const child = spawn('/bin/sh', [launcher, 'compile', source], { cwd: root, env: {} });
  const completion = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', (status, signal) => resolve({ status, signal }));
  });
  let compilerPid;
  try {
    for (let attempts = 0; attempts < 200; attempts++) {
      if (existsSync(pidFile)) compilerPid = Number(readFileSync(pidFile, 'utf8'));
      if (Number.isSafeInteger(compilerPid) && compilerPid > 0) break;
      await delay(10);
    }
    assert.ok(Number.isSafeInteger(compilerPid) && compilerPid > 0);
    child.kill('SIGTERM');
    const result = await completion;
    assert.deepEqual(result, { status: 143, signal: null });
    assert.throws(() => process.kill(compilerPid, 0), { code: 'ESRCH' });
  } finally {
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
    if (compilerPid) {
      try { process.kill(compilerPid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
    }
    await completion;
  }
});
