import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';

assert.equal(process.argv.length, 3, 'usage: native-build-publication-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-publication-policy-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
  return result.stdout;
}
let cases = 0;
try {
  // Compile the exact production dispatch prefix without the unrelated compiler/backend imports.
  const production = readFileSync(new URL('../oox-native.oox', import.meta.url), 'utf8');
  const start = production.indexOf('fn main() -> String {\n');
  const end = production.indexOf('    if String.equals(mode, "build-bytecode") {', start);
  assert.ok(start >= 0 && end > start);
  const source = join(scratch, 'publication.oox');
  writeFileSync(source, production.slice(start, end) + '    Runtime.fail("unsupported publication operation");\n    return "";\n}\n');
  const c = join(scratch, 'publication.c');
  writeFileSync(c, run(join(image, 'bin/oox'), ['compile', source, '--resource-profile', 'compiler']));
  const fixtureC = join(scratch, 'fixture.c'), executable = join(scratch, 'fixture');
  writeFileSync(fixtureC, '#include <stdio.h>\nint main(void){puts("published build");return 0;}\n');
  run('/usr/bin/cc', ['-std=c11', '-O2', fixtureC, '-o', executable]);
  for (const sanitized of [false, true]) {
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), c, '-o', binary]);
    const destination = join(scratch, sanitized ? 'sanitized destination' : 'destination with spaces');
    const receiptPath = join(scratch, 'receipt');
    const receipt = run(binary, ['--config', 'compiler.mode', 'create-build-destination', '--directory-new', 'build.destination', destination]);
    assert.match(receipt.toString(), /^\d+:\d+\n$/);
    assert.equal(statSync(destination).mode & 0o777, 0o700); cases++;
    const existing = invoke(binary, ['--config', 'compiler.mode', 'create-build-destination', '--directory-new', 'build.destination', destination]);
    assert.equal(existing.status, 1); assert.equal(existing.stdout.length, 0); cases++;
    function publish({ identity = receipt, output = true, input = executable } = {}) {
      writeFileSync(receiptPath, identity);
      return invoke(binary, ['--config', 'compiler.mode', 'publish-build-destination',
        '--source', 'build.receipt', receiptPath, '--directory-read', 'build.destination', destination,
        '--asset', 'build.executable', input,
        ...(output ? ['--output-executable', 'build.program', join(destination, 'program')] : [])]);
    }
    const noncanonical = [Buffer.concat([receipt, Buffer.from('extra\n')]),
      Buffer.concat([receipt, receipt]), Buffer.concat([receipt, Buffer.from('\n')]),
      receipt.subarray(0, receipt.length - 1), Buffer.from(receipt.toString().replace('\n', '\r\n')),
      Buffer.concat([receipt, Buffer.from([0])]), Buffer.alloc(0)];
    for (const identity of noncanonical) {
      const result = publish({ identity });
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), /identity.*differ/);
      assert.equal(existsSync(join(destination, 'program')), false); cases++;
    }
    const empty = join(scratch, 'empty'); writeFileSync(empty, '');
    for (const [options, diagnostic] of [[{ identity: '0:0\n' }, /identity.*differ/],
      [{ output: false }, /publication not acknowledged/], [{ input: empty }, /snapshot is empty/]]) {
      const result = publish(options);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic);
      assert.equal(existsSync(join(destination, 'program')), false); cases++;
    }
    chmodSync(destination, 0o755);
    const permissions = publish();
    assert.equal(permissions.status, 1); assert.equal(permissions.stdout.length, 0);
    assert.match(permissions.stderr.toString(), /permissions differ/); cases++;
    chmodSync(destination, 0o700);
    const published = publish();
    assert.equal(published.status, 0, published.stderr.toString()); assert.equal(published.stderr.length, 0);
    assert.equal(published.stdout.toString(), 'native build publication complete\n');
    assert.equal(statSync(join(destination, 'program')).mode & 0o777, 0o755);
    assert.deepEqual(readFileSync(join(destination, 'program')), readFileSync(executable));
    assert.equal(run(join(destination, 'program'), []).toString(), 'published build\n'); cases++;
    const committed = readFileSync(join(destination, 'program'));
    const inode = statSync(join(destination, 'program')).ino;
    const rejectedReplacement = publish({ identity: noncanonical[0], input: empty });
    assert.equal(rejectedReplacement.status, 1); assert.equal(rejectedReplacement.stdout.length, 0);
    assert.match(rejectedReplacement.stderr.toString(), /identity.*differ/);
    assert.deepEqual(readFileSync(join(destination, 'program')), committed);
    assert.equal(statSync(join(destination, 'program')).ino, inode); cases++;
  }
  console.log(JSON.stringify({ cases, normalAndSanitized: true, exactProductionDispatch: true,
    fullCompilerEntrypointVerified: false, nativeBootstrapAccepted: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
