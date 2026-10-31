import assert from 'node:assert/strict';
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readlinkSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

function setup(t) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-linux-gate-unit-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  writeFileSync(join(bin, 'uname'), '#!/bin/sh\nprintf "Linux\\n"\n', { mode: 0o700 });
  const marker = join(root, 'node-executed');
  writeFileSync(join(bin, 'node'), `#!/bin/sh\n: > '${marker}'\nexit 99\n`, { mode: 0o700 });
  const invoke = args => spawnSync('/bin/sh', [new URL('./linux-native-check.sh', import.meta.url).pathname, ...args], {
    cwd: root, env: { PATH: `${bin}:/usr/bin:/bin` }, encoding: 'utf8', timeout: 3000,
  });
  return { root, bin, marker, invoke };
}

function successfulPreflight(root, bin, action = '') {
  mkdirSync(join(root, 'build'));
  writeFileSync(join(root, 'build', 'native-compiler.c'), 'compiler reference');
  writeFileSync(join(root, 'build', 'native-driver.c'), 'driver reference');
  writeFileSync(join(bin, 'node'), `#!/bin/sh\n${action}\nprintf '{}\\n'\n`, { mode: 0o700 });
}

for (const kind of ['directory', 'file', 'symlink', 'dangling symlink']) {
  test(`Linux runner refuses ${kind} created during preflight without overwriting it`, t => {
    const { root, bin, invoke } = setup(t);
    const destination = join(root, 'evidence');
    const target = join(root, 'foreign');
    mkdirSync(target);
    writeFileSync(join(target, 'platform.json'), 'foreign evidence');
    writeFileSync(join(target, 'toolchain.log'), 'foreign toolchain');
    const action = kind === 'directory' ? `mkdir '${destination}'\nprintf original > '${destination}/platform.json'`
      : kind === 'file' ? `printf original > '${destination}'`
      : `ln -s '${kind === 'symlink' ? target : join(root, 'missing')}' '${destination}'`;
    successfulPreflight(root, bin, action);
    const result = invoke([destination]);
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /cannot create evidence directory exclusively/);
    assert.equal(readFileSync(join(target, 'platform.json'), 'utf8'), 'foreign evidence');
    assert.equal(readFileSync(join(target, 'toolchain.log'), 'utf8'), 'foreign toolchain');
    if (kind === 'directory') {
      assert.equal(readFileSync(join(destination, 'platform.json'), 'utf8'), 'original');
      assert.equal(existsSync(join(destination, 'toolchain.log')), false);
    }
    if (kind === 'file') assert.equal(readFileSync(destination, 'utf8'), 'original');
    if (kind.includes('symlink')) {
      assert.equal(lstatSync(destination).isSymbolicLink(), true);
      assert.equal(readlinkSync(destination), kind === 'symlink' ? target : join(root, 'missing'));
    }
  });
}

test('Linux runner requires an existing evidence parent without creating it', t => {
  const { root, bin, invoke } = setup(t);
  successfulPreflight(root, bin);
  const parent = join(root, 'missing');
  const result = invoke([join(parent, 'evidence')]);
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /cannot create evidence directory exclusively/);
  assert.equal(existsSync(parent), false);
});

for (const args of [[], ['one', 'two']]) {
  test(`Linux runner rejects ${args.length} arguments before invoking tools`, t => {
    const { marker, invoke } = setup(t);
    const result = invoke(args);
    assert.ifError(result.error);
    assert.equal(result.status, 64);
    assert.match(result.stderr, /usage:/);
    assert.equal(existsSync(marker), false);
  });
}

for (const kind of ['directory', 'file', 'symlink', 'dangling symlink']) {
  test(`Linux runner refuses existing evidence ${kind} without invoking tools`, t => {
    const { root, marker, invoke } = setup(t);
    const destination = join(root, 'evidence');
    const preserved = join(root, 'preserved');
    writeFileSync(preserved, 'original');
    if (kind === 'directory') mkdirSync(destination);
    if (kind === 'file') writeFileSync(destination, 'original');
    if (kind === 'symlink') symlinkSync(preserved, destination);
    if (kind === 'dangling symlink') symlinkSync(join(root, 'missing'), destination);
    const result = invoke([destination]);
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /evidence directory must not exist/);
    assert.equal(existsSync(marker), false);
    assert.equal(readFileSync(preserved, 'utf8'), 'original');
    if (kind === 'file') assert.equal(readFileSync(destination, 'utf8'), 'original');
  });
}

