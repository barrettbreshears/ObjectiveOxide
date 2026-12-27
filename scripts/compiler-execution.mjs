// End-to-end checks for fixed, grant-free programs from the compiler worklist.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';
import { hashPackageBytes as sha, packageArtifactFromCli } from './native-pipeline-package-artifacts.mjs';
import { compilerToolPrefix, systemCompiler } from './native-system-compiler.mjs';

const root = fileURLToPath(new URL('..', import.meta.url));
const shared = 'examples/cross-file-shared.oox';
const crossFile = 'examples/cross-file-main.oox';
const contracts = {
  S01: { output: '雪\n\r\n', constants: ['string "雪\\n\\r"'] },
  // Keep the signed maximum out of JavaScript's floating-point number type.
  S03: { output: '9223372036854775807\n', constants: ['number 9223372036854775807'] },
  S10: { output: '42\n', imports: ['lib.oox'], functions: ['answer', 'main'] },
  S12: { output: 'once\n', imports: ['a.oox', 'lib.oox', 'b.oox'], functions: ['shared', 'left', 'right', 'main'] },
  S18: { output: 'aq\na\\q\nbf/u0041雪\n', constants: ['string "aq"', 'string "a\\\\q"', 'string "bf/u0041雪"'] },
  S24: { output: 'Shared\n', imports: [shared], functions: ['makeTitle', 'main'], instructions: ['class SharedButton', 'msg render'] },
  T13: { output: 'ok\n', instructions: ['msg title', 'send title 0'] },
  T17: { output: 'received\n', instructions: ['msg set:', 'send_local c set: 1'] },
  T21: { output: '6\n', instructions: ['call Number.add 2\ncall Number.add 2'] },
  T26: { output: 'borrowed-value\n', functions: ['copy', 'make', 'main'],
    instructions: ['signature {"parameters":"&String","result":"String"}', 'call copy 1'] },
};

export function checkEmission(id, artifact, reversed = false) {
  assert.ok(!reversed || id === 'S12', 'only the diamond has a reversed import order');
  const text = new TextDecoder('utf-8', { fatal: true }).decode(artifact);
  const { constants, imports = [], functions = ['main'], instructions = [] } = contracts[id];
  assert.doesNotMatch(text, /^\s*capability(?:\s|$)/m, id + ' requires a grant');
  const lines = text.split('\n');
  const records = prefix => lines.filter(line => line.startsWith(prefix)).map(line => line.slice(prefix.length));
  assert.deepEqual(records('entry '), ['main'], id + ' entry');
  assert.deepEqual(records('import '), reversed ? ['b.oox', 'lib.oox', 'a.oox'] : imports, id + ' discovery');
  assert.deepEqual(records('fn '), reversed ? ['shared', 'right', 'left', 'main'] : functions, id + ' definitions');
  if (constants) assert.deepEqual(records('constant '), constants, id + ' constants');
  for (const instruction of instructions) {
    assert.ok(text.includes('\n' + instruction + '\n'), id + ' missing ' + instruction);
  }
}

function run(cwd, command, args, env = {}) {
  const result = spawnSync(command, args, { cwd, env, timeout: 30000, maxBuffer: 8388609 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, command + ' terminated by ' + result.signal);
  assert.equal(result.status, 0, [command, ...args].join(' ') + ' failed in ' + cwd + '\n' + result.stderr);
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result;
}

function execute({ scratch, reference, launcher, compiler }, id, inputs, reversed) {
  const entry = id === 'S24' ? crossFile : 'main.oox';
  const cwd = join(scratch, reversed ? id + '-reversed' : id);
  for (const [name, source] of Object.entries(inputs)) {
    mkdirSync(dirname(join(cwd, name)), { recursive: true });
    writeFileSync(join(cwd, name), source, { flag: 'wx' });
  }
  const checked = run(cwd, reference, ['typecheck-set', ...Object.keys(inputs)]);
  assert.match(checked.stdout.toString(), /^typecheck set: type-ok\b/);
  const emit = () => packageArtifactFromCli(run(cwd, launcher, ['--project-root', cwd, 'bytecode', entry]));
  const artifact = emit();
  checkEmission(id, artifact, reversed);
  if (id === 'S12') assert.ok(emit().equals(artifact), 'diamond changed on repeated compilation');

  const expected = Buffer.from(contracts[id].output);
  // Check each output against an independent byte sequence, including CR and
  // the last LF. Equal bugs in two runtimes must still fail the contract.
  for (const mode of ['run', 'vm', 'vm-bootstrap']) {
    const result = run(scratch, reference, [mode, join(cwd, entry)]);
    assert.deepEqual(result.stdout, expected, id + ' ' + mode);
  }
  writeFileSync(join(cwd, 'program.ooxbc'), artifact, { flag: 'wx' });
  const c = run(cwd, launcher, ['lower', 'program.ooxbc']).stdout;
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
  writeFileSync(join(cwd, 'program.c'), c, { flag: 'wx' });
  for (const profile of ['optimized', 'sanitized']) {
    const sanitized = profile === 'sanitized';
    const flags = sanitized
      ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', '-fno-omit-frame-pointer']
      : ['-O2'];
    const link = run(cwd, compiler, ['-std=c11', ...flags, ...compilerToolPrefix(), 'program.c', '-o', profile,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    assert.equal(link.stdout.length, 0);
    const env = sanitized ? { ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' } : {};
    assert.deepEqual(run(cwd, join(cwd, profile), [], env).stdout, expected, id + ' ' + profile);
  }
  return { inputsSha256: Object.fromEntries(Object.entries(inputs).map(([path, data]) => [path, sha(data)])),
    bytecodeSha256: sha(artifact), cSha256: sha(c), outputHex: expected.toString('hex') };
}

export function runExecutionContracts({ scratch, reference, launcher, suites }) {
  const context = { scratch, reference, launcher, compiler: systemCompiler() };
  const read = path => readCheckedFile(join(root, path), 8388608);
  // vm-bootstrap resolves the language compiler relative to its own cwd.
  mkdirSync(join(scratch, 'compiler'));
  writeFileSync(join(scratch, 'compiler/ooxc.oox'), read('compiler/ooxc.oox'), { flag: 'wx' });
  const fixtures = [...suites.syntax, ...suites.dispatch];
  return Object.keys(contracts).map(id => {
    let inputs;
    if (id === 'S24') {
      inputs = { [shared]: read(shared), [crossFile]: read(crossFile) };
    } else {
      const matches = fixtures.filter(([name]) => id === name);
      assert.equal(matches.length, 1, id);
      const [, source, refusal, files, allowed] = matches[0];
      assert.ok(!refusal && !allowed, id + ' cannot execute a negative or restricted fixture');
      inputs = { 'main.oox': source, ...files };
    }
    const row = { id, ...execute(context, id, inputs, false) };
    if (id === 'S12') {
      const original = inputs['main.oox'];
      const swapped = original.replace('import "a.oox"; import "b.oox";', 'import "b.oox"; import "a.oox";');
      assert.notEqual(original, swapped);
      row.reversed = execute(context, id, { ...inputs, 'main.oox': swapped }, true);
    }
    return row;
  });
}
