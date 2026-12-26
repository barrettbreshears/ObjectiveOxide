import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
import { hashPackageBytes } from './native-pipeline-package-artifacts.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const manifest = read('oox.pkg');
const entries = [...manifest.matchAll(/^(?:application|example) "([^"]+)"$/gm)].map(m => m[1]).sort();

test('each declared application has one worklist row and a distinct task ID', () => {
  const doc = read('docs/native-applications.md');
  const rows = [...doc.matchAll(/^\| (A\d+) \| `([^`]+)` \|/gm)];
  assert.deepEqual(rows.map(m => m[2]), entries);
  assert.equal(new Set(rows.map(m => m[1])).size, rows.length);
  assert.ok(doc.includes(hashPackageBytes(manifest)), 'regenerate the worklist on manifest changes');
});

test('the application audit rejects a partial sweep before loading a local compiler', () => {
  const dir = mkdtempSync(join(tmpdir(), 'oox-partial-sweep-'));
  try {
    const inventory = { attempts: {}, attemptedEntryCount: 0 };
    const receipt = '0'.repeat(64);
    const file = join(dir, 'partial.json');
    writeFileSync(file, JSON.stringify({
      kind: 'native-local-entry-sweep', receiptSha256: receipt,
      inputSha256: { 'oox.pkg': hashPackageBytes(manifest) },
      repositorySweep: { inventory, inventorySha256: entryInventoryDigest(inventory) },
    }));
    const script = fileURLToPath(new URL('./native-application-audit.mjs', import.meta.url));
    const result = spawnSync(process.execPath, [script, '--local-build', dir, receipt, file, dir],
      { encoding: 'utf8' });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /sweep must cover the full application set/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
