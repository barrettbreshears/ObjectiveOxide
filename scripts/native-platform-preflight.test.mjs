import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { platformEvidence, parseArguments } from './native-platform-preflight.mjs';

const observed = { platform: 'linux', architecture: 'arm64', nodeVersion: '22.23.3' };
for (const platform of ['linux', 'darwin']) {
  for (const architecture of ['arm64', 'x64']) {
    test(`preflight supports ${platform}/${architecture} without accepting production`, () => {
      const result = platformEvidence({ ...observed, platform, architecture }, architecture);
      assert.equal(result.platform, platform);
      assert.equal(result.architecture, architecture);
      assert.equal(result.expectedArchitecture, architecture);
      assert.equal(result.hostedRunnerAccepted, false);
      assert.equal(result.productionAccepted, false);
    });
  }
}
test('preflight rejects unsupported and malformed observations', () => {
  for (const platform of ['win32', '', null]) assert.throws(() => platformEvidence({ ...observed, platform }));
  for (const architecture of ['ia32', 'aarch64', '', null]) assert.throws(() => platformEvidence({ ...observed, architecture }));
  for (const nodeVersion of ['21.9.0', '22', '22.0.0-beta.1', '022.0.0', '22.0.0\n', null, 22]) {
    assert.throws(() => platformEvidence({ ...observed, nodeVersion }));
  }
  for (const expected of ['aarch64', '', false]) assert.throws(() => platformEvidence(observed, expected));
  assert.throws(() => platformEvidence(observed, 'x64'), /mismatch/);
  assert.equal(platformEvidence(observed).expectedArchitecture, null);
});
test('preflight accepts only its documented CLI arguments', () => {
  assert.equal(parseArguments([]), null);
  assert.equal(parseArguments(['--expect-arch', 'x64']), 'x64');
  assert.equal(parseArguments(['--expect-arch', 'arm64']), 'arm64');
  for (const args of [['x64'], ['--expect-arch'], ['--expect-arch', 'aarch64'], ['--arch', 'x64'], ['--expect-arch', 'x64', 'extra']]) {
    assert.throws(() => parseArguments(args), /usage:/);
  }
});
function invoke(args, env = process.env) {
  const result = spawnSync(process.execPath, [new URL('./native-platform-preflight.mjs', import.meta.url).pathname, ...args], { env, encoding: 'utf8', timeout: 3000 });
  assert.ifError(result.error);
  return result;
}
test('CLI records the actual runtime, ignoring environment architecture claims', () => {
  const result = invoke(['--expect-arch', process.arch], { ...process.env, npm_config_arch: 'spoofed', OO_ARCH: 'spoofed' });
  assert.equal(result.status, 0, result.stderr);
  const evidence = JSON.parse(result.stdout);
  assert.equal(evidence.architecture, process.arch);
  assert.equal(evidence.platform, process.platform);
  assert.equal(evidence.nodeVersion, process.versions.node);
});
test('CLI refusal emits no successful evidence', () => {
  for (const args of [['--expect-arch', process.arch === 'arm64' ? 'x64' : 'arm64'], ['--expect-arch'], ['--expect-arch', 'bad'], ['--other']]) {
    const result = invoke(args);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.notEqual(result.stderr, '');
  }
});
