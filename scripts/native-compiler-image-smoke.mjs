import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-compiler-image-smoke.mjs <image-directory>');
const original = resolve(process.argv[2]);
verifyCompilerImage(original);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-installed-native-'));
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env,
    timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, `unexpected diagnostics: ${result.stderr.toString()}`);
  return result.stdout;
}
try {
  const image = join(scratch, 'relocated native image');
  cpSync(original, image, { recursive: true });
  const manifest = verifyCompilerImage(image);
  const binary = join(image, manifest.entrypoint);
  const bytecode = run(binary, ['--resource-profile', 'compiler',
    '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'oox-native.oox',
    ...imageSources.flatMap(path => ['--source', path, join(image, 'src', path)])]);
  assert.deepEqual(bytecode, Buffer.concat([readFileSync(join(image, 'share/compiler.ooxbc')), Buffer.from('\n')]),
    'relocated compiler bytecode differs');
  const cSource = run(binary, ['--resource-profile', 'compiler',
    '--config', 'compiler.mode', 'lower', '--config', 'native.input', 'compiler.ooxbc',
    '--source', 'compiler.ooxbc', join(image, 'share/compiler.ooxbc')]);
  assert.deepEqual(cSource, readFileSync(join(image, 'share/native-entry.c')), 'relocated compiler C differs');
  const hello = join(scratch, 'hello.oox');
  writeFileSync(hello, 'fn main() { println("Hello from Objective Oxide"); }\n');
  const shadow = join(scratch, 'local-function-shadow.oox');
  writeFileSync(shadow, readFileSync(new URL('../fixtures/compiler-function-local-shadow.oox', import.meta.url)));
  const fieldArguments = join(scratch, 'field-arguments.oox');
  writeFileSync(fieldArguments, readFileSync(new URL('../fixtures/compiler-field-argument-type.oox', import.meta.url)));
  const rejectedField = join(scratch, 'field-reject.oox');
  writeFileSync(rejectedField, readFileSync(new URL('../fixtures/compiler-field-argument-reject.oox', import.meta.url)));
  const selfSelectors = join(scratch, 'self-selectors.oox');
  writeFileSync(selfSelectors, readFileSync(new URL('../fixtures/compiler-self-selector-scope.oox', import.meta.url)));
  const rejectedSelfSelector = join(scratch, 'self-selector-reject.oox');
  writeFileSync(rejectedSelfSelector, readFileSync(new URL('../fixtures/compiler-self-selector-reject.oox', import.meta.url)));
  assert.deepEqual(run(binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
    '--config', 'compiler.input', 'self-selector-reject.oox', '--source', 'self-selector-reject.oox', rejectedSelfSelector]),
    Buffer.from('compiler-error\nmessage parse expects 1 arguments, got 0\n'));
  assert.deepEqual(run(binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
    '--config', 'compiler.input', 'field-reject.oox', '--source', 'field-reject.oox', rejectedField]),
    Buffer.from('compiler-error\nfunction String.isEmpty argument expects String but got Number\n'));
  if (manifest.commandEntrypoint) {
    assert.deepEqual(run(join(image, manifest.commandEntrypoint), ['run', shadow]), Buffer.from('8\n7\n4\n8\n'));
    assert.deepEqual(run(join(image, manifest.commandEntrypoint), ['run', fieldArguments]), Buffer.from('false\ntrue\n8\nok!\nok\n'));
    assert.deepEqual(run(join(image, manifest.commandEntrypoint), ['run', selfSelectors]), Buffer.from('local\nlocal\nleftright\nargument\n'));
  }
  const helloC = run(binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'compile',
    '--config', 'compiler.input', 'hello.oox', '--source', 'hello.oox', hello]);
  assert.ok(helloC.toString().startsWith('#define _POSIX_C_SOURCE'), 'compiler did not emit C');
  const cPath = join(scratch, 'hello.c');
  const executable = join(scratch, 'hello');
  writeFileSync(cPath, helloC);
  run('/usr/bin/cc', ['-std=c11', '-O2', cPath, '-o', executable], process.env);
  assert.deepEqual(run(executable, []), Buffer.from('Hello from Objective Oxide\n'));
  const commandChecks = [];
  let functionValues = null;
  if (manifest.formatVersion >= 2) {
    const launcher = join(image, manifest.commandEntrypoint);
    const callbackSource = readFileSync(new URL('../examples/native-functions.oox', import.meta.url));
    const callback = join(scratch, 'callbacks.oox');
    const callbackIRPath = join(scratch, 'callbacks.ooxbc');
    const callbackCPath = join(scratch, 'callbacks.c');
    const callbackBinary = join(scratch, 'callbacks');
    const callbackSanitizer = join(scratch, 'callbacks-sanitizer');
    const callbackExpected = Buffer.from('<Function first>\nfirst body\n<Function later>\nlater body\n<Function main>\nfirst body\nlater body\n42\nlater body\nkept string\nfirst body\n');
    writeFileSync(callback, callbackSource);
    const callbackIR = run(launcher, ['bytecode', callback]);
    for (const name of ['first', 'later', 'main']) {
      assert.ok(callbackIR.includes(Buffer.from(`push_function ${name}\n`)));
    }
    assert.ok(callbackIR.includes(Buffer.from('push_function later\nconstruct CallbackSlot 1\npop\n')),
      'temporary constructor statements must not be silently dropped');
    writeFileSync(callbackIRPath, callbackIR);
    const defaultLower = spawnSync(launcher, ['lower', callbackIRPath],
      { cwd: scratch, env: {}, timeout: 240000 });
    assert.ifError(defaultLower.error);
    assert.equal(defaultLower.signal, null);
    assert.equal(defaultLower.status, 1);
    assert.equal(defaultLower.stdout.length, 0);
    assert.ok(defaultLower.stderr.toString().includes('native-error: output budget exceeded'));
    const callbackC = run(launcher, ['lower', callbackIRPath, '--resource-profile', 'compiler']);
    assert.ok(callbackC.length > 65536, 'callback fixture must exercise the default compiler-output ceiling');
    assert.deepEqual(run(launcher, ['compile', callback, '--resource-profile', 'compiler']), callbackC);
    writeFileSync(callbackCPath, callbackC);
    run('/usr/bin/cc', ['-std=c11', '-O2', callbackCPath, '-o', callbackBinary], process.env);
    assert.deepEqual(run(callbackBinary, []), callbackExpected);
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined',
      '-fno-sanitize-recover=all', '-fno-omit-frame-pointer', callbackCPath, '-o', callbackSanitizer], process.env);
    assert.deepEqual(run(callbackSanitizer, [], { PATH: '/usr/bin:/bin',
      UBSAN_OPTIONS: 'print_stacktrace=1:halt_on_error=1' }), callbackExpected);
    assert.deepEqual(run(launcher, ['run', callback, '--resource-profile', 'compiler']), callbackExpected);
    for (const name of ['absent', 'println', 'String.concat', 'later extra']) {
      writeFileSync(callbackIRPath, callbackIR.toString().replaceAll('push_function later\n', `push_function ${name}\n`));
      const failure = spawnSync(launcher, ['lower', callbackIRPath],
        { cwd: scratch, env: {}, timeout: 240000 });
      assert.ifError(failure.error);
      assert.equal(failure.signal, null);
      assert.equal(failure.status, 1);
      assert.equal(failure.stdout.length, 0);
      assert.ok(failure.stderr.toString().startsWith('compiler-error\n'));
      assert.ok(failure.stderr.toString().includes(`unknown name: ${name}`));
    }
    writeFileSync(callbackIRPath, callbackIR);
    assert.deepEqual(run(launcher, ['lower', callbackIRPath, '--resource-profile', 'compiler']), callbackC);
    const invalidCallback = join(scratch, 'invalid-callback.oox');
    for (const [expression, diagnostic] of [
      ['[callback invoke]', 'arity mismatch'],
      ['[callback invoke: 1 other: 2]', 'unknown Function selector'],
      ['[callback invoke: "bad"]', 'Function parameter type mismatch'],
    ]) {
      writeFileSync(invalidCallback, `fn target(value: Number) -> Number { println("body ran"); return Number.add(value, 1); }\nfn main() { let callback = target; ${expression}; }\n`);
      const failure = spawnSync(launcher, ['run', invalidCallback],
        { cwd: scratch, env: {}, timeout: 240000 });
      assert.ifError(failure.error);
      assert.equal(failure.signal, null);
      assert.equal(failure.status, 1);
      assert.equal(failure.stdout.length, 0);
      assert.ok(failure.stderr.toString().includes(`native-error: ${diagnostic}`), failure.stderr.toString());
    }
    assert.deepEqual(run(launcher, ['run', callback, '--resource-profile', 'compiler']), callbackExpected);
    functionValues = {
      sourceSha256: createHash('sha256').update(callbackSource).digest('hex'),
      bytecodeSha256: createHash('sha256').update(callbackIR).digest('hex'),
      cSha256: createHash('sha256').update(callbackC).digest('hex'),
      outputSha256: createHash('sha256').update(callbackExpected).digest('hex'),
      forwardReference: true, parameterReturn: true, objectFieldRetention: true,
      collectionChurn: 5000, rejectionCases: 4, deterministicRecovery: true,
      addressSanitizer: true, undefinedBehaviorSanitizer: true, cleanDiagnostics: true,
      indirectInvocation: true, argumentCollectionChurn: 5000, invocationRejectionCases: 3,
      compilerResourceProfile: 'compiler', applicationResourceProfile: 'default',
      defaultCompilerOutputLimitRejected: true,
    };
    assert.deepEqual(run(launcher, ['compile', hello, '--resource-profile', 'compiler']), helloC);
    commandChecks.push('compile');
    const helloIR = run(launcher, ['bytecode', hello]);
    const helloIRPath = join(scratch, 'hello.ooxbc');
    writeFileSync(helloIRPath, helloIR);
    assert.deepEqual(run(launcher, ['lower', helloIRPath, '--resource-profile', 'compiler']), helloC);
    commandChecks.push('bytecode', 'lower');
    assert.deepEqual(run(launcher, ['run', hello, '--resource-profile', 'compiler']), Buffer.from('Hello from Objective Oxide\n'));
    commandChecks.push('run');
    const build = join(scratch, 'hello build');
    assert.deepEqual(run(launcher, ['build', hello, build, '--resource-profile', 'compiler']), Buffer.alloc(0));
    assert.deepEqual(run(join(build, 'program'), []), Buffer.from('Hello from Objective Oxide\n'));
    commandChecks.push('build');
    const selfBuild = join(scratch, 'self compiler build');
    assert.deepEqual(run(launcher, ['build', join(image, 'src/oox-native.oox'), selfBuild,
      '--resource-profile', 'compiler',
      ...imageSources.filter(path => path !== 'oox-native.oox').flatMap(path => ['--source', path, join(image, 'src', path)])]), Buffer.alloc(0));
    assert.deepEqual(run(join(selfBuild, 'program'), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'oox-native.oox',
      ...imageSources.flatMap(path => ['--source', path, join(image, 'src', path)])]), bytecode,
      'installed-command-built compiler must reproduce its own IR');
    assert.deepEqual(run(join(selfBuild, 'program'), ['--resource-profile', 'compiler',
      '--config', 'compiler.mode', 'lower', '--config', 'native.input', 'compiler.ooxbc',
      '--source', 'compiler.ooxbc', join(image, 'share/compiler.ooxbc')]), cSource,
      'installed-command-built compiler must reproduce its own C');
    const bare = join(scratch, 'bare.oox');
    writeFileSync(bare, 'fn greeting text: &String -> String { return String.concat(text, ""); }\nfn main() { println(greeting("bare function")); }\n');
    assert.deepEqual(run(launcher, ['run', bare]), Buffer.from('bare function\n'));
    const constructor = join(scratch, 'constructor-continuation.oox');
    writeFileSync(constructor, 'class Item { var value: Number; init value: Number { self.value = value; println(value); } } fn main() { let remaining = 2; while Number.isPositive(remaining) { Item value: 1; remaining = Number.subtract(remaining, 1); } println("constructed"); }\n');
    assert.deepEqual(run(launcher, ['run', constructor]), Buffer.from('1\n1\nconstructed\n'));
    writeFileSync(constructor, 'class Item { init value: Number {} } fn main() { Item; }\n');
    for (const mode of ['bytecode', 'compile', 'build', 'run']) {
      const destination = join(scratch, 'invalid-constructor-build');
      const failure = spawnSync(launcher, [mode, constructor, ...(mode === 'build' ? [destination] : [])],
        { cwd: scratch, env: {}, timeout: 240000 });
      assert.ifError(failure.error);
      assert.equal(failure.signal, null);
      assert.equal(failure.status, 1);
      assert.equal(failure.stdout.length, 0);
      assert.ok(failure.stderr.toString().startsWith('compiler-error\n'));
      assert.ok(failure.stderr.toString().includes('initializer expects 1 arguments, got 0'));
      assert.equal(existsSync(destination), false);
    }
    const scoped = join(scratch, 'scoped.oox');
    const data = join(scratch, 'application data.txt');
    writeFileSync(data, 'literal application data\n');
    writeFileSync(scoped, 'fn main() { println(Config.get("site.title")); println(Config.get("compiler.mode")); println(File.read("assets/page.txt")); println(File.exists("scoped.oox")); }\n');
    const compilerOptions = ['--resource-profile', 'compiler', '--config', 'site.title', 'compiler-only'];
    const applicationOptions = ['--resource-profile', 'default', '--config', 'site.title', 'application title', '--config', 'compiler.mode', 'application-mode', '--source', 'assets/page.txt', data];
    assert.deepEqual(run(launcher, ['run', scoped, ...compilerOptions, '--', ...applicationOptions]),
      Buffer.from('application title\napplication-mode\nliteral application data\n\nfalse\n'));
    for (const [options, diagnostic] of [
      [[], 'configuration capability requires grants'],
      [['--config', 'compiler.mode', 'application-mode', '--source', 'assets/page.txt', data], 'unknown config key'],
      [[...applicationOptions, '--config', 'site.title', 'duplicate'], 'duplicate configuration grant'],
      [[...applicationOptions, '--unknown', 'key', 'value'], 'unknown native grant argument'],
    ]) {
      const rejected = spawnSync(launcher, ['run', scoped, ...compilerOptions, '--', ...options],
        { cwd: scratch, env: {}, timeout: 240000 });
      assert.ifError(rejected.error);
      assert.equal(rejected.signal, null);
      assert.equal(rejected.status, 1);
      assert.equal(rejected.stdout.length, 0);
      assert.ok(rejected.stderr.toString().includes(diagnostic), rejected.stderr.toString());
    }
    const imported = join(scratch, 'scoped-import.oox');
    const library = join(scratch, 'library.oox');
    writeFileSync(library, 'fn greeting() -> String { return "library compiled"; }\n');
    writeFileSync(imported, 'import "nested/library.oox"; fn main() { println(greeting()); println(File.exists("nested/library.oox")); }\n');
    assert.deepEqual(run(launcher, ['run', imported, '--source', 'nested/library.oox', library,
      '--', '--source', 'assets/page.txt', data]), Buffer.from('library compiled\nfalse\n'));
    const deniedImport = spawnSync(launcher, ['run', imported, '--', '--source', 'nested/library.oox', library],
      { cwd: scratch, env: {}, timeout: 240000 });
    assert.ifError(deniedImport.error);
    assert.equal(deniedImport.signal, null);
    assert.equal(deniedImport.status, 1);
    assert.equal(deniedImport.stdout.length, 0);
    assert.ok(deniedImport.stderr.toString().startsWith('compiler-error\n'));
    assert.ok(deniedImport.stderr.toString().includes('missing bootstrap bytecode import nested/library.oox'));
    const invalid = join(scratch, 'invalid.oox');
    writeFileSync(invalid, 'fn main( {\n');
    const failure = spawnSync(launcher, ['compile', invalid], { cwd: scratch, env: {}, timeout: 240000 });
    assert.ifError(failure.error);
    assert.equal(failure.signal, null);
    assert.equal(failure.status, 1);
    assert.equal(failure.stdout.length, 0);
    assert.ok(failure.stderr.toString().startsWith('compiler-error\n'));
    const truncated = [
      'fn main() {',
      'fn main() { println("truncated");',
      'fn main()',
      'fn main() { if true { println("nested"); }',
      'fn main() { while true {',
      'fn main() {} fn unused() {',
      'fn main() {} class Example {',
      'fn main() {} class Example { init {',
      'fn main() {} class Example { msg value {',
      'import "broken-library.oox"; fn main() {}',
    ];
    const brokenLibrary = join(scratch, 'broken-library.oox');
    writeFileSync(brokenLibrary, 'fn main() { println("discarded");');
    for (const [index, source] of truncated.entries()) {
      writeFileSync(invalid, source);
      for (const mode of ['bytecode', 'compile', 'build', 'run']) {
        const destination = join(scratch, `rejected-build-${index}`);
        const rejected = spawnSync(launcher, [mode, invalid, ...(mode === 'build' ? [destination] : []),
          '--source', 'broken-library.oox', brokenLibrary], { cwd: scratch, env: {}, timeout: 240000 });
        assert.ifError(rejected.error);
        assert.equal(rejected.signal, null);
        assert.equal(rejected.status, 1, `${mode}: ${source}: ${rejected.stderr}`);
        assert.equal(rejected.stdout.length, 0);
        assert.ok(rejected.stderr.toString().startsWith('compiler-error\n'), rejected.stderr.toString());
        assert.equal(existsSync(destination), false);
      }
    }
    assert.deepEqual(run(launcher, ['run', hello]), Buffer.from('Hello from Objective Oxide\n'));
  }
  assert.deepEqual(verifyCompilerImage(image), manifest, 'relocated manifest changed during execution');
  assert.deepEqual(verifyCompilerImage(original), manifest, 'original image changed during execution');
  console.log(JSON.stringify({ platform: process.platform, architecture: process.arch,
    manifestSha256: createHash('sha256').update(readFileSync(join(original, 'manifest.json'))).digest('hex'),
    entrypointSha256: manifest.files.find(file => file.path === manifest.entrypoint).sha256,
    relocated: true, environment: 'empty', workingDirectory: 'isolated',
    nativeBuildFlags: ['-std=c11', '-O2'], sourceGrants: 'explicit bundled sources and isolated test sources',
    exactBytecodeReproduction: true, exactCReproduction: true, sourceToCExecution: true,
    nativeCommandsVerified: commandChecks, compilerFailureStatusVerified: commandChecks.length > 0,
    bareFunctionExecutionVerified: commandChecks.length > 0,
    localFunctionArgumentPrecedenceVerified: commandChecks.length > 0,
    classScopedFieldArgumentTypesVerified: commandChecks.length > 0,
    classScopedSelfSelectorArityVerified: commandChecks.length > 0,
    installedCommandSelfBuildVerified: commandChecks.length > 0,
    isolatedApplicationGrantsVerified: commandChecks.length > 0,
    truncatedBlockRejectionVerified: commandChecks.length > 0,
    constructorContinuationVerified: commandChecks.length > 0,
    constructorSideEffectsVerified: commandChecks.length > 0,
    constructorArityRejectionVerified: commandChecks.length > 0,
    functionValues,
    rustLauncherInvoked: false, physicalResourceAcceptance: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
