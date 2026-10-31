import assert from 'node:assert/strict';
import test from 'node:test';
import fs from 'node:fs';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { projectBootstrapCost, verifyCostInputs, verifyProfileDigests } from './native-bootstrap-cost.mjs';
import { imageSources, writeCompilerImage } from './native-compiler-image.mjs';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
// Synthetic image metadata exercises admission only, never native acceptance.
function costFixture(t) {
  const root = fs.mkdtempSync(join(tmpdir(), 'oxide-cost-input-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const image = join(root, 'image'), compiler = join(root, 'compiler.c'), backend = join(root, 'backend.c');
  const sources = new Map(imageSources.map(path => [path, Buffer.from(`fixture ${path}\n`)]));
  const cSource = Buffer.from('fixture C\n'), artifact = Buffer.from('oox-bytecode 1\nfixture\n');
  const report = {
    exactNativeRegeneration: true, exactNativeEntryRegeneration: true,
    exactNativeEntrySourceExecution: true, exactNestedImportExecution: true,
    rustLauncherInvoked: false, physicalResourceAcceptance: false,
    platform: process.platform, architecture: process.arch, environment: 'empty', workingDirectory: 'isolated',
    nativeBuildFlags: ['-std=c11', '-O2', ...(process.platform === 'linux' ? ['-B/usr/bin/'] : [])],
    resources: Array.from({ length: 20 }, () => ({ exitCode: 0, signal: 0, timedOut: false })),
    compilerCSha256: sha(cSource), driverCSha256: sha(cSource), entryCSha256: sha(cSource),
    entryArtifactBytes: artifact.length, entryArtifactSha256: sha(artifact),
    entrySourceSha256: sha(sources.get(imageSources[0])),
    compilerSourceSha256: sha(sources.get(imageSources[1])),
    backendSourceSha256: sha(sources.get(imageSources[2])),
    codecSourceSha256: sha(sources.get(imageSources[3])),
  };
  writeCompilerImage(image, { binary: Buffer.from('fixture binary\n'), cSource, artifact, sources, report });
  fs.writeFileSync(compiler, cSource); fs.writeFileSync(backend, cSource);
  return { image, compiler, backend, cSource };
}

test('cost preflight binds all C inputs to admitted image evidence and permits recovery', t => {
  const { image, compiler, backend, cSource } = costFixture(t);
  const expected = { paths: [compiler, backend, join(image, 'share/native-entry.c')], digests: Array(3).fill(sha(cSource)) };
  assert.deepEqual(verifyCostInputs(image, compiler, backend), expected);
  fs.writeFileSync(backend, 'different C');
  assert.throws(() => verifyCostInputs(image, compiler, backend), /diagnostic C differs/);
  fs.writeFileSync(backend, cSource);
  assert.deepEqual(verifyCostInputs(image, compiler, backend), expected);
});

for (const kind of ['empty', 'oversized', 'symlink', 'hardlink', 'set-id', 'fifo']) {
  test(`cost preflight refuses ${kind} external C input`, t => {
    const { image, compiler, backend, cSource } = costFixture(t);
    fs.unlinkSync(backend);
    if (kind === 'empty') fs.writeFileSync(backend, '');
    if (kind === 'oversized') { fs.writeFileSync(backend, 'x'); fs.truncateSync(backend, 16 * 1024 * 1024 + 1); }
    if (kind === 'symlink') fs.symlinkSync(compiler, backend);
    if (kind === 'hardlink') fs.linkSync(compiler, backend);
    if (kind === 'set-id') { fs.writeFileSync(backend, cSource); fs.chmodSync(backend, 0o4600); }
    if (kind === 'fifo') {
      const result = spawnSync('/usr/bin/mkfifo', [backend], { timeout: 5000 });
      assert.ifError(result.error); assert.equal(result.status, 0);
    }
    assert.throws(() => verifyCostInputs(image, compiler, backend), /invalid evidence file|invalid diagnostic C source size/);
  });
}

for (const replacement of ['same-size digest change', 'oversized', 'fifo']) {
  test(`cost preflight refuses ${replacement} report replacement after image capture`, t => {
    const { image, compiler, backend } = costFixture(t);
    const path = join(image, 'share/bootstrap-verification.json'), original = fs.readFileSync(path);
    const open = fs.openSync, close = fs.closeSync;
    let descriptor, changed = false;
    fs.openSync = function(input, ...args) {
      const fd = open.call(this, input, ...args);
      if (input === path && !changed) descriptor = fd;
      return fd;
    };
    fs.closeSync = function(fd) {
      const result = close.call(this, fd);
      if (fd === descriptor && !changed) {
        changed = true;
        if (replacement === 'same-size digest change') {
          fs.writeFileSync(path, original.toString().replace(sha(Buffer.from('fixture C\n')), 'a'.repeat(64)));
        } else if (replacement === 'oversized') fs.truncateSync(path, original.length + 1);
        else {
          fs.unlinkSync(path);
          const made = spawnSync('/usr/bin/mkfifo', [path], { timeout: 5000 });
          assert.ifError(made.error); assert.equal(made.status, 0);
        }
      }
      return result;
    };
    try {
      assert.throws(() => verifyCostInputs(image, compiler, backend),
        /diagnostic report differs from image evidence|invalid evidence file/);
      assert.equal(changed, true);
    } finally {
      fs.openSync = open; fs.closeSync = close;
      fs.unlinkSync(path); fs.writeFileSync(path, original);
    }
    assert.equal(verifyCostInputs(image, compiler, backend).digests.length, 3);
  });
}

const fixture = () => ({ diagnosticOnly: true, nativeBootstrapAccepted: false, success: true,
  builds: [40, 10, 30].map(seconds => ({ success: true, elapsedNanoseconds: seconds * 1e9 })) });

test('cost evidence binds actual profiler snapshots and permits partial failed diagnostics', () => {
  const digests = ['a', 'b', 'c'].map(char => char.repeat(64));
  verifyProfileDigests({ builds: digests.map(sourceSha256 => ({ sourceSha256 })) }, digests);
  verifyProfileDigests({ builds: [{ sourceSha256: digests[0] }] }, digests);
  assert.throws(() => verifyProfileDigests({ builds: [{ sourceSha256: digests[1] }] }, digests), /snapshot differs/);
  assert.throws(() => verifyProfileDigests({ builds: [] }, digests.slice(1)), /three image/);
  assert.throws(() => verifyProfileDigests({ builds: [] }, ['A'.repeat(64), ...digests.slice(1)]), /invalid image/);
  assert.throws(() => verifyProfileDigests({ builds: Array(4).fill({}) }, digests), /inventory/);
});

test('cost projection counts all six loop builds and two image-backed seed builds', () => {
  const report = projectBootstrapCost(fixture());
  assert.equal(report.referenceSeededCCompilationNanoseconds, 160e9);
  assert.equal(report.imageBackedCCompilationNanoseconds, 210e9);
  assert.deepEqual(report.referenceSeededBuildCounts, [2, 2, 2]);
  assert.deepEqual(report.imageBackedBuildCounts, [3, 3, 2]);
  assert.equal(report.executionDeadlineMilliseconds, 180000);
  assert.equal(report.nativeBootstrapAccepted, false);
  assert.equal(report.repeatedBuildsMeasured, false);
  assert.ok(report.excludedCosts.includes('publication'));
});

for (const [name, edit] of [
  ['non-diagnostic', profile => { profile.diagnosticOnly = false; }],
  ['acceptance claim', profile => { profile.nativeBootstrapAccepted = true; }],
  ['failed profile', profile => { profile.success = false; }],
  ['missing build', profile => { profile.builds.pop(); }],
  ['extra build', profile => { profile.builds.push(profile.builds[0]); }],
  ['failed build', profile => { profile.builds[1].success = false; }],
  ['negative duration', profile => { profile.builds[0].elapsedNanoseconds = -1; }],
  ['fractional duration', profile => { profile.builds[0].elapsedNanoseconds = 0.5; }],
  ['string duration', profile => { profile.builds[0].elapsedNanoseconds = '1'; }],
  ['unsafe duration', profile => { profile.builds[0].elapsedNanoseconds = Number.MAX_SAFE_INTEGER + 1; }],
  ['aggregate overflow', profile => { profile.builds[0].elapsedNanoseconds = Number.MAX_SAFE_INTEGER; }],
]) {
  test(`cost projection refuses ${name}`, () => {
    const profile = fixture(); edit(profile);
    assert.throws(() => projectBootstrapCost(profile));
  });
}
