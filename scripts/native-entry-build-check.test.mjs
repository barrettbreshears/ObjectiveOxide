import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { imageSources, writeCompilerImage } from './native-compiler-image.mjs';
import { checkEntryBuilds } from './native-entry-build-check.mjs';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-entry-check-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const image = join(root, 'image');
  const cSource = Buffer.from('fixture C\n'), artifact = Buffer.from('oox-bytecode 1\nfixture bytecode');
  const sources = new Map(imageSources.map(path => [path, Buffer.from(`fixture ${path}`)]));
  const report = {
    exactNativeRegeneration: true, exactNativeEntryRegeneration: true,
    exactNativeEntrySourceExecution: true, exactNestedImportExecution: true,
    rustLauncherInvoked: false, physicalResourceAcceptance: false,
    platform: process.platform, architecture: process.arch, environment: 'empty', workingDirectory: 'isolated',
    nativeBuildFlags: ['-std=c11', '-O2', ...(process.platform === 'linux' ? ['-B/usr/bin/'] : [])],
    resources: Array.from({ length: 20 }, () => ({ exitCode: 0, signal: 0, timedOut: false })),
    entryCSha256: sha(cSource), entryArtifactBytes: artifact.length, entryArtifactSha256: sha(artifact),
    entrySourceSha256: sha(sources.get(imageSources[0])), compilerSourceSha256: sha(sources.get(imageSources[1])),
    backendSourceSha256: sha(sources.get(imageSources[2])), codecSourceSha256: sha(sources.get(imageSources[3])),
  };
  writeCompilerImage(image, { binary: Buffer.from('fixture binary'), cSource, artifact, sources, report });
  return { image, cSource, artifact };
}

test('entry comparison uses verified snapshots, exact workloads and both optimizations', t => {
  const { image, cSource, artifact } = fixture(t);
  let scratch, calls = 0;
  const report = checkEntryBuilds(image, { profile(paths, options) {
    scratch = dirname(paths[0]);
    assert.deepEqual(readFileSync(paths[0]), cSource);
    assert.equal(options.optimization, calls++ === 0 ? 'O2' : 'O1');
    assert.deepEqual(options.checks.map(row => row.name), ['self-bytecode', 'self-lower', 'unsupported-mode']);
    assert.deepEqual(options.checks[0].expectedStdout, Buffer.concat([artifact, Buffer.from('\n')]));
    assert.deepEqual(options.checks[1].expectedStdout, cSource);
    assert.ok(options.checks[0].args.includes('oox-native.oox'));
    assert.equal(options.checks[2].args[3], '--source');
    assert.equal(options.checks[2].args[4], 'oox-native.oox');
    writeFileSync(join(image, 'share/native-entry.c'), 'changed after snapshot');
    return { success: true };
  } });
  assert.equal(calls, 2);
  assert.equal(report.success, true);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(report.productionAccepted, false);
  assert.equal(existsSync(scratch), false);
});

test('entry comparison stops after failed O2 checks and cleans snapshots', t => {
  const { image } = fixture(t);
  let scratch, calls = 0;
  const report = checkEntryBuilds(image, { profile(paths) {
    scratch = dirname(paths[0]); calls++; return { success: false };
  } });
  assert.equal(calls, 1);
  assert.equal(report.success, false);
  assert.equal(existsSync(scratch), false);
});

test('entry comparison cleans snapshots when execution throws', t => {
  const { image } = fixture(t);
  let scratch;
  assert.throws(() => checkEntryBuilds(image, { profile(paths) {
    scratch = dirname(paths[0]); throw new Error('execution failed');
  } }), /execution failed/);
  assert.equal(existsSync(scratch), false);
});

test('entry comparison refuses changed image before building', t => {
  const { image } = fixture(t);
  writeFileSync(join(image, 'share/native-entry.c'), 'tampered');
  assert.throws(() => checkEntryBuilds(image, { profile() { assert.fail('must not build'); } }));
});

test('sanitized entry diagnostic runs only the fixed O1 profile and cleans snapshots', t => {
  const { image } = fixture(t);
  let calls = 0, scratch;
  const report = checkEntryBuilds(image, { sanitized: true, profile(paths, options) {
    calls++; scratch = dirname(paths[0]);
    assert.equal(options.sanitized, true);
    assert.equal(options.optimization, 'O1');
    assert.equal(options.checks.length, 3);
    return { success: true };
  } });
  assert.equal(calls, 1);
  assert.equal(report.success, true);
  assert.equal(report.productionAccepted, false);
  assert.equal(existsSync(scratch), false);
});

test('entry diagnostic refuses malformed sanitizer configuration before image access', () => {
  for (const sanitized of [null, 'true', 1]) {
    assert.throws(() => checkEntryBuilds('/nonexistent', { sanitized }), /invalid entry sanitizer option/);
  }
});

test('entry diagnostic CLI refuses missing, duplicate and unknown sanitizer options', () => {
  const script = fileURLToPath(new URL('./native-entry-build-check.mjs', import.meta.url));
  for (const args of [[], ['--sanitized'], ['--unknown'], ['--sanitized', '--sanitized'],
    ['--sanitized', '--unknown'], ['--sanitized', '--sanitized', '/nonexistent'],
    ['/nonexistent', '--sanitized']]) {
    const result = spawnSync(process.execPath, [script, ...args], { encoding: 'utf8', timeout: 10000 });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.ok(result.stderr.includes('usage:'), result.stderr);
  }
});
