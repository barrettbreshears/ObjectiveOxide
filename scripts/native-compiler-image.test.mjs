import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { imageSources, verifyCompilerImage, writeCompilerImage } from './native-compiler-image.mjs';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
// Synthetic payloads test image integrity only, never native execution acceptance.
function fixture() {
  const sources = new Map(imageSources.map(path => [path, Buffer.from(`fixture ${path}\n`)]));
  const artifact = Buffer.from('oox-bytecode 1\nfixture\n');
  const cSource = Buffer.from('fixture C\n');
  const report = {
    exactNativeRegeneration: true, exactNativeEntryRegeneration: true,
    exactNativeEntrySourceExecution: true, exactNestedImportExecution: true,
    rustLauncherInvoked: false, physicalResourceAcceptance: false,
    platform: process.platform, architecture: process.arch,
    environment: 'empty', workingDirectory: 'isolated', nativeBuildFlags: ['-std=c11', '-O2'],
    resources: Array.from({ length: 20 }, () => ({ exitCode: 0, signal: 0, timedOut: false })),
    entryCSha256: sha(cSource), entryArtifactBytes: artifact.length,
    entryArtifactSha256: sha(artifact),
    entrySourceSha256: sha(sources.get(imageSources[0])),
    compilerSourceSha256: sha(sources.get(imageSources[1])),
    backendSourceSha256: sha(sources.get(imageSources[2])),
    codecSourceSha256: sha(sources.get(imageSources[3])),
  };
  return { binary: Buffer.from('fixture binary\n'), cSource, artifact, sources, report };
}

function withImage(t, action) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-image-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const image = join(root, 'image');
  const payload = fixture();
  writeCompilerImage(image, payload);
  return action(image, root, payload);
}

function changeManifest(image, change) {
  const path = join(image, 'manifest.json');
  const manifest = JSON.parse(readFileSync(path));
  change(manifest);
  writeFileSync(path, JSON.stringify(manifest));
}

function rehash(image, path) {
  const bytes = readFileSync(join(image, path));
  changeManifest(image, manifest => Object.assign(manifest.files.find(file => file.path === path), {
    bytes: bytes.length, sha256: sha(bytes),
  }));
}

test('compiler image round trip preserves fixed payload and native modes', t => withImage(t, image => {
  const manifest = verifyCompilerImage(image);
  assert.equal(manifest.files.length, 9);
  assert.equal(manifest.commandEntrypoint, 'bin/oox');
  assert.equal(manifest.formatVersion, 3);
  assert.deepEqual(manifest.commands, ['bytecode', 'compile', 'lower', 'build', 'run', 'serve']);
  assert.deepEqual(manifest.modes, ['bytecode', 'lower', 'compile']);
  assert.equal(manifest.installedRustCommandReplaced, false);
}));

test('version two images remain verifiable without advertising serve', t => withImage(t, image => {
  changeManifest(image, manifest => {
    manifest.formatVersion = 2;
    manifest.commands = ['bytecode', 'compile', 'lower', 'build', 'run'];
  });
  assert.equal(verifyCompilerImage(image).formatVersion, 2);
  changeManifest(image, manifest => manifest.commands.push('serve'));
  assert.throws(() => verifyCompilerImage(image));
}));

test('legacy compiler-only image remains verifiable without claiming command support', t => withImage(t, image => {
  rmSync(join(image, 'bin/oox'));
  changeManifest(image, manifest => {
    manifest.formatVersion = 1;
    manifest.files = manifest.files.filter(file => file.path !== 'bin/oox');
    delete manifest.commandEntrypoint;
    delete manifest.commands;
  });
  assert.equal(verifyCompilerImage(image).formatVersion, 1);
}));

for (const path of ['bin/oox', 'bin/oox-native', 'share/native-entry.c', 'share/compiler.ooxbc',
  'share/bootstrap-verification.json', ...imageSources.map(path => `src/${path}`)]) {
  test(`compiler image rejects changed ${path}`, t => withImage(t, image => {
    writeFileSync(join(image, path), 'tampered');
    assert.throws(() => verifyCompilerImage(image), /image (size|digest) differs/);
  }));
}

