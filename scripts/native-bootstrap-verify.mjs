import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { parseResourceReport } from './native-resource-report.mjs';
import { assertNewImagePath, writeCompilerImage } from './native-compiler-image.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
assert.ok(args.length === 0 || (args.length === 2 && args[0] === '--export'), 'usage: node native-bootstrap-verify.mjs [--export <new-image-directory>]');
const exportPath = args.length ? resolve(args[1]) : null;
if (exportPath) assertNewImagePath(exportPath);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-bootstrap-'));
const resources = [];
let resourceProbe;
const sourcePaths = ['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-driver.oox',
  'runtime/native-c.oox', 'runtime/json-string-codec.oox',
  'examples/nested-import-main.oox', 'examples/nested/library.oox'];
const sourceGrants = new Map();
let inputSnapshots;

function run(command, args, env = {}) {
  const result = spawnSync(command, args, {
    cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024,
  });
  assert.ifError(result.error);
  assert.equal(result.signal, null, `${command}: ${result.signal}`);
  assert.equal(result.status, 0, `${command}: ${result.stderr.toString()}`);
  assert.equal(result.stderr.length, 0, `${command}: unexpected diagnostics`);
  return result.stdout;
}

function build(name, source) {
  const path = join(scratch, `${name}.c`);
  const binary = join(scratch, name);
  writeFileSync(path, source);
  run('/usr/bin/cc', ['-std=c11', '-O2', path, '-o', binary], process.env);
  return binary;
}

function compile(binary, input, imports = []) {
  return runNative(binary, [
    '--resource-profile', 'compiler',
    '--config', 'compiler.input', input, '--config', 'compiler.mode', 'bytecode',
    ...[input, ...imports].flatMap(path => ['--source', path, sourceGrants.get(path)]),
  ], `compile:${input}`);
}

function lower(binary, artifact, name, combined = false) {
  const path = join(scratch, name);
  writeFileSync(path, artifact);
  return runNative(binary, [
    '--resource-profile', 'compiler', '--config', 'native.input', name,
    ...(combined ? ['--config', 'compiler.mode', 'lower'] : []),
    '--source', name, path,
  ], `lower:${name}`);
}

function runNative(binary, args, stage, resourceProfile = 'compiler') {
  const result = spawnSync(resourceProbe, [binary, ...args], {
    cwd: scratch, env: {}, timeout: 240000, maxBuffer: 16 * 1024 * 1024,
  });
  assert.ifError(result.error);
  assert.equal(result.signal, null, `${stage}: ${result.signal}`);
  assert.equal(result.status, 0, `${stage}: ${result.stderr.toString()}`);
  const record = parseResourceReport(result.stderr);
  assert.equal(record.exitCode, 0);
  assert.equal(record.signal, 0);
  assert.equal(record.timedOut, false);
  resources.push({ stage, generation: resources.length < 4 ? 'seed' : 'regenerated',
    resourceProfile, ...record, outputBytes: result.stdout.length });
  return result.stdout;
}

function transported(path) {
  return Buffer.concat([inputSnapshots.get(path), Buffer.from('\n')]);
}

function fingerprint(path) {
  return createHash('sha256').update(inputSnapshots.get(path)).digest('hex');
}

