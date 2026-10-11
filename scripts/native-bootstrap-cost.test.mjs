import assert from 'node:assert/strict';
import test from 'node:test';
import { projectBootstrapCost, verifyProfileDigests } from './native-bootstrap-cost.mjs';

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
