import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, linkSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, truncateSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { profileNativeBuilds } from './native-build-profile.mjs';

function fixture(t) {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-build-profile-test-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const source = join(directory, 'source with spaces.c');
  writeFileSync(source, 'int main(void){return 0;}\n');
  return source;
}

test('build profile snapshots sources, fixes flags and environment, and removes executables', t => {
  const source = fixture(t);
  let scratch, clock = 0n;
  const report = profileNativeBuilds([source, source], {
    now: () => (clock += 100n),
    run(command, args, options) {
      scratch = options.cwd;
      assert.equal(command, '/usr/bin/cc');
      assert.deepEqual(args.slice(0, 2), ['-std=c11', '-O2']);
      assert.equal(args[3], '-o');
      assert.ok(args[2].startsWith(scratch));
      assert.deepEqual(options.env, {});
      assert.equal(options.shell, false);
      assert.equal(options.timeout, 170000);
      assert.equal(options.maxBuffer, 2097152);
      writeFileSync(args[4], 'binary', { mode: 0o700 });
      return { status: 0, signal: null, stdout: Buffer.alloc(0), stderr: Buffer.from('warning\n') };
    },
  });
  assert.equal(report.success, true);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(report.diagnosticOnly, true);
  assert.equal(report.builds.length, 2);
  assert.equal(report.builds[0].elapsedNanoseconds, 100);
  assert.equal(report.builds[0].sourceSha256, report.builds[1].sourceSha256);
  assert.equal(report.builds[0].stderr, 'warning\n');
  assert.equal(existsSync(scratch), false);
});

for (const [name, result, binary] of [
  ['nonzero exit', { status: 1 }, true],
  ['signal', { status: null, signal: 'SIGTERM' }, true],
  ['timeout', { error: { code: 'ETIMEDOUT' } }, true],
  ['unexpected stdout', { status: 0, stdout: Buffer.from('extra') }, true],
  ['missing executable', { status: 0 }, false],
  ['empty executable', { status: 0 }, 'empty'],
  ['non-executable file', { status: 0 }, 'mode'],
  ['symlink executable', { status: 0 }, 'symlink'],
  ['set-id executable', { status: 0 }, 'set-id'],
  ['oversized executable', { status: 0 }, 'oversized'],
]) {
  test(`build profile records ${name}, stops, and cleans scratch`, t => {
    const source = fixture(t);
    let scratch, calls = 0, clock = 0n;
    const report = profileNativeBuilds([source, source], {
      now: () => (clock += 1n),
      run(command, args, options) {
        calls++; scratch = options.cwd;
        if (binary && binary !== 'symlink') writeFileSync(args[4],
          binary === 'empty' ? '' : binary === 'oversized' ? Buffer.alloc(8 * 1024 * 1024 + 1) : 'binary', { mode: 0o700 });
        if (binary === 'symlink') symlinkSync(source, args[4]);
        if (binary === 'set-id') chmodSync(args[4], 0o4700);
        if (binary === 'mode') chmodSync(args[4], 0o600);
        return result;
      },
    });
    assert.equal(report.success, false);
    assert.equal(report.builds[0].success, false);
    assert.equal(calls, 1);
    assert.equal(existsSync(scratch), false);
  });
}

test('build profile cleans scratch when the runner throws', t => {
  const source = fixture(t);
  let scratch;
  assert.throws(() => profileNativeBuilds([source], { run(command, args, options) {
    scratch = options.cwd; throw new Error('runner failed');
  } }), /runner failed/);
  assert.equal(existsSync(scratch), false);
});

test('build profile rejects invalid inputs before executing a compiler', t => {
  const source = fixture(t);
  const options = { run() { assert.fail('compiler must not run'); } };
  for (const paths of [[], Array(17).fill(source), [source, `${source}.txt`], [3], ['bad\0.c']]) {
    assert.throws(() => profileNativeBuilds(paths, options));
  }
  writeFileSync(source, '');
  assert.throws(() => profileNativeBuilds([source], options), /invalid C source size/);
});

for (const kind of ['oversized', 'symlink', 'hardlink', 'set-id', 'directory', 'fifo']) {
  test(`build profile refuses ${kind} sources before compiler execution`, t => {
    const source = fixture(t), unsafe = `${source}.unsafe.c`;
    if (kind === 'oversized') { writeFileSync(unsafe, 'x'); truncateSync(unsafe, 16 * 1024 * 1024 + 1); }
    if (kind === 'symlink') symlinkSync(source, unsafe);
    if (kind === 'hardlink') linkSync(source, unsafe);
    if (kind === 'set-id') { writeFileSync(unsafe, 'x'); chmodSync(unsafe, 0o4600); }
    if (kind === 'directory') mkdirSync(unsafe);
    if (kind === 'fifo') {
      const result = spawnSync('/usr/bin/mkfifo', [unsafe], { timeout: 5000 });
      assert.ifError(result.error); assert.equal(result.status, 0);
    }
    assert.throws(() => profileNativeBuilds([source, unsafe], {
      run() { assert.fail('compiler must not run'); },
    }), /invalid evidence file/);
  });
}

