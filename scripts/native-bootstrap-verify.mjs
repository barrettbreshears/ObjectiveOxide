import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { parseBootstrapProgram, parseBootstrapCapture } from './native-bootstrap-program.mjs';
import { bootstrapProgress } from './native-bootstrap-progress.mjs';
import { buildBootstrapTool } from './native-bootstrap-tool-build.mjs';
import { systemCompiler, systemStrip } from './native-system-compiler.mjs';
import { assertNewImagePath, imageSources, verifyCompilerImage, writeCompilerImage } from './native-compiler-image.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const options = new Map();
assert.equal(args.length % 2, 0, 'usage: node native-bootstrap-verify.mjs [--from-image <trusted-image>] [--export <new-image-directory>] [--build-optimization O1|O2]');
for (let index = 0; index < args.length; index += 2) {
  assert.ok(['--from-image', '--export', '--build-optimization'].includes(args[index]) && !options.has(args[index]), 'invalid or duplicate bootstrap option');
  options.set(args[index], args[index] === '--build-optimization' ? args[index + 1] : resolve(args[index + 1]));
}
const buildOptimization = options.get('--build-optimization') ?? 'O2';
assert.ok(buildOptimization === 'O2' || (buildOptimization === 'O1' && process.platform === 'linux'),
  'invalid bootstrap build optimization');
const exportPath = options.get('--export') ?? null;
if (exportPath) assertNewImagePath(exportPath);
const fromImage = options.get('--from-image') ?? null;
const seedManifest = fromImage ? verifyCompilerImage(fromImage) : null;
const buildCompiler = systemCompiler();
const stripExecutable = exportPath ? systemStrip() : null;
if (seedManifest) assert.equal(seedManifest.formatVersion, 3, 'image-backed bootstrap requires image format 3');
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-bootstrap-'));
const optimizationPath = join(scratch, 'build-optimization');
writeFileSync(optimizationPath, buildOptimization, { mode: 0o600 });
const resources = [];
let processRunner;
let processReference;
const sourcePaths = ['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-driver.oox',
  'runtime/native-c.oox', 'runtime/json-string-codec.oox',
  'examples/nested-import-main.oox', 'examples/nested/library.oox'];
const sourceGrants = new Map();
let inputSnapshots;
let inputDigests;
let toolSnapshots;
let stagePolicy;
const stageReferences = new Map();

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

function build(name, source, crypto = false) {
  const path = join(scratch, `${name}.c`);
  const binary = join(scratch, name);
  writeFileSync(path, source);
  run(buildCompiler, ['-std=c11', '-O2', ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), path, '-o', binary,
    ...(crypto && process.platform !== 'darwin' ? ['-lcrypto'] : [])], process.env);
  return binary;
}

function preflight(row, index) {
  assert.equal(index, resources.length, 'bootstrap transport stage counter mismatch');
  const { stage, generation, profile } = row;
  const metadata = ['--config', 'stage.index', String(resources.length), '--config', 'stage.name', stage,
    '--config', 'stage.generation', generation, '--config', 'stage.profile', profile];
  const references = [...stageReferences].flatMap(([logical, path]) => ['--source', logical, path]);
  assert.equal(stagePolicy('plan-bootstrap-stage', [...metadata, ...references]).toString(), 'native bootstrap stage planned\n');
}


function nativeProcessSource(compiler, driver = null) {
  const source = join(scratch, 'process-driver.oox');
  writeFileSync(source, inputSnapshots.get('runtime/native-bootstrap-process-driver.oox'));
  const compiled = run(compiler, ['--resource-profile', 'compiler', '--config', 'compiler.mode', driver ? 'bytecode' : 'compile',
    '--config', 'compiler.input', 'native-bootstrap-process-driver.oox',
    '--source', 'native-bootstrap-process-driver.oox', source,
    ...toolSnapshots.flatMap(input => ['--source', input.logical, input.snapshot])]);
  if (!driver) return compiled;
  const artifact = join(scratch, 'process-driver.ooxbc'); writeFileSync(artifact, compiled);
  return run(driver, ['--resource-profile', 'compiler', '--config', 'native.input', 'process-driver.ooxbc',
    '--source', 'process-driver.ooxbc', artifact]);
}

