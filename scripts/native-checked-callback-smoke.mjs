import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-checked-callback-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-checked-callback-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
function invoke(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  return result;
}
function run(command, args, env = {}) {
  const result = invoke(command, args, env);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
function checkNative(name, c, expected, diagnostic = '') {
  const source = join(scratch, `${name}.c`);
  writeFileSync(source, c);
  for (const sanitized of [false, true]) {
    const executable = join(scratch, `${name}-${sanitized}`);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, source, '-o', executable], { PATH: '/usr/bin:/bin' });
    const result = invoke(executable, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {});
    assert.equal(result.status, diagnostic ? 1 : 0, result.stderr.toString());
    assert.equal(result.stdout.toString(), expected);
    assert.equal(result.stderr.toString(), diagnostic ? `native-error: ${diagnostic}\n` : '');
  }
}
try {
  const sourceHashes = {};
  for (const path of imageSources) {
    const current = readFileSync(new URL(`../${path}`, import.meta.url));
    sourceHashes[path] = hash(current);
    assert.equal(sourceHashes[path], hash(readFileSync(join(image, 'src', path))), `stale compiler image: ${path}`);
  }
  const fixture = readFileSync(new URL('../fixtures/function-invoke-as.oox', import.meta.url));
  const input = join(scratch, 'callback.oox');
  writeFileSync(input, fixture);
  const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  checkNative('valid', c, 'returned:owned\nempty\nborrowed:retained\nretained\n');
  const contract = 'fn contract(value: String) -> String { Runtime.fail("contract ran"); return value; }';
  const target = 'fn target(value: String) -> String { return value; } fn number() -> Number { return 7; }';
  const mismatches = [
    'fn wrong(value: Number) -> String { println("body ran"); return "bad"; }',
    'fn wrong(value: &String) -> String { println("body ran"); return "bad"; }',
    'fn wrong(value: String) -> Number { println("body ran"); return 7; }',
  ];
  for (const [index, wrong] of mismatches.entries()) {
    writeFileSync(input, `${contract} ${wrong} fn main() { Function.invokeAs(wrong, contract, "value"); println("unreachable"); }`);
    const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
    checkNative(`mismatch-${index}`, c, '', 'Function.invokeAs signature mismatch');
  }
  const rejected = [
    ['Function.invokeAs(target);', 'contract must be an unshadowed function name'],
    ['Function.invokeAs(target, "contract", "value");', 'contract must be an unshadowed function name'],
    ['Function.invokeAs(target, contract);', 'contract arity mismatch'],
    ['Function.invokeAs(target, contract, "one", "two");', 'contract arity mismatch'],
    ['let alias = contract; Function.invokeAs(target, alias, "value");', 'contract must be an unshadowed function name'],
    ['let contract = target; Function.invokeAs(target, contract, "value");', 'contract must be an unshadowed function name'],
  ];
  const rejectedTypes = [
    ['Function.invokeAs(7, contract, "ok");', 'argument expects Function but got Number'],
    ['Function.invokeAs(target, contract, 7);', 'argument expects String but got Number'],
    ['Function.invokeAs(target, contract, number());', 'argument expects String but got Number'],
    ['let value = 7; Function.invokeAs(target, contract, value);', 'argument expects String but got Number'],
    ['let callback = "not a function"; Function.invokeAs(callback, contract, "ok");', 'argument expects Function but got String'],
  ];
  for (const [body, diagnostic] of [...rejected, ...rejectedTypes]) {
    writeFileSync(input, `${contract} ${target} fn main() { ${body} }`);
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'callback.oox',
      '--source', 'callback.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n'), output);
    assert.ok(output.includes(`Function.invokeAs ${diagnostic}`), output);
  }
  const rejectedParameters = [
    ['fn dispatch(value: Number) { Function.invokeAs(target, contract, value); }', 'argument expects String but got Number'],
    ['fn dispatch(value: &Number) { Function.invokeAs(target, contract, value); }', 'argument expects String but got Number'],
    ['fn dispatch(value: &mut Number) { Function.invokeAs(target, contract, value); }', 'argument expects String but got Number'],
    ['fn dispatch(callback: Number) { Function.invokeAs(callback, contract, "ok"); }', 'argument expects Function but got Number'],
    ['class Dispatch { msg call value: Number { Function.invokeAs(target, contract, value); } }', 'argument expects String but got Number'],
    ['class Dispatch { init value: Number { Function.invokeAs(target, contract, value); } }', 'argument expects String but got Number'],
  ];
  for (const [declaration, diagnostic] of rejectedParameters) {
    writeFileSync(input, `${contract} ${target} ${declaration} fn main() {}`);
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'callback.oox',
      '--source', 'callback.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n'), output);
    assert.ok(output.includes(`Function.invokeAs ${diagnostic}`), output);
  }
  writeFileSync(input, `${contract} ${target}
    fn other(value: Number) {}
    fn dispatch(value: String) -> String { return Function.invokeAs(target, contract, value); }
    fn main() { println(dispatch("scoped")); }`);
  const parameterC = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  checkNative('scoped-parameter', parameterC, 'scoped\n');
  const resultBase = `${contract} ${target} fn consumeNumber(value: Number) {} fn boolContract() -> Bool { return true; } fn boolTarget() -> Bool { return true; } fn unitContract() {} fn unitTarget() {} class Box {} class Other {} fn boxContract() -> Box { return Box; } fn boxTarget() -> Box { return Box; } fn consumeOther(value: Other) {}`;
  const rejectedResults = [
    ['', 'consumeNumber(Function.invokeAs(target, contract, "ok"));', 'function consumeNumber argument expects Number but got String'],
    ['', 'let value = Function.invokeAs(target, contract, "ok"); consumeNumber(value);', 'function consumeNumber argument expects Number but got String'],
    ['fn result() -> Number { return Function.invokeAs(target, contract, "ok"); }', '', 'function result returns String but declares Number'],
    ['fn result() -> Number { let value = Function.invokeAs(target, contract, "ok"); return value; }', '', 'function result returns String but declares Number'],
    ['', 'if Function.invokeAs(target, contract, "ok") { println("unreachable"); }', 'if condition expects Bool but got String'],
    ['', 'let value = Function.invokeAs(boxTarget, boxContract); consumeOther(value);', 'function consumeOther argument expects Other but got Box'],
    ['fn result() -> Other { return Function.invokeAs(boxTarget, boxContract); }', '', 'function result returns Box but declares Other'],
    ['', 'consumeNumber(Function.invokeAs(unitTarget, unitContract));', 'function consumeNumber argument expects Number but got Unit'],
    ['', 'let value = Function.invokeAs(unitTarget, unitContract); consumeNumber(value);', 'function consumeNumber argument expects Number but got Unit'],
    ['fn result() -> Number { return Function.invokeAs(unitTarget, unitContract); }', '', 'function result returns Unit but declares Number'],
    ['', 'if Function.invokeAs(unitTarget, unitContract) { println("unreachable"); }', 'if condition expects Bool but got Unit'],
    ['', 'consumeNumber(unitTarget());', 'function consumeNumber argument expects Number but got Unit'],
  ];
  for (const [extra, body, diagnostic] of rejectedResults) {
    writeFileSync(input, `${resultBase} ${extra} fn main() { ${body} }`);
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'callback.oox',
      '--source', 'callback.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n'), output);
    assert.ok(output.includes(diagnostic), output);
  }
  writeFileSync(input, `${resultBase} fn result() -> String { let value = Function.invokeAs(target, contract, "returned"); return value; } fn consumeBox(value: Box) { println("box"); } fn main() { let value = Function.invokeAs(target, contract, "local"); println(value); println(result()); if Function.invokeAs(boolTarget, boolContract) { println("bool"); } let box = Function.invokeAs(boxTarget, boxContract); consumeBox(box); }`);
  const resultC = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  checkNative('inferred-results', resultC, 'local\nreturned\nbool\nbox\n');
  writeFileSync(input, `${resultBase}
    fn result() { return Function.invokeAs(unitTarget, unitContract); }
    fn main() { Function.invokeAs(unitTarget, unitContract); result(); println("unit"); }`);
  const unitC = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  checkNative('implicit-unit-results', unitC, 'unit\n');
  const mutableBase = `class Counter {
    var value: Number;
    init value: Number { self.value = value; }
  }
  fn mutationContract(counter: &mut Counter, amount: Number) -> Number {
    Runtime.fail("contract body ran"); return 0;
  }
  fn mutate(counter: &mut Counter, amount: Number) -> Number {
    counter.value = Number.add(counter.value, amount); return counter.value;
  }
  fn readContract(counter: &Counter) -> Number {
    Runtime.fail("read contract body ran"); return 0;
  }
  fn read(counter: &Counter) -> Number { return counter.value; }
  fn forward(callback: Function, counter: &mut Counter, amount: Number) -> Number {
    return Function.invokeAs(callback, mutationContract, counter, amount);
  }`;
  writeFileSync(input, `${mutableBase} fn main() {
    let counter = Counter value: 4;
    println(Function.invokeAs(mutate, mutationContract, counter, 3));
    println(counter.value);
    println(forward(mutate, counter, 5));
    println(Function.invokeAs(read, readContract, counter));
    println(Function.invokeAs(mutate, mutationContract, counter, 2));
    println(counter.value);
  }`);
  const mutableC = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  checkNative('mutable-nominal', mutableC, '7\n7\n12\n12\n14\n14\n');
  for (const [index, mode] of ['&', ''].entries()) {
    writeFileSync(input, `${mutableBase}
      fn wrong(counter: ${mode}Counter, amount: Number) -> Number {
        println("body ran"); return 99;
      }
      fn main() {
        let counter = Counter value: 4;
        Function.invokeAs(wrong, mutationContract, counter, 3);
      }`);
    const wrongC = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
    checkNative(`mutable-mode-mismatch-${index}`, wrongC, '', 'Function.invokeAs signature mismatch');
  }
  const raw = join(scratch, 'metadata-free.ooxbc');
  writeFileSync(raw, 'oox-bytecode 1\nmodule metadata-free\nentry main\nfn target\nparam value\nload_local value\nreturn_value\nend\nfn contract\nparam value\nload_local value\nreturn_value\nend\nfn main\npush_function target\npush_function contract\npush_string "value"\ncall Function.invokeAs 3\nend\n');
  const rawC = run(join(image, 'bin/oox'), ['lower', raw, '--resource-profile', 'compiler']);
  checkNative('metadata-free', rawC, '', 'Function.invokeAs requires declared signatures');
  console.log(JSON.stringify({ sourceHashes, fixtureSha256: hash(fixture), generatedCSha256: hash(c),
    imageArtifactSha256: hash(readFileSync(join(image, 'share/compiler.ooxbc'))),
    variants: ['normal', 'asan-ubsan'], rejectedSignaturesBeforeBody: mismatches.length,
    rejectedStaticContracts: rejected.length, rejectedArgumentTypes: rejectedTypes.length,
    rejectedResultTypes: rejectedResults.length, inferredResultExecution: true,
    rejectedDeclaredParameterTypes: rejectedParameters.length,
    scopedParameterExecution: true,
    implicitUnitResultExecution: true,
    mutableNominalIdentityAndReborrow: true,
    mutableNominalForwarding: true,
    rejectedMutableBorrowSignaturesBeforeBody: 2,
    metadataFreeContractRejected: true,
    rustLauncherUsed: false, productionListenerMigrated: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