test('rehashed source still must match bootstrap evidence', t => withImage(t, image => {
  const path = 'src/compiler/ooxc.oox';
  writeFileSync(join(image, path), 'tampered compiler');
  rehash(image, path);
  assert.throws(() => verifyCompilerImage(image), /source evidence differs/);
}));

test('rehashed same-size IR still must match bootstrap evidence', t => withImage(t, image => {
  const path = 'share/compiler.ooxbc';
  const bytes = readFileSync(join(image, path));
  bytes[bytes.length - 2] ^= 1;
  writeFileSync(join(image, path), bytes);
  rehash(image, path);
  assert.throws(() => verifyCompilerImage(image), /IR evidence differs/);
}));

for (const [name, mutate] of [
  ['failed regeneration', report => { report.exactNativeRegeneration = false; }],
  ['wrong architecture', report => { report.architecture = 'invalid'; }],
  ['failed stage', report => { report.resources[0].exitCode = 1; }],
  ['timed out stage', report => { report.resources[0].timedOut = true; }],
  ['missing stages', report => { report.resources.pop(); }],
]) {
  test(`compiler image rejects rehashed report with ${name}`, t => withImage(t, (image, root, payload) => {
    mutate(payload.report);
    writeFileSync(join(image, 'share/bootstrap-verification.json'), JSON.stringify(payload.report));
    rehash(image, 'share/bootstrap-verification.json');
    assert.throws(() => verifyCompilerImage(image));
  }));
}

for (const path of ['../../outside', '/tmp/outside', 'unknown', 'bin/oox-native']) {
  test(`compiler image rejects unexpected or duplicate path ${path}`, t => withImage(t, image => {
    changeManifest(image, manifest => { manifest.files[0].path = path; });
    assert.throws(() => verifyCompilerImage(image), /unexpected\/duplicate image paths/);
  }));
}

for (const path of ['bin', 'src/compiler', 'bin/oox-native', 'manifest.json']) {
  test(`compiler image rejects symlink at ${path}`, t => withImage(t, (image, root) => {
    const target = join(root, 'target');
    writeFileSync(target, 'untouched');
    rmSync(join(image, path), { recursive: true, force: true });
    symlinkSync(target, join(image, path));
    assert.throws(() => verifyCompilerImage(image), /not a regular/);
    assert.equal(readFileSync(target, 'utf8'), 'untouched');
  }));
}

test('compiler image rejects a symlink root and nonexecutable entrypoint', t => withImage(t, (image, root) => {
  const alias = join(root, 'alias');
  symlinkSync(image, alias);
  assert.throws(() => verifyCompilerImage(alias), /not a regular/);
  chmodSync(join(image, 'bin/oox-native'), 0o644);
  assert.throws(() => verifyCompilerImage(image), /not executable/);
}));

test('compiler image never replaces existing directories or dangling symlinks', t => withImage(t, (image, root, payload) => {
  assert.throws(() => writeCompilerImage(image, payload), /already exists/);
  verifyCompilerImage(image);
  const dangling = join(root, 'dangling');
  symlinkSync(join(root, 'absent'), dangling);
  assert.throws(() => writeCompilerImage(dangling, payload), /already exists/);
  const existing = join(root, 'existing');
  mkdirSync(existing);
  writeFileSync(join(existing, 'marker'), 'untouched');
  assert.throws(() => writeCompilerImage(existing, payload), /already exists/);
  assert.equal(readFileSync(join(existing, 'marker'), 'utf8'), 'untouched');
}));

test('invalid evidence or missing payload fails before creating an image', t => withImage(t, (image, root, payload) => {
  const destination = join(root, 'invalid');
  payload.report.exactNativeEntryRegeneration = false;
  assert.throws(() => writeCompilerImage(destination, payload));
  assert.equal(existsSync(destination), false);
  payload.report.exactNativeEntryRegeneration = true;
  payload.sources.delete(imageSources[0]);
  assert.throws(() => writeCompilerImage(destination, payload), /missing image payload/);
  assert.equal(existsSync(destination), false);
}));
