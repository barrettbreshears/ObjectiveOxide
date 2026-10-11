import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-qualified-call-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-qualified-calls-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
try {
  for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
  const source = readFileSync(new URL('../fixtures/compiler-builtin-member-collision.oox', import.meta.url));
  const input = join(scratch, 'qualified.oox');
  writeFileSync(input, source);
  const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  const path = join(scratch, 'qualified.c');
  writeFileSync(path, c);
  for (const sanitized of [false, true]) {
    const binary = join(scratch, 'qualified-' + sanitized);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', binary]);
    assert.equal(run(binary, []).toString(), '<Bytes 0>\nab\n1\nglobal\n7\nnested 9\n');
  }
  const declarations = 'fn empty(value: Number) -> Number { return value; } fn concat(value: Number) -> Number { return value; } fn length(value: String) -> String { return value; }';
  const rejected = [
    ['Bytes.empty(1)', 'Bytes.empty expects 0 arguments, got 1'],
    ['Bytes.length(1)', 'Bytes.length argument expects Bytes but got Number'],
    ['empty()', 'function empty expects 1 arguments, got 0'],
    ['concat("bad")', 'function concat argument expects Number but got String'],
    ['String.concat("a", Number.toString(concat()))', 'function concat expects 1 arguments, got 0'],
    ['String.concat("a", length(1))', 'function length argument expects String but got Number'],
  ];
  for (const [expression, diagnostic] of rejected) {
    const input = join(scratch, 'rejected.oox');
    writeFileSync(input, declarations + ' fn main() { ' + expression + '; }');
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
      '--config', 'compiler.input', 'rejected.oox', '--source', 'rejected.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n') && output.includes(diagnostic), output);
  }
  assert.deepEqual(run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']), c, 'compiler must recover after invalid calls');
  console.log(JSON.stringify({ qualifiedBuiltinCalls: true, globalCallsPreserved: true, nestedCallsValidated: true,
    normalAndSanitized: true, compilerRejections: rejected.length, compilerRecoversAfterRejection: true, rustLauncherInvoked: false }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
