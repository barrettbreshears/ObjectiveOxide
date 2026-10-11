import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-bytes-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-bytes-'));
const environment = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env: environment, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
function compile(source) {
  const path = join(scratch, 'input.oox');
  writeFileSync(path, source);
  return run(join(image, 'bin/oox'), ['compile', path, '--resource-profile', 'compiler']);
}
let cases = 0;
function check(name, source, expected, diagnostic = '') {
  const c = compile(source);
  const path = join(scratch, name + '.c');
  writeFileSync(path, c);
  for (const sanitized of [false, true]) {
    const executable = join(scratch, name + '-' + sanitized);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', executable]);
    const result = invoke(executable, []);
    assert.equal(result.status, diagnostic ? 1 : 0, result.stderr.toString());
    assert.equal(result.stdout.toString(), expected);
    assert.equal(result.stderr.toString(), diagnostic ? 'native-error: ' + diagnostic + '\n' : '');
    cases++;
  }
}
try {
  for (const path of imageSources) {
    assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
  }
  const fixture = readFileSync(new URL('../fixtures/bytes.oox', import.meta.url), 'utf8');
  check('fixture', fixture, ['256', ...Array.from({ length: 256 }, (_, byte) => String(byte)),
    '256', '262', '4', '65', '0', '195', '169', '<Bytes 0>', '<Bytes 256>', ''].join('\n'));
  for (const [index, expression, diagnostic] of [
    [0, 'Bytes.fromByte(Number.subtract(0, 1))', 'invalid byte'],
    [1, 'Bytes.fromByte(256)', 'invalid byte'],
    [2, 'Bytes.at(Bytes.empty(), 0)', 'byte index out of bounds'],
    [3, 'Bytes.at(Bytes.fromByte(255), 1)', 'byte index out of bounds'],
    [4, 'Bytes.at(Bytes.fromByte(0), Number.subtract(0, 1))', 'byte index out of bounds'],
  ]) check('bounds-' + index, 'fn main() { println(' + expression + '); println("unreachable"); }', '', diagnostic);
  const double = 'let value = Bytes.fromByte(255); let n = 0; while Number.isPositive(Number.subtract(23, n)) { value = Bytes.concat(value, value); n = Number.add(n, 1); }';
  check('exact-limit', 'fn main() { ' + double + ' println(Bytes.length(value)); println(Bytes.at(value, 8388607)); }', '8388608\n255\n');
  check('over-limit', 'fn main() { ' + double + ' Bytes.concat(value, Bytes.fromByte(0)); println("unreachable"); }', '', 'bytes byte limit exceeded');
  check('retained-gc', 'class Holder { var value: Bytes; init value: Bytes { self.value = value; } } fn main() {' +
    'let holder = Holder value: Bytes.concat(Bytes.fromByte(255), Bytes.fromByte(0));' +
    'let chunk = Bytes.fromUtf8("' + 'x'.repeat(1024) + '"); let n = 0;' +
    'while Number.isPositive(Number.subtract(24000, n)) { let garbage = Bytes.concat(chunk, chunk); n = Number.add(n, 1); }' +
    'println(Bytes.length(holder.value)); println(Bytes.at(holder.value, 0)); println(Bytes.at(holder.value, 1)); }', '2\n255\n0\n');
  const contract = 'fn contract(value: &Bytes) -> Bytes { Runtime.fail("contract ran"); return Bytes.empty(); }';
  check('callback-kind', contract + 'fn wrong(value: &String) -> Bytes { println("body ran"); return Bytes.empty(); } fn main() { Function.invokeAs(wrong, contract, Bytes.empty()); }', '', 'Function.invokeAs signature mismatch');
  const rejected = [
    ['Bytes.length("text")', 'argument expects Bytes but got String'],
    ['String.concat(Bytes.empty(), "text")', 'argument expects String but got Bytes'],
    ['Bytes.fromByte(true)', 'argument expects Number but got Bool'],
    ['Bytes.at(Bytes.empty())', 'expects 2 arguments, got 1'],
    ['Bytes.unknown()', 'unsupported bootstrap bytecode static call'],
  ];
  const input = join(scratch, 'rejected.oox');
  for (const [expression, diagnostic] of rejected) {
    writeFileSync(input, 'fn main() { ' + expression + '; }');
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'rejected.oox',
      '--source', 'rejected.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n'), output);
    assert.ok(output.includes(diagnostic), output);
  }
  console.log(JSON.stringify({ nativeBytes: true, variants: cases, allOctets: true, immutableSnapshots: true,
    checkedCallbacks: true, compilerRejections: rejected.length, boundsFatal: true, exactByteLimit: 8388608, retainedAcrossCollection: true,
    fileGrantsVerified: false, httpBinaryResponsesVerified: false }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
