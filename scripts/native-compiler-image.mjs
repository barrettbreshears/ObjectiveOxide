import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstatSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const imageSources = ['oox-native.oox', 'compiler/ooxc.oox',
  'runtime/native-c.oox', 'runtime/json-string-codec.oox'];
const legacyFiles = ['bin/oox-native', 'share/native-entry.c',
  'share/bootstrap-verification.json', 'share/compiler.ooxbc',
  ...imageSources.map(path => `src/${path}`)].sort();
const expectedFiles = [...legacyFiles, 'bin/oox'].sort();
const legacyCommands = ['bytecode', 'compile', 'lower', 'build', 'run'];
const commands = [...legacyCommands, 'serve'];
const directories = ['bin', 'share', 'src', 'src/compiler', 'src/runtime'];

function digest(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

export function assertNewImagePath(path) {
  try {
    lstatSync(path);
  } catch (error) {
    if (error.code === 'ENOENT') return;
    throw error;
  }
  throw new Error(`native compiler image already exists: ${path}`);
}

function validateReport(report) {
  for (const flag of ['exactNativeRegeneration', 'exactNativeEntryRegeneration',
    'exactNativeEntrySourceExecution', 'exactNestedImportExecution']) {
    assert.equal(report[flag], true, `unverified native image: ${flag}`);
  }
  assert.equal(report.rustLauncherInvoked, false);
  assert.equal(report.physicalResourceAcceptance, false);
  assert.equal(report.platform, process.platform, 'image platform differs');
  assert.equal(report.architecture, process.arch, 'image architecture differs');
  assert.equal(report.environment, 'empty');
  assert.equal(report.workingDirectory, 'isolated');
  assert.deepEqual(report.nativeBuildFlags, ['-std=c11', '-O2']);
  assert.ok(Array.isArray(report.resources) && report.resources.length >= 20);
  for (const row of report.resources) {
    assert.equal(row.exitCode, 0);
    assert.equal(row.signal, 0);
    assert.equal(row.timedOut, false);
  }
}

function validateEvidence(files, report) {
  validateReport(report);
  assert.equal(digest(files.get('share/native-entry.c')), report.entryCSha256);
  assert.equal(files.get('share/compiler.ooxbc').length, report.entryArtifactBytes);
  assert.equal(digest(files.get('share/compiler.ooxbc')), report.entryArtifactSha256, 'IR evidence differs');
  for (const [path, field] of [
    ['oox-native.oox', 'entrySourceSha256'], ['compiler/ooxc.oox', 'compilerSourceSha256'],
    ['runtime/native-c.oox', 'backendSourceSha256'], ['runtime/json-string-codec.oox', 'codecSourceSha256'],
  ]) assert.equal(digest(files.get(`src/${path}`)), report[field], `source evidence differs: ${path}`);
  assert.ok(files.get('share/compiler.ooxbc').toString('utf8').startsWith('oox-bytecode 1\n'));
}

export function writeCompilerImage(destination, { binary, cSource, artifact, sources, report }) {
  const files = new Map([
    ['bin/oox', readFileSync(new URL('./native-compiler-launcher.sh', import.meta.url))],
    ['bin/oox-native', binary], ['share/native-entry.c', cSource],
    ['share/compiler.ooxbc', artifact],
    ['share/bootstrap-verification.json', Buffer.from(`${JSON.stringify(report, null, 2)}\n`)],
    ...imageSources.map(path => [`src/${path}`, sources.get(path)]),
  ]);
  for (const path of expectedFiles) assert.ok(Buffer.isBuffer(files.get(path)) && files.get(path).length > 0, `missing image payload: ${path}`);
  validateEvidence(files, report);
  destination = resolve(destination);
  assertNewImagePath(destination);
  // Exclusive creation protects existing directories and dangling symlinks alike.
  mkdirSync(destination, { mode: 0o700 });
  const owned = lstatSync(destination);
  try {
    for (const path of directories) mkdirSync(join(destination, path), { mode: 0o700 });
    for (const [path, bytes] of files) {
      writeFileSync(join(destination, path), bytes, {
        flag: 'wx', mode: path.startsWith('bin/') ? 0o755 : 0o644,
      });
    }
    const manifest = {
      formatVersion: 3, kind: 'objective-oxide-native-compiler',
      platform: report.platform, architecture: report.architecture,
      entrypoint: 'bin/oox-native', modes: ['bytecode', 'lower', 'compile'],
      commandEntrypoint: 'bin/oox', commands,
      installedRustCommandReplaced: false,
      files: expectedFiles.map(path => ({ path, bytes: files.get(path).length, sha256: digest(files.get(path)) })),
    };
    writeFileSync(join(destination, 'manifest.json'), `${JSON.stringify(manifest, null, 2)}\n`, { flag: 'wx', mode: 0o644 });
    verifyCompilerImage(destination);
    return manifest;
  } catch (error) {
    try {
      const current = lstatSync(destination);
      if (current.isDirectory() && current.dev === owned.dev && current.ino === owned.ino) {
        rmSync(destination, { recursive: true, force: true });
      }
    } catch (cleanupError) {
      if (cleanupError.code !== 'ENOENT') throw new AggregateError([error, cleanupError], 'native image export and cleanup failed');
    }
    throw error;
  }
}

function regular(path, directory = false) {
  const stat = lstatSync(path);
  assert.ok(directory ? stat.isDirectory() : stat.isFile(), `image path is not a regular ${directory ? 'directory' : 'file'}: ${path}`);
  return stat;
}

export function verifyCompilerImage(destination) {
  destination = resolve(destination);
  regular(destination, true);
  for (const path of directories) regular(join(destination, path), true);
  regular(join(destination, 'manifest.json'));
  const manifest = JSON.parse(readFileSync(join(destination, 'manifest.json'), 'utf8'));
  assert.ok([1, 2, 3].includes(manifest.formatVersion), 'unsupported compiler image format');
  assert.equal(manifest.kind, 'objective-oxide-native-compiler');
  assert.equal(manifest.entrypoint, 'bin/oox-native');
  assert.equal(manifest.installedRustCommandReplaced, false);
  assert.deepEqual(manifest.modes, ['bytecode', 'lower', 'compile']);
  if (manifest.formatVersion >= 2) {
    assert.equal(manifest.commandEntrypoint, 'bin/oox');
    assert.deepEqual(manifest.commands, manifest.formatVersion === 2 ? legacyCommands : commands);
  } else {
    assert.equal(manifest.commandEntrypoint, undefined);
    assert.equal(manifest.commands, undefined);
  }
  assert.ok(Array.isArray(manifest.files));
  assert.deepEqual(manifest.files.map(file => file.path).sort(), manifest.formatVersion === 1 ? legacyFiles : expectedFiles, 'unexpected/duplicate image paths');
  const files = new Map();
  for (const record of manifest.files) {
    const stat = regular(join(destination, record.path));
    assert.ok(Number.isSafeInteger(record.bytes) && record.bytes > 0);
    assert.match(record.sha256, /^[a-f0-9]{64}$/);
    assert.equal(stat.size, record.bytes, `image size differs: ${record.path}`);
    const bytes = readFileSync(join(destination, record.path));
    assert.equal(digest(bytes), record.sha256, `image digest differs: ${record.path}`);
    files.set(record.path, bytes);
    if (record.path === manifest.entrypoint || record.path === manifest.commandEntrypoint) assert.ok(stat.mode & 0o111, 'native entrypoint is not executable');
  }
  const report = JSON.parse(files.get('share/bootstrap-verification.json').toString('utf8'));
  assert.equal(manifest.platform, report.platform);
  assert.equal(manifest.architecture, report.architecture);
  validateEvidence(files, report);
  return manifest;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.equal(process.argv.length, 4, 'usage: node native-compiler-image.mjs verify <image-directory>');
  assert.equal(process.argv[2], 'verify');
  const manifest = verifyCompilerImage(process.argv[3]);
  console.log(`native compiler image integrity verified: ${manifest.files.length} files; not release authenticity or production acceptance`);
}