function nativeImagePublisher(compiler, driver = null, reference = null) {
  const snapshots = toolSnapshots;
  // Packaging is separate from the fixed twenty-stage compiler bootstrap report.
  const compiled = run(compiler, ['--resource-profile', 'compiler', '--config', 'compiler.mode', driver ? 'bytecode' : 'compile',
    '--config', 'compiler.input', snapshots[0].logical,
    ...snapshots.flatMap(source => ['--source', source.logical, source.snapshot])]);
  let c = compiled;
  if (driver) {
    const artifact = join(scratch, 'stage-tool.ooxbc'); writeFileSync(artifact, compiled);
    c = run(driver, ['--resource-profile', 'compiler', '--config', 'native.input', 'stage-tool.ooxbc',
      '--source', 'stage-tool.ooxbc', artifact]);
  }
  if (reference) {
    const seed = join(scratch, 'seed-tool-reference.c'); writeFileSync(seed, reference.c);
    const again = join(scratch, 'regenerated-tool-reference.c'); writeFileSync(again, c);
    assert.equal(reference.stageVerifier('inspect-bootstrap-tool-regeneration', [
      '--source', 'tool/seed.c', seed, '--source', 'tool/again.c', again]).toString(),
    'native bootstrap tool regenerated\n');
  }
  let publisher;
  if (reference) {
    assert.equal(run(processRunner, ['--resource-profile', 'compiler', '--config', 'operation', 'build-image-tool',
      '--config', 'platform', process.platform,
      '--source', 'tool/seed.c', join(scratch, 'seed-tool-reference.c'),
      '--source', 'tool/again.c', join(scratch, 'regenerated-tool-reference.c'),
      '--output', 'tool/source', join(scratch, 'image-publisher.c'),
      '--execute', 'build.compiler', buildCompiler, '--execute-directory', 'bootstrap.work', scratch,
    ]).toString(), 'native bootstrap image tool built\n');
    publisher = join(scratch, 'image-publisher');
  } else {
    publisher = fromImage ? buildBootstrapTool({ compiler, input: snapshots[0].logical,
      sources: snapshots, reference: c, scratch, platform: process.platform, label: 'seed-image-tool', run }) :
      build('seed-image-publisher', c, c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n')));
  }
  const verifyToolSources = () => {
    const verified = run(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-tool-sources',
      ...snapshots.flatMap(source => ['--config', `tool/${source.logical}`, source.sha256,
        '--asset', `tool/${source.logical}`, join(root, source.path)])]);
    assert.equal(verified.toString(), 'native image tool sources verified\n', 'invalid native tool source verification acknowledgement');
  };
  const inputVerifier = () => {
    verifyToolSources();
    const verified = run(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-bootstrap-inputs',
      ...[...inputDigests].flatMap(([path, sha256]) => ['--config', `bootstrap/${path}`, sha256,
        '--asset', `bootstrap/${path}`, join(root, path)])]);
    assert.equal(verified.toString(), 'native bootstrap inputs verified\n', 'invalid native bootstrap input verification acknowledgement');
    verifyToolSources();
  };
  function payloadGrants(files) {
    return [...files].flatMap(([path, bytes], index) => {
      const snapshot = join(scratch, `image-payload-${index}`); writeFileSync(snapshot, bytes);
      return [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, snapshot];
    });
  }
  let expectedManifestDigest;
  const evidenceVerifier = files => {
    verifyToolSources();
    const expectedManifest = run(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'emit-manifest',
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      ...payloadGrants(files)]);
    assert.ok(expectedManifest.length > 0 && expectedManifest.length <= 16384, 'invalid native manifest output');
    expectedManifestDigest = createHash('sha256').update(expectedManifest).digest('hex');
    verifyToolSources();
  };
  const directoryCreator = (destination, files) => {
    assert.match(expectedManifestDigest ?? '', /^[a-f0-9]{64}$/, 'missing native evidence preflight');
    verifyToolSources();
    const result = spawnSync(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'prepare-image',
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      '--directory-new', 'image', destination, ...payloadGrants(files)],
    { cwd: scratch, env: {}, timeout: 240000, maxBuffer: 16384 });
    const receipt = result.stdout?.toString().match(/^native image directory identity: ([0-9]{1,20}):([0-9]{1,20})\n/);
    const ownedDirectory = receipt ? { dev: BigInt(receipt[1]), ino: BigInt(receipt[2]) } : null;
    try {
      assert.ifError(result.error); assert.equal(result.signal, null);
      assert.equal(result.status, 0, result.stderr?.toString()); assert.equal(result.stderr.length, 0);
      assert.ok(receipt, 'missing native directory identity');
      assert.equal(result.stdout.toString(), receipt[0] + 'native image directories prepared\n');
      verifyToolSources();
      return ownedDirectory;
    } catch (error) {
      if (ownedDirectory) error.ownedDirectory = ownedDirectory;
      throw error;
    }
  };
  const directoryGrants = destination => ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime'].flatMap(path =>
    ['--directory-read', path ? `image/${path}` : 'image', path ? join(destination, path) : destination]);
  let expectedDirectoryIdentity;
  const directoryVerifier = (destination, owned) => {
    verifyToolSources();
    const expected = `${owned.dev}:${owned.ino}`;
    const verified = run(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-directories',
      '--config', 'directory.identity', expected, ...directoryGrants(destination)]);
    assert.equal(verified.toString(), 'native image directories verified\n', 'invalid native directory verification acknowledgement');
    expectedDirectoryIdentity = expected;
    verifyToolSources();
  };
  const imagePublisher = (destination, files) => {
    assert.match(expectedManifestDigest ?? '', /^[a-f0-9]{64}$/, 'missing intended native manifest digest');
    verifyToolSources();
    const payloads = [...files].map(([path, bytes], index) => {
      const snapshot = join(scratch, `image-payload-${index}`); writeFileSync(snapshot, bytes);
      return { path, snapshot };
    });
    const acknowledgement = run(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'publish-image',
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      '--output', 'manifest.json', join(destination, 'manifest.json'),
      ...payloads.flatMap(({ path, snapshot }) => [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, snapshot,
        path === 'bin/oox' || path === 'bin/oox-native' ? '--output-executable' : '--output', path, join(destination, path)])]);
    assert.equal(acknowledgement.toString(), 'native image payloads and manifest published\n', 'invalid native publication acknowledgement');
    verifyToolSources();
  };
  const imageVerifier = destination => {
    assert.match(expectedManifestDigest ?? '', /^[a-f0-9]{64}$/, 'missing intended native manifest digest');
    assert.match(expectedDirectoryIdentity ?? '', /^[0-9]{1,20}:[0-9]{1,20}$/, 'missing prepared native directory identity');
    verifyToolSources();
    const manifest = join(destination, 'manifest.json');
    const verified = run(publisher, ['--resource-profile', 'compiler', '--config', 'operation', 'verify-owned',
      '--config', 'directory.identity', expectedDirectoryIdentity,
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      '--config', 'manifest', 'manifest.json', '--config', 'expected', expectedManifestDigest,
      ...directoryGrants(destination),
      '--source', 'manifest.json', manifest,
      ...['bin/oox', 'bin/oox-native', 'share/native-entry.c', 'share/compiler.ooxbc', 'share/bootstrap-verification.json',
        ...imageSources.map(path => `src/${path}`)].flatMap(path => [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, join(destination, path)])]);
    assert.equal(verified.toString(), 'native image snapshots verified\n', 'invalid native image verification acknowledgement');
    verifyToolSources();
  };
  const stageVerifier = (operation, grants) => run(publisher, ['--resource-profile', 'compiler',
    '--config', 'operation', operation, ...grants]);
  return { c, stageVerifier, verifyToolSources, inputVerifier, evidenceVerifier, directoryCreator, directoryVerifier, imagePublisher, imageVerifier };
}