for (const suffix of [['--expect-arch'], ['--arch', 'x64'], ['--expect-arch', 'bad'], ['--expect-arch', 'x64', 'extra']]) {
  test(`Linux runner rejects architecture arguments ${suffix.join(' ')} before writes`, t => {
    const { root, marker, invoke } = setup(t);
    const destination = join(root, 'evidence');
    const result = invoke([destination, ...suffix]);
    assert.equal(result.status, 64);
    assert.equal(existsSync(marker), false);
    assert.equal(existsSync(destination), false);
  });
}

for (const architecture of ['x64', 'arm64']) {
  test(`Linux runner stops after rejected ${architecture} preflight without writes`, t => {
    const { root, marker, invoke } = setup(t);
    const destination = join(root, 'evidence');
    const result = invoke([destination, '--expect-arch', architecture]);
    assert.equal(result.status, 99);
    assert.equal(existsSync(marker), true);
    assert.equal(existsSync(destination), false);
  });
}

test('Linux runner rejects invalid descriptor options before tool invocation or writes', t => {
  const { root, marker, invoke } = setup(t);
  const destination = join(root, 'evidence');
  for (const args of [['--fd-limit'], ...['', '0', '015', '032', '15', '1025', '-32', '+32', '32.0', '1e2', '999999999999999999999999'].map(value => ['--fd-limit', value]),
    ['--fd-limit', '32', '--fd-limit', '64'], ['--expect-arch', 'arm64', '--expect-arch', 'arm64']]) {
    const result = invoke([destination, ...args]);
    assert.equal(result.status, 64, args.join(' '));
    assert.equal(existsSync(marker), false);
    assert.equal(existsSync(destination), false);
  }
});

test('Linux runner rejects malformed or duplicate optimization selectors before tools or writes', t => {
  const { root, marker, invoke } = setup(t);
  const destination = join(root, 'evidence');
  for (const args of [['--build-optimization'],
    ...['', 'O0', 'O3', 'o1', '-O1', 'O1 -Dunsafe'].map(value => ['--build-optimization', value]),
    ['--build-optimization', 'O1', '--build-optimization', 'O2']]) {
    assert.equal(invoke([destination, ...args]).status, 64);
    assert.equal(existsSync(marker), false);
    assert.equal(existsSync(destination), false);
  }
});

test('Linux runner accepts canonical limits and either option order before preflight refusal', t => {
  const { root, marker, invoke } = setup(t);
  for (const limit of ['16', '32', '1024']) {
    for (const args of [['--fd-limit', limit], ['--fd-limit', limit, '--expect-arch', 'arm64'],
      ['--expect-arch', 'x64', '--fd-limit', limit]]) {
      const destination = join(root, 'evidence');
      assert.equal(invoke([destination, ...args]).status, 99);
      assert.equal(existsSync(marker), true);
      assert.equal(existsSync(destination), false);
    }
  }
});

test('Linux runner rejects malformed address-space limits before tools or writes', t => {
  const { root, marker, invoke } = setup(t);
  const destination = join(root, 'evidence');
  for (const args of [['--address-space-mib'],
    ...['', '0', '63', '4097', '064', '-64', '+64', '64.0', '1e2', '99999999999999999999'].map(value => ['--address-space-mib', value]),
    ['--address-space-mib', '64', '--address-space-mib', '128']]) {
    assert.equal(invoke([destination, ...args]).status, 64);
    assert.equal(existsSync(marker), false);
    assert.equal(existsSync(destination), false);
  }
});

test('Linux runner accepts address-space boundaries and all resource option orders', t => {
  const { root, invoke } = setup(t);
  const options = [['--expect-arch', 'arm64'], ['--fd-limit', '32'], ['--address-space-mib', '64']];
  for (const order of [[0,1,2], [0,2,1], [1,0,2], [1,2,0], [2,0,1], [2,1,0]]) {
    const destination = join(root, 'evidence');
    assert.equal(invoke([destination, ...order.flatMap(index => options[index])]).status, 99);
    assert.equal(existsSync(destination), false);
  }
  for (const limit of ['64', '4096']) assert.equal(invoke([join(root, 'evidence'), '--address-space-mib', limit]).status, 99);
});

test('Linux runner refuses malformed duplicate and unpaired CPU options before tools or writes', t => {
  const { root, marker, invoke } = setup(t);
  const destination = join(root, 'evidence');
  for (const args of [['--cpu-seconds'],
    ...['', '0', '191', '01', '-1', '+1', '1.0', '1e2', '1;touch bad', '99999999999999999999999'].map(value => ['--cpu-seconds', value]),
    ['--cpu-seconds', '3', '--cpu-seconds', '3'], ['--cpu-seconds', '3', '--cpu-seconds', '4']]) {
    const result = invoke([destination, ...args]);
    assert.ifError(result.error);
    assert.equal(result.status, 64, args.join(' '));
    assert.equal(existsSync(marker), false);
    assert.equal(existsSync(destination), false);
  }
});