try {
  inputSnapshots = new Map([...sourcePaths, 'scripts/native-resource-probe.c',
    'build/native-compiler.c', 'build/native-driver.c',
    'build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
    'build/bytecode/examples__nested-import-main.oox.ooxbc',
    'build/bytecode/oox-native.oox.ooxbc',
  ].map(path => [path, readFileSync(join(root, path))]));
  for (const [index, path] of sourcePaths.entries()) {
    const snapshot = join(scratch, `source-${index}.oox`);
    writeFileSync(snapshot, inputSnapshots.get(path));
    sourceGrants.set(path, snapshot);
  }
  resourceProbe = build('resource-probe', inputSnapshots.get('scripts/native-resource-probe.c'));
  // These C inputs are the explicit seeds; this verifier never invokes the Rust launcher.
  const compilerC = inputSnapshots.get('build/native-compiler.c');
  const driverC = inputSnapshots.get('build/native-driver.c');
  const compiler = build('seed-compiler', compilerC);
  const driver = build('seed-driver', driverC);
  const compilerArtifact = compile(compiler, 'compiler/ooxc.oox');
  const imports = ['runtime/native-c.oox', 'runtime/json-string-codec.oox'];
  const driverArtifact = compile(compiler, 'runtime/native-driver.oox', imports);
  assert.deepEqual(compilerArtifact, transported('build/bytecode/ooxc.oox.ooxbc'), 'compiler bytecode reproduction differs');
  assert.deepEqual(driverArtifact, transported('build/bytecode/runtime__native-driver.oox.ooxbc'), 'driver bytecode reproduction differs');
  const regeneratedCompilerC = lower(driver, compilerArtifact, 'compiler.ooxbc');
  const regeneratedDriverC = lower(driver, driverArtifact, 'driver.ooxbc');
  assert.deepEqual(regeneratedCompilerC, compilerC, 'compiler C regeneration differs');
  assert.deepEqual(regeneratedDriverC, driverC, 'driver C regeneration differs');
  const regeneratedCompiler = build('regenerated-compiler', regeneratedCompilerC);
  const regeneratedDriver = build('regenerated-driver', regeneratedDriverC);
  assert.deepEqual(compile(regeneratedCompiler, 'compiler/ooxc.oox'), compilerArtifact);
  assert.deepEqual(compile(regeneratedCompiler, 'runtime/native-driver.oox', imports), driverArtifact);
  assert.deepEqual(lower(regeneratedDriver, compilerArtifact, 'compiler-again.ooxbc'), compilerC);
  assert.deepEqual(lower(regeneratedDriver, driverArtifact, 'driver-again.ooxbc'), driverC);
  const nestedArtifact = compile(regeneratedCompiler, 'examples/nested-import-main.oox', ['examples/nested/library.oox']);
  assert.deepEqual(nestedArtifact, transported('build/bytecode/examples__nested-import-main.oox.ooxbc'), 'nested import bytecode differs');
  const nestedC = lower(regeneratedDriver, nestedArtifact, 'nested.ooxbc');
  const nestedBinary = build('nested-import', nestedC);
  assert.deepEqual(runNative(nestedBinary, [], 'execute:nested-import', 'default'), Buffer.from('nested import\n'));
  const entryImports = ['compiler/ooxc.oox', ...imports];
  const entryArtifact = compile(regeneratedCompiler, 'oox-native.oox', entryImports);
  assert.deepEqual(entryArtifact, transported('build/bytecode/oox-native.oox.ooxbc'), 'entry bytecode reproduction differs');
  const entryC = lower(regeneratedDriver, entryArtifact, 'entry.ooxbc');
  const entryFirst = build('entry-first-generation', entryC);
  assert.deepEqual(compile(entryFirst, 'oox-native.oox', entryImports), entryArtifact, 'first generation entry bytecode differs');
  const entryAgainC = lower(entryFirst, entryArtifact, 'entry-again.ooxbc', true);
  assert.deepEqual(entryAgainC, entryC, 'first generation entry C differs');
  const entrySecond = build('entry-second-generation', entryAgainC);
  assert.deepEqual(compile(entrySecond, 'oox-native.oox', entryImports), entryArtifact, 'second generation entry bytecode differs');
  assert.deepEqual(lower(entrySecond, entryArtifact, 'entry-final.ooxbc', true), entryC, 'second generation entry C differs');
  const entryNestedC = runNative(entrySecond, [
    '--config', 'compiler.mode', 'compile',
    '--config', 'compiler.input', 'examples/nested-import-main.oox',
    ...['examples/nested-import-main.oox', 'examples/nested/library.oox']
      .flatMap(path => ['--source', path, sourceGrants.get(path)]),
  ], 'compile-and-lower:nested-import', 'default');
  assert.deepEqual(entryNestedC, nestedC, 'combined source-to-C output differs');
  const entryNested = build('entry-nested-import', entryNestedC);
  assert.deepEqual(runNative(entryNested, [], 'execute:entry-nested-import', 'default'), Buffer.from('nested import\n'));
  assert.deepEqual(runNative(entrySecond, [
    '--config', 'compiler.mode', 'unsupported',
    '--source', 'oox-native.oox', sourceGrants.get('oox-native.oox'),
  ], 'reject:unsupported-entry-mode', 'default'), Buffer.from('compiler-error\nunsupported native compiler mode\n'));
  for (const [path, snapshot] of inputSnapshots) {
    assert.deepEqual(readFileSync(join(root, path)), snapshot, `input changed during verification: ${path}`);
  }
  const report = {
    platform: process.platform, architecture: process.arch,
    resourceProfile: 'compiler', environment: 'empty', workingDirectory: 'isolated',
    compilerArtifactBytes: compilerArtifact.length - 1,
    driverArtifactBytes: driverArtifact.length - 1,
    entryArtifactBytes: entryArtifact.length - 1,
    entryArtifactSha256: fingerprint('build/bytecode/oox-native.oox.ooxbc'),
    entryCSha256: createHash('sha256').update(entryC).digest('hex'),
    entrySourceSha256: fingerprint('oox-native.oox'),
    exactNativeEntryRegeneration: true,
    exactNativeEntrySourceExecution: true,
    compilerCSha256: createHash('sha256').update(compilerC).digest('hex'),
    driverCSha256: createHash('sha256').update(driverC).digest('hex'),
    compilerSourceSha256: fingerprint('compiler/ooxc.oox'),
    backendSourceSha256: fingerprint('runtime/native-c.oox'),
    driverSourceSha256: fingerprint('runtime/native-driver.oox'),
    codecSourceSha256: fingerprint('runtime/json-string-codec.oox'),
    resourceProbeSha256: fingerprint('scripts/native-resource-probe.c'),
    nestedSourceSha256: fingerprint('examples/nested-import-main.oox'),
    nestedLibrarySha256: fingerprint('examples/nested/library.oox'),
    exactNestedImportExecution: true,
    sourceGrants: 'immutable snapshots of fingerprinted inputs',
    nativeBuildFlags: ['-std=c11', '-O2'],
    exactNativeRegeneration: true, rustLauncherInvoked: false,
    resourceMeasurement: 'wait4 child peak RSS; monotonic elapsed time includes fork/exec/wait',
    physicalResourceAcceptance: false, resources,
  };
  if (exportPath) {
    writeCompilerImage(exportPath, {
      binary: readFileSync(entrySecond), cSource: entryC,
      artifact: inputSnapshots.get('build/bytecode/oox-native.oox.ooxbc'),
      sources: inputSnapshots, report,
    });
  }
  console.log(JSON.stringify(report, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
