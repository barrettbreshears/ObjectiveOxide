import assert from 'node:assert/strict';
import { realpathSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { entryInventoryDigest, validateSourcePaths } from './native-package-entry-results.mjs';
import { readCheckedFile } from './checked-file-read.mjs';
import { parseUniqueJson } from './unique-json.mjs';

const sorted = values => [...values].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
function object(value) {
  assert.ok(value && Object.getPrototypeOf(value) === Object.prototype, 'expected JSON object');
  return value;
}
function keys(value, expected) {
  assert.deepEqual(sorted(Object.keys(object(value))), sorted(expected), 'unexpected evidence keys');
}
function path(value) {
  validateSourcePaths([value], 'entry root');
}
function digest(value) {
  assert.equal(typeof value, 'string');
  assert.match(value, /^[0-9a-f]{64}$/);
}

// This verifies report consistency, not the captured sources or authenticated provenance.
export function summarizeSweep(sweep) {
  keys(sweep, ['inventory', 'inventorySha256', 'optimizedOnly', 'perEntryTimeoutMs',
    'completeEntryCoverage', 'entryCompilerChecksExecuted', 'entryTypecheckExecuted',
    'packageTypecheckExecuted', 'defaultRustHostRemoved', 'productionAccepted']);
  const inventory = object(sweep.inventory);
  keys(inventory, ['kind', 'formatVersion', 'entryGraphInventorySha256', 'bindingInventorySha256',
    'attemptedEntryCount', 'attempts', 'counts', 'pendingEntries']);
  assert.equal(inventory.kind, 'native-package-entry-sweep-inventory');
  assert.equal(inventory.formatVersion, 1);
  for (const hash of [sweep.inventorySha256, inventory.entryGraphInventorySha256, inventory.bindingInventorySha256]) digest(hash);
  assert.equal(sweep.inventorySha256, entryInventoryDigest(inventory), 'sweep digest differs');
  assert.equal(sweep.optimizedOnly, true);
  assert.equal(sweep.perEntryTimeoutMs, 20000);
  for (const flag of ['entryTypecheckExecuted', 'packageTypecheckExecuted', 'defaultRustHostRemoved', 'productionAccepted']) {
    assert.equal(sweep[flag], false, `overclaimed ${flag}`);
  }
  const attempts = object(inventory.attempts);
  const roots = sorted(Object.keys(attempts));
  assert.ok(roots.length <= 255, 'too many entry roots');
  assert.equal(inventory.attemptedEntryCount, roots.length);
  const counts = {}, accepted = [], pending = [], blockers = {};
  for (const root of roots) {
    path(root);
    const attempt = object(attempts[root]);
    assert.equal(attempt.entry, root, 'entry key differs');
    assert.ok(['accepted', 'compiler-rejected', 'process-failed', 'timeout', 'invalid-output', 'evidence-rejected'].includes(attempt.status), 'unknown attempt status');
    counts[attempt.status] = (counts[attempt.status] ?? 0) + 1;
    if (attempt.status === 'accepted') {
      keys(attempt, ['entry', 'status', 'inventorySha256']);
      digest(attempt.inventorySha256);
      accepted.push(root);
    } else {
      // Evidence rejection can retain the parsed report's digest without admitting it.
      keys(attempt, attempt.status === 'evidence-rejected'
        ? ['entry', 'status', 'diagnostic', 'inventorySha256'] : ['entry', 'status', 'diagnostic']);
      if (attempt.status === 'evidence-rejected') digest(attempt.inventorySha256);
      assert.equal(typeof attempt.diagnostic, 'string');
      assert.ok(attempt.diagnostic.length > 0 && attempt.diagnostic.length <= 2048, 'invalid diagnostic');
      pending.push(root);
      const category = attempt.status === 'process-failed'
        && attempt.diagnostic.trim() === 'native-error: instruction budget exceeded'
        ? 'instruction-budget' : attempt.status;
      (blockers[category] ??= []).push(root);
    }
  }
  assert.deepEqual(inventory.counts, counts, 'attempt counts differ');
  assert.deepEqual(inventory.pendingEntries, pending, 'pending roots differ');
  assert.equal(sweep.completeEntryCoverage, pending.length === 0);
  assert.equal(sweep.entryCompilerChecksExecuted, roots.length > 0 && pending.length === 0);
  return {inventorySha256: sweep.inventorySha256, roots, accepted, pending, blockers,
    optimizedOnly: true, authenticatedProvenance: false, productionAccepted: false};
}

export function compareSweeps(before, after) {
  const previous = summarizeSweep(before), current = summarizeSweep(after);
  assert.deepEqual(current.roots, previous.roots, 'entry root membership changed; establish a new comparison baseline');
  const old = new Set(previous.accepted), next = new Set(current.accepted);
  const gained = current.accepted.filter(root => !old.has(root));
  const lost = previous.accepted.filter(root => !next.has(root));
  const changedPending = current.pending.filter(root => !old.has(root)
    && (before.inventory.attempts[root].status !== after.inventory.attempts[root].status
      || before.inventory.attempts[root].diagnostic !== after.inventory.attempts[root].diagnostic));
  return {kind: 'native-package-entry-sweep-progress', formatVersion: 1,
    beforeInventorySha256: previous.inventorySha256, afterInventorySha256: current.inventorySha256,
    entryCount: current.roots.length, acceptedCount: current.accepted.length,
    pendingCount: current.pending.length, gained, lost, changedPending, blockers: current.blockers,
    noAcceptanceRegression: lost.length === 0, completeEntryCoverage: current.pending.length === 0,
    optimizedOnly: true, authenticatedProvenance: false, productionAccepted: false};
}

export function readSweep(file) {
  const bytes = readCheckedFile(file, 2 * 1024 * 1024);
  const text = bytes.toString('utf8');
  assert.ok(Buffer.from(text).equals(bytes), 'invalid UTF-8 sweep report');
  const sweep = parseUniqueJson(text).repositorySweep;
  summarizeSweep(sweep);
  return sweep;
}
if (process.argv[1] && pathToFileURL(realpathSync(resolve(process.argv[1]))).href === import.meta.url) {
  assert.equal(process.argv.length, 4, 'usage: native-package-sweep-progress.mjs <before-smoke.json> <after-smoke.json>');
  const report = compareSweeps(readSweep(process.argv[2]), readSweep(process.argv[3]));
  console.log(JSON.stringify(report));
  if (!report.noAcceptanceRegression) process.exitCode = 1;
}