test('CPU configuration cannot bypass the Linux-only guard or create evidence on another host', t => {
  const { root, bin, marker, invoke } = setup(t);
  writeFileSync(join(bin, 'uname'), '#!/bin/sh\nprintf "Darwin\\n"\n', { mode: 0o700 });
  const destination = join(root, 'evidence');
  const result = invoke([destination, '--cpu-seconds', '3']);
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Linux native check requires Linux/);
  assert.equal(existsSync(marker), false);
  assert.equal(existsSync(destination), false);
});

test('Linux runner accepts CPU boundaries and all five option orders before preflight refusal', t => {
  const { root, marker, invoke } = setup(t);
  const destination = join(root, 'evidence');
  const options = [['--cpu-seconds', '3'], ['--expect-arch', 'arm64'], ['--fd-limit', '32'],
    ['--address-space-mib', '64'], ['--build-optimization', 'O1']];
  const permutations = items => items.length ? items.flatMap((item, index) =>
    permutations(items.filter((_, i) => i !== index)).map(rest => [item, ...rest])) : [[]];
  for (const order of permutations(options)) {
    const result = invoke([destination, ...order.flat()]);
    assert.ifError(result.error);
    assert.equal(result.status, 99, result.stderr);
    assert.equal(existsSync(marker), true);
    assert.equal(existsSync(destination), false);
  }
  for (const limit of ['1', '190']) assert.equal(invoke([destination, '--cpu-seconds', limit]).status, 99);
});

