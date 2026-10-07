import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-public-http-api-probe.mjs <native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
const source = readFileSync(new URL('../fixtures/runtime-conformance-http-api.oox', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-public-http-api-'));
try {
  const input = join(scratch, 'public-http-api.oox');
  writeFileSync(input, source);
  const result = spawnSync(join(image, 'bin/oox'), ['compile', input], {
    cwd: scratch, env: {}, timeout: 240000, maxBuffer: 16 * 1024 * 1024,
  });
  const loweringPassed = !result.error && result.signal === null && result.status === 0
    && result.stderr.length === 0 && result.stdout.length > 0;
  console.log(JSON.stringify({
    image,
    fixtureSha256: createHash('sha256').update(source).digest('hex'),
    loweringPassed,
    executionVerified: false,
    productionListenerMigrated: false,
    exitStatus: result.status,
    signal: result.signal,
    error: result.error?.message ?? '',
    diagnostics: result.stderr.toString(),
  }, null, 2));
  // Successful lowering alone is not evidence of executable API parity.
  process.exitCode = loweringPassed ? 0 : 1;
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
