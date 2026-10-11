import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export function platformEvidence(observed, expectedArchitecture = null) {
  const { platform, architecture, nodeVersion } = observed;
  assert.ok(['linux', 'darwin'].includes(platform), 'unsupported native platform');
  assert.ok(['x64', 'arm64'].includes(architecture), 'unsupported native architecture');
  assert.ok(typeof nodeVersion === 'string' && /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(nodeVersion), 'invalid Node version');
  assert.ok(Number(nodeVersion.split('.')[0]) >= 22, 'Node 22+ required');
  assert.ok(expectedArchitecture === null || ['x64', 'arm64'].includes(expectedArchitecture), 'invalid expected architecture');
  assert.ok(expectedArchitecture === null || expectedArchitecture === architecture, 'native architecture mismatch');
  return {
    formatVersion: 1, kind: 'native-platform-preflight', platform, architecture, nodeVersion,
    expectedArchitecture, hostedRunnerAccepted: false, productionAccepted: false,
  };
}

export function parseArguments(args) {
  if (args.length === 0) return null;
  assert.ok(args.length === 2 && args[0] === '--expect-arch' && ['x64', 'arm64'].includes(args[1]),
    'usage: native-platform-preflight.mjs [--expect-arch x64|arm64]');
  return args[1];
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const expected = parseArguments(process.argv.slice(2));
    const evidence = platformEvidence({ platform: process.platform, architecture: process.arch, nodeVersion: process.versions.node }, expected);
    process.stdout.write(`${JSON.stringify(evidence, null, 2)}\n`);
  } catch (error) {
    process.stderr.write(`${error.message}\n`);
    process.exitCode = 1;
  }
}
