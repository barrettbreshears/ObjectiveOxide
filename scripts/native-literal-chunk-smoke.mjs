import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 5, 'usage: node native-literal-chunk-smoke.mjs <frontend-image> <baseline-lowerer> <candidate-lowerer>');
const [image, baseline, candidate] = process.argv.slice(2).map(path => resolve(path));
verifyCompilerImage(image);
assert.deepEqual(readFileSync(join(image, 'src/compiler/ooxc.oox')),
  readFileSync(new URL('../compiler/ooxc.oox', import.meta.url)), 'stale frontend');
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-literal-chunks-'));
const values = ['', 'x', 'x'.repeat(1023), 'x'.repeat(1024), 'x'.repeat(1025),
  'x'.repeat(2048), 'x'.repeat(2049), '\u{1f600}'.repeat(1025),
  'a\0\n\\\u96ea'.repeat(205), 'a'.repeat(32769)];
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
try {
  for (const [index, value] of values.entries()) {
    const input = join(scratch, `${index}.oox`);
    writeFileSync(input, `fn main() { println(${JSON.stringify(value)}); }\n`);
    const ir = join(scratch, `${index}.ooxbc`);
    writeFileSync(ir, run(join(image, 'bin/oox'), ['bytecode', input, '--resource-profile', 'compiler']));
    const args = ['--resource-profile', 'compiler', '--config', 'native.input', 'input.ooxbc', '--source', 'input.ooxbc', ir];
    const before = run(baseline, args);
    const after = run(candidate, args);
    assert.deepEqual(after, before, `C mismatch at ${Array.from(value).length} scalars`);
    const source = join(scratch, `${index}.c`);
    writeFileSync(source, after);
    for (const sanitized of [false, true]) {
      const binary = join(scratch, `${index}-${sanitized}`);
      const flags = sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', '-fno-omit-frame-pointer'] : ['-O2'];
      run('/usr/bin/cc', ['-std=c11', ...flags, source, '-o', binary], { PATH: '/usr/bin:/bin' });
      assert.deepEqual(run(binary, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {}),
        Buffer.from(`${value}\n`));
    }
  }
  console.log(JSON.stringify({ literalCases: values.length, exactCDifferential: true,
    maximumScalars: 32769, normalAndSanitizerOutputVerified: true,
    baselineLowererSha256: createHash('sha256').update(readFileSync(baseline)).digest('hex'),
    candidateLowererSha256: createHash('sha256').update(readFileSync(candidate)).digest('hex') }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
