import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';
import { stageLocalLauncher } from './native-local-launcher.mjs';

const local = process.argv[2] === '--local-build';
assert.equal(process.argv.length, local ? 5 : 3,
  'usage: node native-time-random-smoke.mjs <native-image> | --local-build directory receipt-sha256');
function installedLauncher(image) {
  const manifest = verifyCompilerImage(image);
  for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)),
    readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
  return join(image, manifest.commandEntrypoint);
}
let launcher;
const scratch = mkdtempSync(join(tmpdir(), 'oxide-time-random-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout.toString();
}
let compiled = 0, rejected = 0, faultCases = 0;
function compile(source) {
  const input = join(scratch, `input-${compiled++}.oox`);
  writeFileSync(input, source);
  return run(launcher, ['compile', input, '--resource-profile', 'compiler']);
}
function build(c, sanitized) {
  const path = join(scratch, 'case.c'), binary = join(scratch, 'case');
  writeFileSync(path, c);
  run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary]);
  return binary;
}
function denied(binary, grants, diagnostic) {
  const result = invoke(binary, grants);
  assert.equal(result.status, 1, result.stderr.toString());
  assert.equal(result.stdout.length, 0);
  assert.ok(result.stderr.toString().includes(diagnostic), result.stderr.toString());
  rejected++;
}
function replaceOnce(text, from, to) {
  assert.equal(text.split(from).length, 2, 'unique fault-injection boundary required');
  return text.replace(from, to);
}
const grants = ['--time-random', 'system', 'system'];
try {
  launcher = local ? stageLocalLauncher(scratch, process.argv[3], process.argv[4])
    : installedLauncher(resolve(process.argv[2]));
  const fixtureSource = readFileSync(new URL('../fixtures/time-random.oox', import.meta.url), 'utf8');
  const fixture = compile(fixtureSource);
  const clock = compile('fn main() { println(Clock.now()); }');
  const identifier = compile('fn main() { println(Id.new()); }');
  const noCapability = compile('fn main() { println("must not run"); }');
  const retained = compile(`fn main() {
    let held = Id.new(); let original = String.concat(held, ""); let count = 0;
    println(held);
    while Number.isPositive(Number.subtract(100000, count)) {
      let garbage = String.concat(Id.new(), Id.new());
      count = Number.add(count, 1);
    }
    println(String.equals(held, original)); println(held);
  }`);
  for (const sanitized of [false, true]) {
    let binary = build(fixture, sanitized);
    assert.equal(run(binary, grants), 'time/random checks passed\n');
    for (const [args, diagnostic] of [
      [[], 'time_random capability requires grant'],
      [['--time-random', 'none', 'system'], 'clock provider not granted'],
      [['--time-random', 'system', 'none'], 'random provider not granted'],
      [['--time-random', 'none', 'none'], 'clock provider not granted'],
      [['--time-random', 'bad', 'system'], 'invalid clock grant'],
      [['--time-random', 'system', 'bad'], 'invalid random grant'],
      [[...grants, ...grants], 'duplicate time_random grant'],
      [['--time-random', 'system'], 'invalid native grant arguments'],
    ]) denied(binary, args, diagnostic);
    binary = build(noCapability, sanitized);
    denied(binary, grants, 'time_random capability not declared');
    assert.equal(run(binary, []), 'must not run\n');
    binary = build(clock, sanitized);
    const before = Date.now();
    const value = Number(run(binary, ['--time-random', 'system', 'none']).trim());
    assert.ok(Number.isSafeInteger(value) && value >= before && value <= Date.now(), 'epoch millisecond contract');
    binary = build(identifier, sanitized);
    const ids = new Set();
    for (let i = 0; i < 16; i++) {
      const id = run(binary, ['--time-random', 'none', 'system']).trim();
      assert.match(id, /^[0-9a-f]{32}$/);
      assert.ok(!ids.has(id)); ids.add(id);
    }
    binary = build(retained, sanitized);
    const retainedOutput = run(binary, ['--time-random', 'none', 'system']).trim().split('\n');
    assert.equal(retainedOutput.length, 3);
    assert.match(retainedOutput[0], /^[0-9a-f]{32}$/);
    assert.equal(retainedOutput[1], 'true');
    assert.equal(retainedOutput[2], retainedOutput[0], 'retained ID must match the external pre-collection snapshot');
    for (const [body, output, diagnostic] of [
      ['now->tv_sec=5;now->tv_nsec=123456789;return 0;', '5123\n', ''],
      ['now->tv_sec=-1;now->tv_nsec=0;return 0;', '0\n', ''],
      ['now->tv_sec=INT64_MAX;now->tv_nsec=0;return 0;', '9223372036854775807\n', ''],
      ['now->tv_sec=INT64_MAX/1000;now->tv_nsec=999999999;return 0;', '9223372036854775807\n', ''],
      ['now->tv_sec=5;now->tv_nsec=-1;return 0;', '', 'invalid wall clock'],
      ['now->tv_sec=5;now->tv_nsec=1000000000;return 0;', '', 'invalid wall clock'],
      ['return -1;', '', 'wall clock unavailable'],
    ]) {
      let injected = replaceOnce(clock, 'clock_gettime(CLOCK_REALTIME,&now)', 'test_wall_clock(&now)');
      injected = replaceOnce(injected, 'static V clock_now(void)', `static int test_wall_clock(struct timespec *now){${body}}\nstatic V clock_now(void)`);
      binary = build(injected, sanitized);
      if (diagnostic) denied(binary, grants, diagnostic); else assert.equal(run(binary, grants), output);
      faultCases++;
    }
    for (const [body, output, diagnostic] of [
      ['for(size_t i=0;i<n;++i)((unsigned char *)p)[i]=(unsigned char)i;return 0;', '000102030405060708090a0b0c0d0e0f\n', ''],
      ['return -1;', '', 'random provider unavailable'],
    ]) {
      let injected = replaceOnce(identifier, 'getentropy(bytes,sizeof(bytes))', 'test_entropy(bytes,sizeof(bytes))');
      injected = replaceOnce(injected, 'static V identifier_new(void)', `static int test_entropy(void *p,size_t n){${body}}\nstatic V identifier_new(void)`);
      binary = build(injected, sanitized);
      if (diagnostic) denied(binary, grants, diagnostic); else assert.equal(run(binary, grants), output);
      faultCases++;
    }
  }
  for (const [expression, diagnostic] of [['Clock.now(1)', 'Clock.now expects 0 arguments'], ['Id.new(1)', 'Id.new expects 0 arguments']]) {
    const path = join(scratch, 'invalid.oox'); writeFileSync(path, `fn main() { ${expression}; }`);
    const result = invoke(launcher, ['compile', path, '--resource-profile', 'compiler']);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
    assert.ok(result.stderr.toString().includes(diagnostic), result.stderr.toString());
  }
  const ir = 'oox-bytecode 1\nmodule invalid\nentry main\nfn main\ncall Clock.now 0\npop\nend\n';
  for (const [artifact, diagnostic] of [[ir, 'requires capability time_random'],
    [ir.replace('entry main', 'capability time_random\ncapability time_random\nentry main'), 'duplicate capability time_random']]) {
    const path = join(scratch, 'invalid.ooxbc'); writeFileSync(path, artifact);
    const result = invoke(launcher, ['lower', path, '--resource-profile', 'compiler']);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
    if (local) {
      // The pipeline exposes a generic envelope error. Check the exact
      // diagnostic on the same digest-bound backend input as well.
      assert.match(result.stderr.toString(), /native-error: invalid native backend output/);
      const digest = createHash('sha256').update(artifact).digest('hex');
      const output = run(join(scratch, 'bin/oox-backend'), ['--resource-profile', 'compiler',
        '--config', 'native.input', 'invalid.ooxbc', '--config', 'native.expected_sha256', digest,
        '--source', 'invalid.ooxbc', path]);
      assert.ok(output.startsWith('compiler-error\n') && output.includes(diagnostic), output);
    } else {
      assert.ok(result.stderr.toString().includes(diagnostic), result.stderr.toString());
    }
  }
  const runnable = join(scratch, 'application.oox');
  writeFileSync(runnable, fixtureSource);
  assert.equal(run(launcher, ['run', runnable,
    '--resource-profile', 'compiler', '--', ...grants]), 'time/random checks passed\n');
  const wrongBoundary = invoke(launcher, ['run', runnable, ...grants]);
  assert.equal(wrongBoundary.status, local ? 1 : 64);
  if (local) assert.match(wrongBoundary.stderr.toString(), /compiler options must be configuration grants/);
  assert.equal(wrongBoundary.stdout.length, 0);
  console.log(JSON.stringify({ normalAndSanitized: true, faultCases, runtimeRejections: rejected, compilerRejections: 4,
    ownedIdentifiersAcrossCollection: true, grantsSeparated: true, installedRunVerified: !local,
    ...(local ? { localPipelineRunVerified: true, receiptSha256: process.argv[4] } : {}),
    rustLauncherInvoked: false, productionHostMigrated: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
