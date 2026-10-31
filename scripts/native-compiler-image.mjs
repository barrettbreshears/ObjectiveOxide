import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstatSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';
import { parseUniqueJson } from './unique-json.mjs';

// Legacy image tooling must not require the staged verifier's dependency graph.
export async function verifyStagedCompilerImage(...args) {
  const staged = await import('./native-pipeline-image-admission.mjs');
  return staged.verifyStagedCompilerImage(...args);
}

export async function publishStagedCompilerImage(...args) {
  const staged = await import('./native-pipeline-image-publication.mjs');
  return staged.publishStagedCompilerImage(...args);
}

export const imageSources = ['oox-native.oox', 'compiler/ooxc.oox',
  'runtime/native-c.oox', 'runtime/json-string-codec.oox'];
const legacyFiles = ['bin/oox-native', 'share/native-entry.c',
  'share/bootstrap-verification.json', 'share/compiler.ooxbc',
  ...imageSources.map(path => `src/${path}`)].sort();
const expectedFiles = [...legacyFiles, 'bin/oox'].sort();
const legacyCommands = ['bytecode', 'compile', 'lower', 'build', 'run'];
const commands = [...legacyCommands, 'serve'];
const directories = ['bin', 'share', 'src', 'src/compiler', 'src/runtime'];
const manifestKeys = ['formatVersion', 'kind', 'platform', 'architecture', 'entrypoint',
  'modes', 'installedRustCommandReplaced', 'files'];

function exactKeys(value, keys, label) {
  assert.ok(value !== null && typeof value === 'object' && !Array.isArray(value), `invalid ${label} object`);
  assert.deepEqual(Object.keys(value).sort(), [...keys].sort(), `unexpected/missing ${label} keys`);
}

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
  const allowedFlags = process.platform === 'linux'
    ? [['-std=c11', '-O2', '-B/usr/bin/'], ['-std=c11', '-O1', '-B/usr/bin/']]
    : [['-std=c11', '-O2']];
  assert.ok(allowedFlags.some(flags => Array.isArray(report.nativeBuildFlags)
    && flags.length === report.nativeBuildFlags.length
    && flags.every((flag, index) => flag === report.nativeBuildFlags[index])), 'invalid bootstrap evidence build flags');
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

function directoryIdentity(identity) {
  assert.ok(identity && typeof identity === 'object' &&
    typeof identity.dev === 'bigint' && identity.dev >= 0n &&
    typeof identity.ino === 'bigint' && identity.ino >= 0n, 'invalid native directory identity');
  return { dev: identity.dev, ino: identity.ino };
}