test('build profile accepts the exact source ceiling and compiles the captured bytes', t => {
  const source = fixture(t), bytes = Buffer.alloc(16 * 1024 * 1024, 32);
  writeFileSync(source, bytes);
  let calls = 0;
  const report = profileNativeBuilds([source], { run(command, args) {
    calls++;
    writeFileSync(source, 'changed after capture');
    assert.deepEqual(readFileSync(args[2]), bytes);
    writeFileSync(args[4], 'binary', { mode: 0o700 });
    return { status: 0 };
  } });
  assert.equal(calls, 1);
  assert.equal(report.success, true);
  assert.equal(report.builds[0].sourceBytes, bytes.length);
  assert.equal(report.nativeBootstrapAccepted, false);
});

test('Linux system-prefix diagnostic fixes lookup without inheriting the environment', t => {
  const source = fixture(t);
  let scratch;
  const report = profileNativeBuilds([source], {
    platform: 'linux', toolResolution: 'linux-system-prefix',
    run(command, args, options) {
      scratch = options.cwd;
      assert.equal(command, '/usr/bin/cc');
      assert.deepEqual(args.slice(0, 3), ['-std=c11', '-O2', '-B/usr/bin/']);
      assert.equal(args[4], '-o');
      assert.deepEqual(options.env, {});
      assert.equal(options.shell, false);
      assert.equal(options.timeout, 170000);
      assert.equal(options.maxBuffer, 2097152);
      writeFileSync(args[5], 'binary', { mode: 0o700 });
      return { status: 0 };
    },
  });
  assert.equal(report.success, true);
  assert.equal(report.toolResolution, 'linux-system-prefix');
  assert.deepEqual(report.flags, ['-std=c11', '-O2', '-B/usr/bin/']);
  assert.equal(report.diagnosticOnly, true);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(existsSync(scratch), false);
});

test('tool resolution refuses unknown policies and non-Linux prefixes before compiler execution', t => {
  const source = fixture(t);
  for (const options of [
    { toolResolution: 'inherit-path' },
    { toolResolution: '-B/tmp/untrusted/' },
    { toolResolution: 'linux-system-prefix', platform: 'darwin' },
  ]) {
    assert.throws(() => profileNativeBuilds([source], { ...options,
      run() { assert.fail('compiler must not run'); } }), /tool resolution|requires Linux/);
  }
});

test('opt-in O1 is diagnostic only and preserves build containment', t => {
  const source = fixture(t);
  let scratch;
  const report = profileNativeBuilds([source], {
    platform: 'linux', toolResolution: 'linux-system-prefix', optimization: 'O1',
    run(command, args, options) {
      scratch = options.cwd;
      assert.deepEqual(args.slice(0, 3), ['-std=c11', '-O1', '-B/usr/bin/']);
      assert.deepEqual(options.env, {});
      assert.equal(options.timeout, 170000);
      assert.equal(options.maxBuffer, 2097152);
      assert.equal(options.shell, false);
      writeFileSync(args[5], 'binary', { mode: 0o700 });
      return { status: 0 };
    },
  });
  assert.equal(report.success, true);
  assert.equal(report.diagnosticOnly, true);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(existsSync(scratch), false);
});

test('diagnostic optimization refuses arbitrary compiler flags before execution', t => {
  const source = fixture(t);
  for (const optimization of ['O0', 'O3', 'O1 -funsafe-math-optimizations', '', null]) {
    assert.throws(() => profileNativeBuilds([source], { optimization,
      run() { assert.fail('compiler must not run'); } }), /invalid diagnostic optimization/);
  }
});