try {
  inputSnapshots = new Map([...sourcePaths, 'runtime/native-bootstrap-process-driver.oox',
    'build/native-compiler.c', 'build/native-driver.c',
    'build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
    'build/bytecode/examples__nested-import-main.oox.ooxbc',
    'build/bytecode/oox-native.oox.ooxbc',
  ].map(path => [path, readFileSync(join(root, path))]));
  inputDigests = new Map([...inputSnapshots].map(([path, bytes]) => [path, createHash('sha256').update(bytes).digest('hex')]));
  toolSnapshots = ['native-image-tool-driver', 'native-image-manifest', 'native-bootstrap-evidence',
    'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec'].map((name, index) => {
    const path = `runtime/${name}.oox`;
    const bytes = inputSnapshots.get(path) ?? readFileSync(join(root, path));
    const snapshot = join(scratch, `manifest-source-${index}.oox`); writeFileSync(snapshot, bytes);
    return { path, snapshot, logical: `${name}.oox`, sha256: createHash('sha256').update(bytes).digest('hex') };
  });
  for (const [path, bytes] of inputSnapshots) {
    if (!path.startsWith('build/')) continue;
    const snapshot = join(scratch, `reference-${stageReferences.size}`); writeFileSync(snapshot, bytes);
    stageReferences.set(path, snapshot);
  }
  for (const [index, path] of sourcePaths.entries()) {
    const snapshot = join(scratch, `source-${index}.oox`);
    writeFileSync(snapshot, inputSnapshots.get(path));
    sourceGrants.set(path, snapshot);
  }
  // Cold C seeds establish the first image. Image-backed runs build them natively.
  const compilerC = inputSnapshots.get('build/native-compiler.c');
  const driverC = inputSnapshots.get('build/native-driver.c');
  const compiler = fromImage ? join(fromImage, seedManifest.entrypoint) : build('seed-compiler', compilerC);
  const driver = fromImage ? null : build('seed-driver', driverC);
  processReference = nativeProcessSource(compiler, driver);
  processRunner = fromImage ? buildBootstrapTool({ compiler, input: 'native-bootstrap-process-driver.oox',
    sources: [{ logical: 'native-bootstrap-process-driver.oox', snapshot: join(scratch, 'process-driver.oox') }, ...toolSnapshots],
    reference: processReference, scratch, platform: process.platform, label: 'process-executor', run }) :
    build('native-process-runner', processReference, true);
  const seedPublisher = nativeImagePublisher(compiler, driver);
  stagePolicy = seedPublisher.stageVerifier;
  if (fromImage) {
    const manifest = join(fromImage, 'manifest.json');
    assert.equal(stagePolicy('inspect-bootstrap-seed-image', [
      '--config', 'expected', createHash('sha256').update(readFileSync(manifest)).digest('hex'),
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      '--source', 'manifest.json', manifest,
      ...seedManifest.files.flatMap(({ path }) => [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, join(fromImage, path)]),
    ]).toString(), 'native bootstrap seed image verified\n');
  }
  const program = parseBootstrapProgram(stagePolicy('emit-bootstrap-program',
    [...stageReferences].flatMap(([logical, path]) => ['--source', logical, path])));
  const outputs = new Map(program.stages.map(row => [row.output, { path: join(scratch, row.output) }]));
  let receipt;
  try {
    receipt = run(processRunner, ['--resource-profile', 'compiler', '--config', 'operation', fromImage ? 'bootstrap-seeds' : 'bootstrap',
      '--source', 'bootstrap/build-optimization', optimizationPath,
      '--config', 'platform', process.platform,
      ...(fromImage ? ['--output', 'seed/seed-compiler', join(scratch, 'seed-compiler.c'),
        '--output', 'seed/seed-driver', join(scratch, 'seed-driver.c')] :
        ['--execute', 'seed-compiler', compiler, '--execute', 'seed-driver', driver]),
      '--execute', 'build.compiler', buildCompiler, '--execute-directory', 'bootstrap.work', scratch,
      ...[...sourceGrants].flatMap(([key, path]) => ['--config', `binding.source/${key}`, path]),
      ...[...outputs].flatMap(([key, { path }]) => ['--config', `binding.output/${key}`, path, '--output', `stage/${key}`, path]),
      ...program.stages.filter(row => row.build).flatMap(row => ['--output', `build/${row.build}`, join(scratch, `${row.build}.c`)]),
      ...[...stageReferences].flatMap(([logical, path]) => ['--source', logical, path]),
    ]);
  } catch (error) {
    throw new Error(`bootstrap partial progress (not acceptance): ${JSON.stringify(bootstrapProgress(scratch, program.stages))}`,
      { cause: error });
  }
  const records = parseBootstrapCapture(receipt);
  assert.ok(Array.isArray(records), 'invalid native bootstrap loop receipt');
  assert.equal(records.length, program.stages.length, 'native bootstrap receipt count mismatch');
  for (const [index, row] of program.stages.entries()) {
    preflight(row, index);
    const metadata = ['--config', 'stage.index', String(index), '--config', 'stage.name', row.stage,
      '--config', 'stage.generation', row.generation, '--config', 'stage.profile', row.profile];
    const record = records[index];
    const child = Object.fromEntries(['elapsedNanoseconds', 'peakResidentBytes', 'userMicroseconds', 'systemMicroseconds',
      'exitCode', 'signal', 'timedOut'].map(key => [key, record[key]]));
    const report = join(scratch, 'child-report');
    writeFileSync(report, `native-resource ${JSON.stringify(child)}\n`);
    stagePolicy('inspect-bootstrap-child', [...metadata, '--config', 'child.status', '0',
      '--config', 'child.signal', '', '--source', 'child.report', report]);
    const output = outputs.get(row.output);
    output.bytes = readFileSync(output.path);
    // Each policy check consumes at most one reference. Supplying the entire
    // growing set can exceed the host's aggregate source-grant byte limit.
    const referenceNames = ['build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
      'build/native-compiler.c', 'build/native-driver.c', 'build/bytecode/ooxc.oox.ooxbc',
      'build/bytecode/runtime__native-driver.oox.ooxbc', 'build/native-compiler.c', 'build/native-driver.c',
      'build/bytecode/examples__nested-import-main.oox.ooxbc', null, null, 'build/bytecode/oox-native.oox.ooxbc',
      null, 'build/bytecode/oox-native.oox.ooxbc', 'capture/12', 'build/bytecode/oox-native.oox.ooxbc',
      'capture/12', 'capture/9', null, null];
    const reference = referenceNames[index];
    const referenceGrants = reference === null ? [] : ['--source', reference, stageReferences.get(reference)];
    assert.ok(reference === null || stageReferences.has(reference), `missing stage reference: ${reference}`);
    const acknowledgement = stagePolicy('inspect-bootstrap-stage', [...metadata, '--source', 'actual', output.path,
      ...referenceGrants]).toString();
    const acceptance = acknowledgement.match(/^native bootstrap stage accepted(?: (capture\/[0-9]+))?\n$/);
    assert.ok(acceptance, 'invalid native stage acceptance acknowledgement');
    if (acceptance[1]) {
      assert.equal(stageReferences.has(acceptance[1]), false, 'duplicate native stage capture');
      stageReferences.set(acceptance[1], output.path);
    }
    resources.push(record);
  }
  assert.equal(stagePolicy('inspect-bootstrap-completion', [
    '--config', 'stage.count', String(resources.length),
    ...[...stageReferences].flatMap(([logical, path]) => ['--source', logical, path]),
  ]).toString(), 'native bootstrap program complete\n');
  const entryC = outputs.get('entryC').bytes;
  const entrySecond = join(scratch, 'entry-second-generation');
  const publisher = nativeImagePublisher(entrySecond, null, seedPublisher);
  const processSeed = join(scratch, 'process-seed.c'), processAgain = join(scratch, 'process-again.c');
  writeFileSync(processSeed, processReference); writeFileSync(processAgain, nativeProcessSource(entrySecond));
  assert.equal(publisher.stageVerifier('inspect-bootstrap-tool-regeneration', [
    '--source', 'tool/seed.c', processSeed, '--source', 'tool/again.c', processAgain,
  ]).toString(), 'native bootstrap tool regenerated\n', 'native process executor regeneration failed');
  publisher.inputVerifier();
  const resourcePath = join(scratch, 'report-resources.json');
  writeFileSync(resourcePath, JSON.stringify(resources));
  const sharedReportInputs = new Set(['oox-native.oox', 'compiler/ooxc.oox',
    'runtime/native-c.oox', 'runtime/json-string-codec.oox', 'build/bytecode/oox-native.oox.ooxbc']);
  const reportInputs = [...inputSnapshots].flatMap(([path, bytes], index) => {
    const snapshot = join(scratch, `report-input-${index}`);
    writeFileSync(snapshot, bytes);
    return ['--config', `bootstrap/${path}`, inputDigests.get(path),
      ...(sharedReportInputs.has(path) ? [] : ['--asset', `bootstrap/${path}`, snapshot])];
  });
  const report = parseBootstrapCapture(publisher.stageVerifier('emit-bootstrap-report', [
    '--source', 'bootstrap/build-optimization', optimizationPath,
    '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
    '--source', 'report.resources', resourcePath, ...reportInputs,
    '--asset', 'share/native-entry.c', outputs.get('entryC').path,
    '--asset', 'share/compiler.ooxbc', stageReferences.get('build/bytecode/oox-native.oox.ooxbc'),
    ...imageSources.filter(path => path !== 'runtime/native-driver.oox').flatMap(path =>
      ['--asset', `src/${path}`, sourceGrants.get(path)]),
  ]));
  if (exportPath) {
    assert.equal(run(processRunner, ['--resource-profile', 'compiler', '--config', 'operation', 'strip-image-entry',
      '--execute', 'build.strip', stripExecutable, '--execute-directory', 'bootstrap.work', scratch,
      ...[...sourceGrants].flatMap(([key, path]) => ['--config', `binding.source/${key}`, path]),
      '--source', 'build/bytecode/oox-native.oox.ooxbc', stageReferences.get('build/bytecode/oox-native.oox.ooxbc'),
    ]).toString(), 'native bootstrap image entry stripped\n');
    const { evidenceVerifier, imagePublisher, directoryCreator, directoryVerifier, imageVerifier } = publisher;
    writeCompilerImage(exportPath, {
      binary: readFileSync(entrySecond), cSource: entryC,
      artifact: inputSnapshots.get('build/bytecode/oox-native.oox.ooxbc'),
      sources: inputSnapshots, report, evidenceVerifier, imagePublisher, directoryCreator, directoryVerifier, imageVerifier,
    });
  }
  console.log(JSON.stringify(report, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
