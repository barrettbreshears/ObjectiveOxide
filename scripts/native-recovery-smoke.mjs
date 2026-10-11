import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.ok(process.argv.length === 3 || (process.argv.length === 5 && process.argv[3] === '--lowerer'),
  'usage: node native-recovery-smoke.mjs <native-image> [--lowerer <bootstrap-lowerer>]');
const image = resolve(process.argv[2]);
const lowerer = process.argv.length === 5 ? resolve(process.argv[4]) : null;
const manifest = verifyCompilerImage(image);
for (const path of imageSources) {
  if (lowerer && path === 'runtime/native-c.oox') continue;
  assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL(`../${path}`, import.meta.url)), `stale image: ${path}`);
}
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-recovery-'));
function run(command, args, options = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env: {}, timeout: 240000,
    maxBuffer: 16 * 1024 * 1024, ...options });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr?.toString());
  return result;
}
const helpers = `
class Holder { var text: String; init text: String { self.text = text; } }
fn contract() -> Number { Runtime.fail("contract executed"); return 0; }
fn accepted() -> Number { return 11; }
fn rejected() -> Number { let garbage = Holder text: String.concat("discarded", " allocation"); Runtime.fail("rejected"); return 0; }
fn fallback() -> Number { return 7; }
fn fallbackFail() -> Number { Runtime.fail("fallback rejected"); return 0; }
fn wrongFallback() -> String { return "wrong"; }
fn nested() -> Number { let recovery = fallback; return Function.invokeAsElse(rejected, contract, recovery); }
fn nestedFail() -> Number { let recovery = fallbackFail; return Function.invokeAsElse(rejected, contract, recovery); }
fn contractArg(value: &String) -> String { Runtime.fail("argument contract executed"); return value; }
fn acceptedArg(value: &String) -> String { return String.concat(value, " accepted"); }
fn rejectedArg(value: &String) -> String { Runtime.fail(value); return ""; }
fn fallbackArg(value: &String) -> String { return String.concat(value, " recovered"); }
fn holderContract(request: &Holder) -> Holder { Runtime.fail("object contract executed"); return request; }
fn holderRejected(request: &Holder) -> Holder { Runtime.fail(request.text); return request; }
fn holderFallback(request: &Holder) -> Holder { return Holder text: String.concat(request.text, " recovered"); }
`;
const cases = [
  ['success', 'let recovery = fallbackFail; println(Function.invokeAsElse(accepted, contract, recovery));', '11\n', '', 0],
  ['failure', 'let recovery = fallback; println(Function.invokeAsElse(rejected, contract, recovery));', '7\n', '', 0],
  ['reuse-and-gc', 'let recovery = fallback; let count = 1200; while Number.isPositive(count) { println(Function.invokeAsElse(rejected, contract, recovery)); count = Number.subtract(count, 1); }', '7\n'.repeat(1200), '', 0],
  ['nested', 'let recovery = fallbackFail; println(Function.invokeAsElse(nested, contract, recovery));', '7\n', '', 0],
  ['fallback-propagates', 'let recovery = fallback; println(Function.invokeAsElse(nestedFail, contract, recovery));', '7\n', '', 0],
  ['fallback-unprotected', 'let recovery = fallbackFail; println(Function.invokeAsElse(rejected, contract, recovery));', '', 'native-error: fallback rejected\n', 1],
  ['signature-admission', 'let recovery = wrongFallback; println(Function.invokeAsElse(accepted, contract, recovery));', '', 'native-error: Function.invokeAsElse signature mismatch\n', 1],
  ['quota-not-reset', 'let recovery = fallback; let count = 1200; while Number.isPositive(count) { Function.invokeAsElse(rejected, contract, recovery); count = Number.subtract(count, 1); }', '', 'native-error: instruction budget exceeded\n', 1, true],
  ['borrowed-argument-success', 'let recovery = fallbackArg; let argument = String.concat("borrowed", " value"); println(Function.invokeAsElse(acceptedArg, contractArg, recovery, argument));', 'borrowed value accepted\n', '', 0],
  ['borrowed-argument-fallback', 'let recovery = fallbackArg; let argument = String.concat("borrowed", " value"); println(Function.invokeAsElse(rejectedArg, contractArg, recovery, argument));', 'borrowed value recovered\n', '', 0],
  ['borrowed-object-fallback', 'let recovery = holderFallback; let argument = Holder text: "object"; let returned = Function.invokeAsElse(holderRejected, holderContract, recovery, argument); println(returned.text);', 'object recovered\n', '', 0],
  ['packaged-fixture', null, '11\n7\n7\nbefore failure\noriginal changed recovered\noriginal changed\nunit recovery\nbool recovery\n', '', 0],
];
const rejectedSources = [
  ['Function.invokeAsElse(acceptedArg, contractArg);', 'Function.invokeAsElse contract arity mismatch'],
  ['Function.invokeAsElse(acceptedArg, contractArg, fallbackArg);', 'Function.invokeAsElse contract arity mismatch'],
  ['Function.invokeAsElse(acceptedArg, contractArg, fallbackArg, "ok", "extra");', 'Function.invokeAsElse contract arity mismatch'],
  ['Function.invokeAsElse(1, contractArg, fallbackArg, "ok");', 'function Function.invokeAsElse argument expects Function but got Number'],
  ['Function.invokeAsElse(acceptedArg, contractArg, 1, "ok");', 'function Function.invokeAsElse argument expects Function but got Number'],
  ['Function.invokeAsElse(acceptedArg, contractArg, fallbackArg, 1);', 'function Function.invokeAsElse argument expects String but got Number'],
  ['let value = 1; Function.invokeAsElse(acceptedArg, contractArg, fallbackArg, value);', 'function Function.invokeAsElse argument expects String but got Number'],
  ['let alias = contractArg; Function.invokeAsElse(acceptedArg, alias, fallbackArg, "ok");', 'Function.invokeAsElse contract must be an unshadowed function name'],
  ['let contractArg = acceptedArg; Function.invokeAsElse(acceptedArg, contractArg, fallbackArg, "ok");', 'Function.invokeAsElse contract must be an unshadowed function name'],
  ['number(Function.invokeAsElse(acceptedArg, contractArg, fallbackArg, "ok"));', 'function number argument expects Number but got String'],
  ['let returned = Function.invokeAsElse(acceptedArg, contractArg, fallbackArg, "ok"); number(returned);', 'function number argument expects Number but got String'],
  ['number(Function.invokeAsElse(unitTarget, unitContract, unitTarget));', 'function number argument expects Number but got Unit'],
];
try {
  for (const [body, diagnostic] of rejectedSources) {
    const input = join(scratch, 'rejected.oox');
    writeFileSync(input, `${helpers}\nfn number(value: Number) {} fn unitContract() {} fn unitTarget() {} fn main() { ${body} }`);
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'rejected.oox',
      '--source', 'rejected.oox', input]);
    assert.equal(output.status, 0, output.stderr.toString());
    assert.equal(output.stderr.length, 0);
    assert.ok(output.stdout.toString().startsWith('compiler-error\n'));
    assert.ok(output.stdout.toString().includes(diagnostic), output.stdout.toString());
  }
  for (const [name, body, expectedOutput, expectedDiagnostic, status, lowQuota] of cases) {
    const input = join(scratch, `${name}.oox`);
    writeFileSync(input, body === null ? readFileSync(new URL('../fixtures/function-invoke-as-else.oox', import.meta.url)) : `${helpers}\nfn main() { ${body} }\n`);
    const compiled = run(join(image, 'bin/oox'), ['bytecode', input, '--resource-profile', 'compiler']);
    assert.equal(compiled.status, 0, compiled.stderr.toString());
    assert.equal(compiled.stderr.length, 0);
    const bytecode = compiled.stdout.toString();
    assert.ok(bytecode.includes('call Function.invokeAsElse 3'));
    const ir = join(scratch, `${name}.ooxbc`);
    writeFileSync(ir, bytecode);
    const lowered = lowerer
      ? run(lowerer, ['--resource-profile', 'compiler', '--config', 'native.input', 'input.ooxbc', '--source', 'input.ooxbc', ir])
      : run(join(image, 'bin/oox'), ['lower', ir, '--resource-profile', 'compiler']);
    assert.equal(lowered.status, 0, lowered.stderr.toString());
    assert.equal(lowered.stderr.length, 0);
    const source = join(scratch, `${name}.c`);
    let c = lowered.stdout.toString();
    if (lowQuota) {
      assert.ok(c.includes('#define DEFAULT_INSTRUCTION_LIMIT 50000000'));
      c = c.replace('#define DEFAULT_INSTRUCTION_LIMIT 50000000', '#define DEFAULT_INSTRUCTION_LIMIT 1000');
    }
    writeFileSync(source, c);
    for (const sanitized of [false, true]) {
      const binary = join(scratch, `${name}-${sanitized}`);
      const flags = sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', '-fno-omit-frame-pointer'] : ['-O2'];
      const built = run('/usr/bin/cc', ['-std=c11', ...flags, source, '-o', binary], { env: { PATH: '/usr/bin:/bin' } });
      assert.equal(built.status, 0, built.stderr.toString());
      const result = run(binary, [], { env: sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {} });
      assert.equal(result.status, status, `${name}: ${result.stderr}`);
      assert.equal(result.stdout.toString(), expectedOutput, name);
      assert.equal(result.stderr.toString(), expectedDiagnostic, name);
    }
  }
  console.log(JSON.stringify({ sourceRecoveryCases: cases.length, variants: ['normal', 'asan-ubsan'],
    rejectedSourceCalls: rejectedSources.length,
    repeatedFailures: 1200, nestedBoundariesVerified: true, signatureAdmissionVerified: true,
    borrowedArgumentForwardingVerified: true,
    borrowedObjectAndReturnedClassVerified: true,
    resourceFailuresRemainFatal: true, sourceFrontendVerified: true,
    bytecodeRewrittenByVerifier: false, bootstrapVmVerifiedByThisScript: false,
    httpRecoveryVerifiedByThisScript: false, sideEffectsRolledBack: false,
    installedImageRecoveryVerified: !lowerer,
    bootstrapLowererSha256: lowerer ? createHash('sha256').update(readFileSync(lowerer)).digest('hex') : null }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
