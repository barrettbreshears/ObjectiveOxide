import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { profileNativeBuilds } from './native-build-profile.mjs';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { readCheckedFile } from './checked-file-read.mjs';
import { parseUniqueJson } from './unique-json.mjs';

// Diagnostic projections for the current fixed bootstrap schedule, not acceptance.
export function projectBootstrapCost(profile) {
  assert.equal(profile.diagnosticOnly, true);
  assert.equal(profile.nativeBootstrapAccepted, false);
  assert.equal(profile.success, true, 'all three diagnostic builds must succeed');
  assert.equal(profile.builds.length, 3, 'expected compiler, backend and entry builds');
  const durations = profile.builds.map(row => {
    assert.equal(row.success, true);
    assert.ok(Number.isSafeInteger(row.elapsedNanoseconds) && row.elapsedNanoseconds >= 0,
      'invalid diagnostic duration');
    return BigInt(row.elapsedNanoseconds);
  });
  const weighted = counts => {
    const result = durations.reduce((sum, duration, index) => sum + duration * BigInt(counts[index]), 0n);
    assert.ok(result <= BigInt(Number.MAX_SAFE_INTEGER), 'projected duration overflow');
    return Number(result);
  };
  return { diagnosticOnly: true, nativeBootstrapAccepted: false,
    compilerBackendEntryOrder: true,
    referenceSeededBuildCounts: [2, 2, 2], imageBackedBuildCounts: [3, 3, 2],
    referenceSeededCCompilationNanoseconds: weighted([2, 2, 2]),
    imageBackedCCompilationNanoseconds: weighted([3, 3, 2]),
    excludedCosts: ['source execution', 'lowering', 'publication', 'admission', 'report construction'],
    repeatedBuildsMeasured: false, executionDeadlineMilliseconds: 180000,
    profile };
}

export function verifyCostInputs(image, compilerC, backendC) {
  const manifest = verifyCompilerImage(image);
  const record = manifest.files.find(file => file.path === 'share/bootstrap-verification.json');
  const bytes = readCheckedFile(join(image, record.path), record.bytes);
  assert.equal(bytes.length, record.bytes, 'diagnostic report size differs from image evidence');
  assert.equal(createHash('sha256').update(bytes).digest('hex'), record.sha256,
    'diagnostic report differs from image evidence');
  const report = parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  const paths = [compilerC, backendC, join(image, 'share/native-entry.c')];
  const digests = ['compilerCSha256', 'driverCSha256', 'entryCSha256'].map(field => report[field]);
  for (const digest of digests) assert.match(digest, /^[a-f0-9]{64}$/, 'invalid image C digest');
  for (const [index, field] of ['compilerCSha256', 'driverCSha256', 'entryCSha256'].entries()) {
    const source = readCheckedFile(paths[index], 16 * 1024 * 1024, stat => {
      assert.ok(stat.size > 0n, 'invalid diagnostic C source size');
    });
    assert.equal(createHash('sha256').update(source).digest('hex'), report[field],
      `diagnostic C differs from image evidence: ${field}`);
  }
  return { paths, digests };
}

export function verifyProfileDigests(profile, digests) {
  assert.equal(digests.length, 3, 'expected three image C digests');
  for (const digest of digests) assert.match(digest, /^[a-f0-9]{64}$/, 'invalid image C digest');
  assert.ok(Array.isArray(profile.builds) && profile.builds.length <= 3, 'invalid diagnostic build inventory');
  for (const [index, row] of profile.builds.entries()) {
    assert.equal(row.sourceSha256, digests[index], 'profiled C snapshot differs from image evidence');
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.equal(process.argv.length, 5, 'usage: native-bootstrap-cost.mjs <image> <compiler.c> <backend.c>');
  const { paths, digests } = verifyCostInputs(resolve(process.argv[2]), resolve(process.argv[3]), resolve(process.argv[4]));
  const profile = profileNativeBuilds(paths, { toolResolution: process.platform === 'linux'
    ? 'linux-system-prefix' : 'default' });
  verifyProfileDigests(profile, digests);
  if (profile.success) console.log(JSON.stringify(projectBootstrapCost(profile), null, 2));
  else { console.log(JSON.stringify({ diagnosticOnly: true, nativeBootstrapAccepted: false, profile }, null, 2)); process.exitCode = 1; }
}
