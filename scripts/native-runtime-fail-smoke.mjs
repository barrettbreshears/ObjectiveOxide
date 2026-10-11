import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-runtime-fail-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-fail-'));
function invoke(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return result;
}
function success(command, args, env = {}) {
  const result = invoke(command, args, env);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
try {
  const cases = [
    ['"factory rejected"', 'factory rejected'],
    ['""', 'runtime failure'],
    ['"line\\nnext"', 'line\\x0anext'],
    ['String.concat("non-ASCII ", String.fromCodepoint(233))', 'non-ASCII \u00e9'],
    ['String.concat("nul", String.concat(String.fromCodepoint(0), "tail"))', 'nul\\x00tail'],
    ['"after output"', 'after output', 'buffered output\n'],
  ];
  for (const [index, [expression, diagnostic, priorOutput = '']] of cases.entries()) {
    const input = join(scratch, `failure-${index}.oox`);
    const printBeforeFailure = priorOutput ? 'println("buffered output");' : '';
    writeFileSync(input, `fn reject(message: &String) { Runtime.fail(message); println("unreachable"); } fn main() { ${printBeforeFailure} reject(${expression}); println("unreachable main"); }\n`);
    const c = success(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
    const source = join(scratch, `failure-${index}.c`);
    writeFileSync(source, c);
    for (const sanitized of [false, true]) {
      const executable = join(scratch, `failure-${index}-${sanitized}`);
      const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
      success('/usr/bin/cc', ['-std=c11', ...flags, source, '-o', executable], { PATH: '/usr/bin:/bin' });
      const result = invoke(executable, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {});
      assert.equal(result.status, 1);
      assert.deepEqual(result.stdout, Buffer.from(priorOutput), 'normal failure preserves prior output without executing unreachable code');
      assert.deepEqual(result.stderr, Buffer.from(`native-error: ${diagnostic}\n`));
    }
  }
  for (const [index, source] of [
    'fn main() { Runtime.fail(); }',
    'fn main() { Runtime.fail(1); }',
    'fn main() { Runtime.fail("x", "y"); }',
    'fn main() { Runtime.unknown("x"); }',
  ].entries()) {
    const input = join(scratch, `reject-${index}.oox`);
    writeFileSync(input, source);
    const bytecode = success(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'input.oox',
      '--source', 'input.oox', input]);
    assert.ok(bytecode.toString().startsWith('compiler-error\n'), bytecode.toString());
  }
  console.log(JSON.stringify({ diagnosticCases: cases.length, rejectedCallCases: 4,
    addressAndUndefinedSanitizersVerified: true, rustLauncherUsed: false,
    responseFactoryBindingMigrated: false, productionListenerMigrated: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
