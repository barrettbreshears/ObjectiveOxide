import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-public-response-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-public-response-'));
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
try {
  const sources = ['http-public-response', 'http-response-framing', 'http-body-framing'];
  const grants = [];
  const sourceHashes = {};
  for (const name of sources) {
    const bytes = readFileSync(new URL(`../runtime/${name}.oox`, import.meta.url));
    const path = join(scratch, `${name}.oox`);
    writeFileSync(path, bytes);
    sourceHashes[name] = hash(bytes);
    grants.push('--source', `${name}.oox`, path);
  }
  const driver = readFileSync(new URL('../runtime/http-public-response-driver.oox', import.meta.url));
  sourceHashes.driver = hash(driver);
  const input = join(scratch, 'response-driver.oox');
  writeFileSync(input, driver);
  const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler', ...grants]);
  const cPath = join(scratch, 'response.c');
  writeFileSync(cPath, c);
  const expected = readFileSync(new URL('../harnesses/runtime-http-public-response.ooxh', import.meta.url), 'utf8')
    .split('\n').filter(line => line.startsWith('expect-output '))
    .map(line => JSON.parse(line.slice('expect-output '.length))).join('\n') + '\n';
  assert.ok(expected.length > 1);
  const variants = [];
  for (const sanitized of [false, true]) {
    const executable = join(scratch, sanitized ? 'response-sanitized' : 'response');
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, cPath, '-o', executable], { PATH: '/usr/bin:/bin' });
    const output = run(executable, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {});
    assert.equal(output.toString(), expected);
    variants.push(sanitized ? 'asan-ubsan' : 'normal');
  }
  const failures = [
    ...['-9223372036854775808', '-1', '0', '99', '600', '9223372036854775807']
      .map(status => [`Response.status(Number.parse(${JSON.stringify(status)}), "body")`, 'Response.status code must be 100 through 599']),
    ...['', 'relative', '//host/path', 'https://host/path', '/a\r', '/a\n', '/a\r\nb', '/\\host/path', '/safe\\path', '/\t//host/path']
      .map(target => [`Response.redirect(${JSON.stringify(target)})`, 'redirect target must be a local absolute path without backslashes or ASCII controls']),
  ];
  for (const [index, [expression, diagnostic]] of failures.entries()) {
    const failureInput = join(scratch, `failure-${index}.oox`);
    writeFileSync(failureInput, `import "http-public-response.oox"; fn rejected() -> Response { return ${expression}; } fn main() { let response = rejected(); println(response.body); println("unreachable"); }\n`);
    const failureC = run(join(image, 'bin/oox'), ['compile', failureInput, '--resource-profile', 'compiler', ...grants]);
    const failureSource = join(scratch, `failure-${index}.c`);
    writeFileSync(failureSource, failureC);
    for (const sanitized of [false, true]) {
      const executable = join(scratch, `failure-${index}-${sanitized}`);
      const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
      run('/usr/bin/cc', ['-std=c11', ...flags, failureSource, '-o', executable], { PATH: '/usr/bin:/bin' });
      const result = invoke(executable, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {});
      assert.equal(result.status, 1);
      assert.equal(result.stdout.length, 0, 'invalid factory returned or executed unreachable code');
      assert.deepEqual(result.stderr, Buffer.from(`native-error: ${diagnostic}\n`));
    }
  }
  const gcInput = join(scratch, 'object-gc.oox');
  writeFileSync(gcInput, `
class Box {
  var value: String;
  init value: String { self.value = value; }
}
fn pressure() {
  let value = "";
  let index = 0;
  while Number.isPositive(Number.subtract(1500, index)) {
    value = String.concat(value, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-");
    index = Number.add(index, 1);
  }
}
fn churn() {
  let garbage = Box value: "first";
  let index = 0;
  while Number.isPositive(Number.subtract(3000, index)) {
    garbage = Box value: Number.toString(index);
    index = Number.add(index, 1);
  }
}
fn main() {
  let root = Box value: String.concat("retained", "-root");
  pressure();
  println(root.value);
  churn();
  println(root.value);
  pressure();
  println(root.value);
}
`);
  const gcC = run(join(image, 'bin/oox'), ['compile', gcInput, '--resource-profile', 'compiler']);
  const gcSource = join(scratch, 'object-gc.c');
  writeFileSync(gcSource, gcC);
  for (const sanitized of [false, true]) {
    const executable = join(scratch, `object-gc-${sanitized}`);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, gcSource, '-o', executable], { PATH: '/usr/bin:/bin' });
    const output = run(executable, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {});
    assert.equal(output.toString(), 'retained-root\nretained-root\nretained-root\n');
  }
  const rejectedBindings = [
    ['class Response {} fn returned() -> Response { return Response.text("body"); } fn main() { returned(); }', 'missing function `httpResponseText`'],
    ['class Response {} fn httpResponseText(body: &String) -> Response { return Response; } fn returned() -> Response { return Response.text("body"); } fn main() { returned(); }', 'signature mismatch `httpResponseText`'],
    ['class Response {} fn main() { Response.text("body"); }', 'missing function `httpResponseText`'],
    ['class Response {} fn main() { Response.file("path", "text/plain"); }', 'missing function `httpResponseFile`'],
    ['class Response {} fn httpResponseText(body: &String) -> Response { return Response; } fn main() { Response.text("body"); }', 'signature mismatch `httpResponseText`'],
    ['class Response {} fn httpResponseText(body: String) -> String { return body; } fn main() { Response.text("body"); }', 'signature mismatch `httpResponseText`'],
    ['class Response {} fn httpResponseText() -> Response { return Response; } fn main() { Response.text("body"); }', 'signature mismatch `httpResponseText`'],
  ];
  for (const [index, [source, diagnostic]] of rejectedBindings.entries()) {
    const input = join(scratch, `rejected-binding-${index}.oox`);
    writeFileSync(input, source);
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'input.oox',
      '--source', 'input.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n'), output);
    assert.ok(output.includes(`Response factory provider ${diagnostic}`), output);
  }
  console.log(JSON.stringify({ sourceHashes, cSha256: hash(c), variants,
    rejectedFactoryCases: failures.length,
    rejectedProviderBindings: rejectedBindings.length,
    publicFactoryBindingVerified: true, explicitProviderRequired: true,
    fileFactoryMigrated: false,
    objectGcHighWaterVerified: true,
    responseClassExecuted: true, rustLauncherUsed: false,
    productionListenerMigrated: false, responseFactoryMigrated: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