test('diagnostic O1 CLI reports real builds without bootstrap acceptance', t => {
  const source = fixture(t);
  const result = spawnSync(process.execPath, [fileURLToPath(new URL('./native-build-profile.mjs', import.meta.url)),
    ...(process.platform === 'linux' ? ['--linux-system-prefix'] : []), '--diagnostic-o1', source],
  { encoding: 'utf8', timeout: 30000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  const report = JSON.parse(result.stdout);
  assert.equal(report.success, true);
  assert.equal(report.diagnosticOnly, true);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(report.flags[1], '-O1');
});

for (const failure of [null, 'output', 'stderr', 'status', 'signal', 'timeout']) {
  test(`diagnostic execution checks compare exact bytes and stop on ${failure ?? 'success'}`, t => {
    const source = fixture(t);
    let scratch, calls = 0;
    const report = profileNativeBuilds([source, source], {
      checks: [{ name: 'exact', args: ['literal;not-a-shell'], expectedStdout: Buffer.from('expected\n') }],
      run(command, args, options) {
        calls++;
        scratch = options.cwd;
        assert.deepEqual(options.env, {});
        assert.equal(options.timeout, 170000);
        assert.equal(options.maxBuffer, 2097152);
        assert.equal(options.shell, false);
        if (command === '/usr/bin/cc') {
          writeFileSync(args[4], 'binary', { mode: 0o700 });
          return { status: 0 };
        }
        assert.ok(command.startsWith(scratch));
        assert.deepEqual(args, ['literal;not-a-shell']);
        return { status: failure === 'status' ? 1 : 0,
          stdout: Buffer.from(failure === 'output' ? 'different\n' : 'expected\n'),
          stderr: Buffer.from(failure === 'stderr' ? 'warning\n' : ''),
          signal: failure === 'signal' ? 'SIGTERM' : null,
          error: failure === 'timeout' ? { code: 'ETIMEDOUT' } : undefined };
      },
    });
    assert.equal(report.success, failure === null);
    assert.equal(report.nativeBootstrapAccepted, false);
    assert.equal(calls, failure === null ? 4 : 2);
    assert.equal(report.builds[0].executionChecks[0].success, failure === null);
    assert.equal(existsSync(scratch), false);
  });
}

test('execution check validation refuses malformed or unbounded workloads before building', t => {
  const source = fixture(t);
  const good = { name: 'exact', args: [], expectedStdout: Buffer.alloc(0) };
  for (const checks of [null, Array(17).fill(good), [{ ...good, name: '../escape' }],
    [{ ...good, args: ['bad\0arg'] }], [{ ...good, args: Array(257).fill('arg') }],
    [{ ...good, args: ['x'.repeat(4097)] }], [{ ...good, expectedStdout: 'text' }],
    [{ ...good, expectedStdout: Buffer.alloc(2097153) }]]) {
    assert.throws(() => profileNativeBuilds([source], { checks,
      run() { assert.fail('compiler must not run'); } }), /invalid/);
  }
});

test('sanitized profiling fixes O1 flags and preserves empty environment and bounds', t => {
  const source = fixture(t);
  const report = profileNativeBuilds([source], { optimization: 'O1', sanitized: true,
    platform: 'linux', toolResolution: 'linux-system-prefix',
    checks: [{ name: 'exact', args: [], expectedStdout: Buffer.from('ok') }],
    run(command, args, options) {
      assert.deepEqual(options.env, {});
      assert.equal(options.timeout, 170000);
      assert.equal(options.maxBuffer, 2097152);
      assert.equal(options.shell, false);
      if (command === '/usr/bin/cc') {
        assert.deepEqual(args.slice(0, 5), ['-std=c11', '-O1', '-fsanitize=address,undefined',
          '-fno-sanitize-recover=all', '-B/usr/bin/']);
        writeFileSync(args[args.indexOf('-o') + 1], 'binary', { mode: 0o700 });
        return { status: 0 };
      }
      return { status: 0, stdout: Buffer.from('ok') };
    } });
  assert.equal(report.success, true);
  assert.equal(report.nativeBootstrapAccepted, false);
});

test('sanitizer options cannot silently weaken the fixed diagnostic profile', t => {
  const source = fixture(t);
  for (const options of [{ sanitized: 'address' }, { sanitized: null }, { sanitized: true },
    { sanitized: true, optimization: 'O2' }]) {
    assert.throws(() => profileNativeBuilds([source], { ...options,
      run() { assert.fail('must not build'); } }), /sanitiz/);
  }
});

test('real sanitized diagnostic refuses an out-of-bounds workload', t => {
  const source = fixture(t);
  writeFileSync(source, '#include <stdlib.h>\nint main(int argc,char **argv){volatile int values[1]={0};values[atoi(argv[1])]=argc;return values[0];}\n');
  const report = profileNativeBuilds([source], { optimization: 'O1', sanitized: true,
    toolResolution: process.platform === 'linux' ? 'linux-system-prefix' : 'default',
    checks: [{ name: 'bounds', args: ['2'], expectedStdout: Buffer.alloc(0) }] });
  assert.equal(report.success, false);
  assert.equal(report.nativeBootstrapAccepted, false);
  const check = report.builds[0].executionChecks[0];
  assert.equal(check.success, false);
  assert.match(check.stderr, /AddressSanitizer|runtime error/);
});

test('Linux system-prefix failure remains a failed diagnostic and cleans scratch', t => {
  const source = fixture(t);
  let scratch, calls = 0;
  const report = profileNativeBuilds([source, source], {
    platform: 'linux', toolResolution: 'linux-system-prefix',
    run(command, args, options) {
      calls++; scratch = options.cwd;
      return { status: 1, stderr: Buffer.from('linker failed\n') };
    },
  });
  assert.equal(calls, 1);
  assert.equal(report.success, false);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(report.builds[0].stderr, 'linker failed\n');
  assert.equal(existsSync(scratch), false);
});
