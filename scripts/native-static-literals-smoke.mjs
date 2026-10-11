import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-static-literals-smoke.mjs <native-image>');
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)),
  readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-static-literals-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null); assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString()); return result.stdout;
}
const cases = [ ['', false], ['x'.repeat(1024), false], ['x'.repeat(1025), true], ['x'.repeat(32769), true],
  ['a\b\t\n\f\r"\\'.repeat(200), true], ['雪'.repeat(1025), false], ['😀'.repeat(1025), false],
  ['a'.repeat(1025) + '\0', false], ['a'.repeat(1025) + '\x01', false], ['a'.repeat(1025) + '\x7f', false],
  ['a'.repeat(1025) + '??/', false], ['a'.repeat(1025) + '??=', false] ];
try {
  for (const [value, compact] of cases) {
    const source = join(scratch, 'input.oox');
    writeFileSync(source, `fn main() { println(${JSON.stringify(value)}); }`);
    const c = run(join(image, manifest.commandEntrypoint), ['compile', source, '--resource-profile', 'compiler']);
    assert.equal(c.toString().includes('static const unsigned char u0[]='), compact);
    writeFileSync(join(scratch, 'case.c'), c);
    for (const sanitized of [false, true]) {
      const binary = join(scratch, 'case');
      run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), join(scratch, 'case.c'), '-o', binary]);
      assert.deepEqual(run(binary, []), Buffer.from(value + '\n'));
    }
  }
  const held = 'owned across collection\n'.repeat(1000);
  const source = join(scratch, 'retained.oox');
  writeFileSync(source, `fn main() { let held = ${JSON.stringify(held)}; let copy = String.concat(held, "copy"); let i = 0; while Number.isPositive(Number.subtract(1024, i)) { let garbage = String.concat(held, held); i = Number.add(i, 1); } println(held); println(copy); }`);
  writeFileSync(join(scratch, 'case.c'), run(join(image, manifest.commandEntrypoint), ['compile', source, '--resource-profile', 'compiler']));
  for (const sanitized of [false, true]) {
    const binary = join(scratch, 'case');
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), join(scratch, 'case.c'), '-o', binary]);
    assert.deepEqual(run(binary, []), Buffer.from(held + '\n' + held + 'copy\n'));
  }
  console.log(JSON.stringify({ literalCases: cases.length, normalAndSanitized: true,
    staticAndOwnedStringsRetainedAcrossCollection: true, unicodeNulControlsAndTrigraphFallback: true }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