for (const [failedGate, status, options] of [['script-tests', 17, []], ['completion', 23, []], [null, 0, []],
  [null, 0, ['--fd-limit', '32', '--expect-arch', 'arm64']],
  ['concurrent-soak', 31, ['--fd-limit', '32']],
  [null, 0, ['--address-space-mib', '64']],
  [null, 0, ['--address-space-mib', '64', '--fd-limit', '32', '--expect-arch', 'arm64']],
  ['queued-shutdown', 32, ['--address-space-mib', '64', '--expect-arch', 'arm64', '--fd-limit', '32']],
  [null, 0, ['--build-optimization', 'O1', '--address-space-mib', '64', '--fd-limit', '32', '--expect-arch', 'arm64']],
  [null, 0, ['--expect-arch', 'arm64', '--build-optimization', 'O2']],
  ['image-bootstrap', 33, ['--build-optimization', 'O1']],
  [null, 0, ['--cpu-seconds', '3']],
  [null, 0, ['--cpu-seconds', '1']],
  [null, 0, ['--cpu-seconds', '190']],
  [null, 0, ['--cpu-seconds', '3', '--fd-limit', '32', '--expect-arch', 'arm64']],
  [null, 0, ['--build-optimization', 'O1', '--cpu-seconds', '3', '--address-space-mib', '64', '--fd-limit', '32', '--expect-arch', 'arm64']],
  ['concurrent-soak', 31, ['--cpu-seconds', '3']],
  ['queued-shutdown', 32, ['--fd-limit', '32', '--cpu-seconds', '3', '--address-space-mib', '64']],
  ['image-bootstrap', 33, ['--cpu-seconds', '3', '--build-optimization', 'O1']]]) {
  test(`Linux runner journals ${failedGate ?? 'successful completion'} ${options.join(' ')} without continuing after failure`, t => {
    const { root, bin } = setup(t);
    successfulPreflight(root, bin);
    mkdirSync(join(root, 'fixtures'));
    writeFileSync(join(root, 'fixtures', 'native-empty-environment-compiler.c'),
      readFileSync(new URL('../fixtures/native-empty-environment-compiler.c', import.meta.url)));
    mkdirSync(join(root, 'scripts'));
    writeFileSync(join(root, 'scripts', 'build-native-image-verifier.sh'), '#!/bin/sh\nexit 0\n');
    const failure = failedGate === 'script-tests' ? 'test "$1" != --test || exit 17'
      : failedGate === 'completion' ? 'case "$1" in *linux-native-evidence.mjs) exit 23 ;; esac'
      : failedGate === 'concurrent-soak' ? 'case "$*" in *--concurrent*) exit 31 ;; esac'
      : failedGate === 'queued-shutdown' ? 'case "$*" in *--queued-shutdown*) exit 32 ;; esac'
      : failedGate === 'image-bootstrap' ? 'case "$*" in *--from-image*) exit 33 ;; esac' : '';
    const calls = join(root, 'node-calls');
    writeFileSync(join(bin, 'node'), `#!/bin/sh\nprintf '%s\\n' "$*" >> '${calls}'\n${failure}\nprintf '{}\\n'\n`, { mode: 0o700 });
    const environment = join(bin, 'isolated-environment');
    writeFileSync(environment, `#!/bin/sh
shift
if [ "$1" = /usr/bin/cc ]; then
  while [ "$1" != -o ]; do shift; done
  shift
  printf '#!/bin/sh\\nprintf "native compiler environment probe\\\\n"\\n' > "$1"
  chmod 700 "$1"
  exit 0
fi
exec "$@"
`, { mode: 0o700 });
    const runner = join(root, 'runner.sh');
    writeFileSync(runner, readFileSync(new URL('./linux-native-check.sh', import.meta.url), 'utf8')
      .replaceAll('/usr/bin/env', `'${environment}'`));
    const destination = join(root, 'evidence');
    const result = spawnSync('/bin/sh', [runner, destination, ...options], {
      cwd: root, env: { PATH: `${bin}:/usr/bin:/bin` }, encoding: 'utf8', timeout: 3000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stderr);
    const rows = readFileSync(join(destination, 'gates.tsv'), 'utf8').trim().split('\n');
    const gates = ['compiler-build', 'compiler-execution', 'compiler-output', 'script-tests', 'seed-bootstrap',
      'image-bootstrap', 'verifier-build', 'process', 'process-admission', 'tcp',
      'selection', 'concurrent-soak', 'queued-shutdown', 'completion'];
    const last = failedGate ? gates.indexOf(failedGate) : gates.length - 1;
    assert.equal(rows.length, (last + 1) * 2);
    for (let index = 0; index <= last; index++) {
      assert.equal(rows[index * 2], `${gates[index]}\tstarted`);
      assert.equal(rows[index * 2 + 1], `${gates[index]}\t${gates[index] === failedGate ? 'failed' : 'passed'}\t${gates[index] === failedGate ? status : 0}`);
    }
    assert.equal(existsSync(join(destination, 'seed-bootstrap.json')), failedGate !== 'script-tests');
    assert.equal(result.stdout.includes('Linux native check complete'), failedGate === null);
    const invocations = readFileSync(calls, 'utf8').trim().split('\n');
    const bootstrapCalls = invocations.filter(line => line.startsWith('scripts/native-bootstrap-verify.mjs '));
    assert.equal(bootstrapCalls.length, failedGate === 'script-tests' ? 0 : 2);
    const optimizationIndex = options.indexOf('--build-optimization');
    const buildOptions = optimizationIndex < 0 ? [] : ['--build-optimization', options[optimizationIndex + 1]];
    for (const [index, line] of bootstrapCalls.entries()) {
      assert.equal(line, ['scripts/native-bootstrap-verify.mjs',
        ...(index ? ['--from-image', `${destination}/seed-image`] : []), '--export',
        `${destination}/${index ? 'compiler-image' : 'seed-image'}`, ...buildOptions].join(' '));
    }
    assert.equal(invocations.filter(line => line.includes('--build-optimization')).length,
      buildOptions.length ? bootstrapCalls.length : 0);
    const soakCalls = invocations.filter(line => line.startsWith('scripts/native-service-soak.mjs '));
    const cpuIndex = options.indexOf('--cpu-seconds');
    const cpuValue = cpuIndex < 0 ? null : options[cpuIndex + 1];
    assert.equal(soakCalls.length, gates.indexOf('concurrent-soak') > last ? 0
      : gates.indexOf('queued-shutdown') > last ? 1 : 2);
    for (const line of soakCalls) {
      assert.equal(line.includes('--fd-limit=32'), options.includes('--fd-limit'));
      assert.equal(line.includes('--address-space-mib=64'), options.includes('--address-space-mib'));
      assert.equal(line.includes('--cpu-seconds='), cpuValue !== null);
      assert.equal(line.includes('--expect-arch'), false);
      assert.equal(line.includes('--peak-resources'), true);
      const mode = line.includes('--queued-shutdown') ? '--queued-shutdown' : '--concurrent';
      assert.equal(line, ['scripts/native-service-soak.mjs', `${destination}/compiler-image`, mode,
        '--peak-resources', ...(options.includes('--fd-limit') ? ['--fd-limit=32'] : []),
        ...(options.includes('--address-space-mib') ? ['--address-space-mib=64'] : []),
        ...(cpuValue === null ? [] : [`--cpu-seconds=${cpuValue}`])].join(' '));
    }
    assert.equal(invocations.filter(line => line.includes('--fd-limit')).length,
      options.includes('--fd-limit') ? soakCalls.length : 0);
    assert.equal(invocations.filter(line => line.includes('--address-space-mib')).length,
      options.includes('--address-space-mib') ? soakCalls.length : 0);
    assert.equal(invocations.filter(line => line.includes('--cpu-seconds')).length,
      options.includes('--cpu-seconds') ? soakCalls.length : 0);
  });
}