export function writeCompilerImage(destination, { binary, cSource, artifact, sources, report, manifestWriter = null, manifestPublisher = null, imagePublisher = null, directoryCreator = null, directoryVerifier = null, imageVerifier = null, evidenceVerifier = null }) {
  assert.ok(manifestWriter === null || typeof manifestWriter === 'function', 'invalid manifest writer');
  assert.ok(manifestPublisher === null || typeof manifestPublisher === 'function', 'invalid manifest publisher');
  assert.ok(imagePublisher === null || typeof imagePublisher === 'function', 'invalid image publisher');
  assert.ok(directoryCreator === null || typeof directoryCreator === 'function', 'invalid directory creator');
  assert.ok(directoryVerifier === null || typeof directoryVerifier === 'function', 'invalid directory verifier');
  assert.ok(!directoryVerifier || (directoryCreator && imageVerifier), 'directory verifier requires native creation and image verification');
  assert.ok(imageVerifier === null || typeof imageVerifier === 'function', 'invalid image verifier');
  assert.ok(evidenceVerifier === null || typeof evidenceVerifier === 'function', 'invalid evidence verifier');
  assert.ok(!evidenceVerifier || (directoryCreator && directoryVerifier && imageVerifier), 'evidence verifier requires native creation and verification');
  assert.ok(!imageVerifier || imagePublisher, 'image verifier requires image publisher');
  assert.ok(!directoryCreator || imagePublisher, 'directory creator requires image publisher');
  assert.ok([manifestWriter, manifestPublisher, imagePublisher].filter(Boolean).length <= 1, 'ambiguous manifest adapter');
  const files = new Map([
    ['bin/oox', readFileSync(new URL('./native-compiler-launcher.sh', import.meta.url))],
    ['bin/oox-native', binary], ['share/native-entry.c', cSource],
    ['share/compiler.ooxbc', artifact],
    ['share/bootstrap-verification.json', Buffer.from(`${JSON.stringify(report, null, 2)}\n`)],
    ...imageSources.map(path => [`src/${path}`, sources.get(path)]),
  ]);
  for (const path of expectedFiles) assert.ok(Buffer.isBuffer(files.get(path)) && files.get(path).length > 0, `missing image payload: ${path}`);
  if (!evidenceVerifier) validateEvidence(files, report);
  destination = resolve(destination);
  assertNewImagePath(destination);
  if (evidenceVerifier) {
    assert.equal(evidenceVerifier(files), undefined, 'invalid native evidence verification acknowledgement');
  }
  let owned = null;
  try {
    if (directoryCreator) {
      owned = directoryIdentity(directoryCreator(destination, files));
      if (directoryVerifier) {
        assert.equal(directoryVerifier(destination, { ...owned }), undefined, 'invalid native directory verification acknowledgement');
      } else {
        const current = lstatSync(destination, { bigint: true });
        assert.ok(current.isDirectory() && current.dev === owned.dev && current.ino === owned.ino, 'native directory identity differs');
        assert.equal(current.mode & 0o7777n, 0o700n, 'invalid prepared root permissions');
        for (const path of directories) assert.equal(regular(join(destination, path), true).mode & 0o7777, 0o700, 'invalid prepared directory permissions');
      }
    } else {
      mkdirSync(destination, { mode: 0o700 });
      owned = lstatSync(destination, { bigint: true });
      for (const path of directories) mkdirSync(join(destination, path), { mode: 0o700 });
    }
    if (imageVerifier) {
      assert.equal(imagePublisher(destination, files), undefined, 'invalid native publication acknowledgement');
      if (!directoryVerifier) {
        regular(destination, true);
        for (const path of directories) regular(join(destination, path), true);
      }
      assert.equal(imageVerifier(destination), undefined, 'invalid native verification acknowledgement');
      return;
    }
    const manifest = {
      formatVersion: 3, kind: 'objective-oxide-native-compiler',
      platform: report.platform, architecture: report.architecture,
      entrypoint: 'bin/oox-native', modes: ['bytecode', 'lower', 'compile'],
      commandEntrypoint: 'bin/oox', commands,
      installedRustCommandReplaced: false,
      files: expectedFiles.map(path => ({ path, bytes: files.get(path).length, sha256: digest(files.get(path)) })),
    };
    if (imagePublisher) {
      assert.equal(imagePublisher(destination, files), undefined, 'invalid native publication acknowledgement');
      for (const path of expectedFiles) {
        assert.equal(regular(join(destination, path)).mode & 0o7777,
          path === 'bin/oox' || path === 'bin/oox-native' ? 0o755 : 0o600,
          `invalid published payload permissions: ${path}`);
      }
    } else {
      for (const [path, bytes] of files) {
        writeFileSync(join(destination, path), bytes, {
          flag: 'wx', mode: path.startsWith('bin/') ? 0o755 : 0o644,
        });
      }
      if (manifestPublisher) assert.equal(manifestPublisher(destination), undefined, 'invalid native publication acknowledgement');
    }
    if (manifestPublisher || imagePublisher) {
      const path = join(destination, 'manifest.json');
      const stat = regular(path);
      assert.ok(stat.size > 0 && stat.size <= 16384, 'invalid published manifest size');
      assert.equal(stat.mode & 0o7777, 0o600, 'invalid published manifest permissions');
      const encoded = readCheckedFile(path, 16384, admitted => {
        assert.ok(admitted.size > 0n, 'invalid published manifest size');
        assert.equal(admitted.mode & 0o7777n, 0o600n, 'invalid published manifest permissions');
      });
      assert.ok(encoded.length > 0 && encoded.length <= 16384, 'invalid published manifest size');
      assert.deepEqual(parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(encoded)), manifest, 'native manifest metadata differs');
    } else {
      let encoded;
      if (manifestWriter) {
        encoded = manifestWriter(destination);
        assert.ok(Buffer.isBuffer(encoded) && encoded.length > 0 && encoded.length <= 16384, 'invalid native manifest output');
        assert.deepEqual(parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(encoded)), manifest, 'native manifest metadata differs');
      } else {
        encoded = Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`);
      }
      writeFileSync(join(destination, 'manifest.json'), encoded, { flag: 'wx', mode: 0o644 });
    }
    verifyCompilerImage(destination);
    return manifest;
  } catch (error) {
    if (!owned && error?.ownedDirectory) owned = directoryIdentity(error.ownedDirectory);
    try {
      const current = owned ? lstatSync(destination, { bigint: true }) : null;
      if (current && current.isDirectory() && current.dev === owned.dev && current.ino === owned.ino) {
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
  const manifestBytes = readCheckedFile(join(destination, 'manifest.json'), 2 * 1024 * 1024);
  const manifest = parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(manifestBytes));
  assert.ok(manifest !== null && typeof manifest === 'object' && !Array.isArray(manifest), 'invalid image manifest object');
  assert.ok([1, 2, 3].includes(manifest.formatVersion), 'unsupported compiler image format');
  exactKeys(manifest, manifest.formatVersion === 1 ? manifestKeys
    : [...manifestKeys, 'commandEntrypoint', 'commands'], 'image manifest');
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
  for (const record of manifest.files) exactKeys(record, ['path', 'bytes', 'sha256'], 'image file record');
  assert.deepEqual(manifest.files.map(file => file.path).sort(), manifest.formatVersion === 1 ? legacyFiles : expectedFiles, 'unexpected/duplicate image paths');
  const files = new Map();
  let remainingBytes = 8 * 1024 * 1024 - manifestBytes.length;
  for (const record of manifest.files) {
    const stat = regular(join(destination, record.path));
    assert.ok(Number.isSafeInteger(record.bytes) && record.bytes > 0);
    assert.ok(record.bytes <= remainingBytes, 'compiler image snapshot byte limit exceeded');
    remainingBytes -= record.bytes;
    assert.match(record.sha256, /^[a-f0-9]{64}$/);
    assert.equal(stat.size, record.bytes, `image size differs: ${record.path}`);
    const bytes = readCheckedFile(join(destination, record.path), record.bytes, admitted => {
      assert.equal(admitted.size, BigInt(record.bytes), `image size differs: ${record.path}`);
      if (record.path === manifest.entrypoint || record.path === manifest.commandEntrypoint) {
        assert.ok(admitted.mode & 0o111n, 'native entrypoint is not executable');
      }
    });
    assert.equal(digest(bytes), record.sha256, `image digest differs: ${record.path}`);
    if (record.path !== 'bin/oox-native') new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    files.set(record.path, bytes);
  }
  const report = parseUniqueJson(new TextDecoder('utf-8', { fatal: true })
    .decode(files.get('share/bootstrap-verification.json')));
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
