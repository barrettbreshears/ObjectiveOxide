import assert from 'node:assert/strict';
import { test } from 'node:test';
import fs from 'node:fs';
import { mkdtempSync, writeFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
import { summarizeSweep, compareSweeps, readSweep } from './native-package-sweep-progress.mjs';

const hash = 'a'.repeat(64);
function sweep(statuses = { 'a.oox': 'accepted', 'b.oox': 'process-failed', 'c.oox': 'compiler-rejected' }) {
  const attempts = {}, counts = {}, pendingEntries = [];
  for (const entry of Object.keys(statuses).sort()) {
    const status = statuses[entry];
    attempts[entry] = status === 'accepted' ? { entry, status, inventorySha256: hash }
      : { entry, status, diagnostic: status === 'process-failed' ? 'native-error: instruction budget exceeded\n' : 'unsupported call' };
    if (status === 'evidence-rejected') attempts[entry].inventorySha256 = hash;
    counts[status] = (counts[status] ?? 0) + 1;
    if (status !== 'accepted') pendingEntries.push(entry);
  }
  const inventory = { kind: 'native-package-entry-sweep-inventory', formatVersion: 1,
    entryGraphInventorySha256: hash, bindingInventorySha256: hash,
    attemptedEntryCount: Object.keys(attempts).length, attempts, counts, pendingEntries };
  return { inventory, inventorySha256: entryInventoryDigest(inventory), optimizedOnly: true,
    perEntryTimeoutMs: 20000, completeEntryCoverage: pendingEntries.length === 0,
    entryCompilerChecksExecuted: Object.keys(attempts).length > 0 && pendingEntries.length === 0,
    entryTypecheckExecuted: false, packageTypecheckExecuted: false, defaultRustHostRemoved: false, productionAccepted: false };
}
function seal(value) { value.inventorySha256 = entryInventoryDigest(value.inventory); return value; }
for (const path of ['bad\ud800.oox', 'bad\udfff.oox', 'dir\ud800/a.oox', 'dir\udfff/a.oox', 'paired\ud83d\ude00\ud800.oox']) {
  test(`rejects digest-consistent ill-formed sweep root ${JSON.stringify(path)}`, () => {
    assert.throws(() => summarizeSweep(sweep({ [path]: 'accepted' })), /unsafe logical source path/);
  });
}
test('summarizes exact pending blockers without claiming production readiness', () => {
  const summary = summarizeSweep(sweep());
  assert.deepEqual(summary.accepted, ['a.oox']);
  assert.deepEqual(summary.blockers, { 'instruction-budget': ['b.oox'], 'compiler-rejected': ['c.oox'] });
  assert.equal(summary.authenticatedProvenance, false);
  assert.equal(summary.productionAccepted, false);
});
test('tracks gains and losses separately so a net gain cannot hide a regression', () => {
  const report = compareSweeps(sweep(), sweep({ 'a.oox': 'timeout', 'b.oox': 'accepted', 'c.oox': 'accepted' }));
  assert.deepEqual(report.gained, ['b.oox', 'c.oox']);
  assert.deepEqual(report.lost, ['a.oox']);
  assert.equal(report.acceptedCount, 2);
  assert.equal(report.noAcceptanceRegression, false);
});
test('reports changed failures without treating them as accepted gains', () => {
  const report = compareSweeps(sweep(), sweep({ 'a.oox': 'accepted', 'b.oox': 'timeout', 'c.oox': 'invalid-output' }));
  assert.deepEqual(report.changedPending, ['b.oox', 'c.oox']);
  assert.deepEqual(report.gained, []);
  assert.equal(report.noAcceptanceRegression, true);
});
test('unchanged reports have no progress or regression', () => {
  const report = compareSweeps(sweep(), sweep());
  assert.deepEqual([report.gained, report.lost, report.changedPending], [[], [], []]);
});
test('complete and empty optimized sweeps still cannot claim production readiness', () => {
  for (const statuses of [{ 'a.oox': 'accepted' }, {}]) {
    const report = compareSweeps(sweep(statuses), sweep(statuses));
    assert.equal(report.completeEntryCoverage, true);
    assert.equal(report.productionAccepted, false);
    assert.equal(report.authenticatedProvenance, false);
  }
});
test('does not conflate crashes or other resource errors with instruction budgets', () => {
  for (const diagnostic of ['SIGABRT', 'native-error: arena budget exceeded', 'instruction budget exceeded somewhere']) {
    const value = sweep();
    value.inventory.attempts['b.oox'].diagnostic = diagnostic;
    assert.deepEqual(summarizeSweep(seal(value)).blockers['process-failed'], ['b.oox']);
  }
});
test('preserves evidence rejection and its retained inventory digest', () => {
  assert.deepEqual(summarizeSweep(sweep({ 'a.oox': 'evidence-rejected' })).blockers, { 'evidence-rejected': ['a.oox'] });
});
for (const [name, mutate] of [
  ['wrong digest', r => { r.inventorySha256 = 'b'.repeat(64); }],
  ['wrong counts', r => { r.inventory.counts.accepted = 3; seal(r); }],
  ['missing pending root', r => { r.inventory.pendingEntries.pop(); seal(r); }],
  ['unsorted pending roots', r => { r.inventory.pendingEntries.reverse(); seal(r); }],
  ['wrong entry key', r => { r.inventory.attempts['a.oox'].entry = 'other.oox'; seal(r); }],
  ['unknown status', r => { r.inventory.attempts['b.oox'].status = 'ready'; seal(r); }],
  ['wrong attempt count', r => { r.inventory.attemptedEntryCount++; seal(r); }],
  ['unexpected attempt field', r => { r.inventory.attempts['a.oox'].productionAccepted = true; seal(r); }],
  ['malformed accepted digest', r => { r.inventory.attempts['a.oox'].inventorySha256 = 'bad'; seal(r); }],
  ['unsafe root', r => { r.inventory.attempts['../bad.oox'] = r.inventory.attempts['a.oox']; seal(r); }],
  ['oversized diagnostic', r => { r.inventory.attempts['b.oox'].diagnostic = 'x'.repeat(2049); seal(r); }],
  ['empty diagnostic', r => { r.inventory.attempts['b.oox'].diagnostic = ''; seal(r); }],
  ['false complete claim', r => { r.completeEntryCoverage = true; }],
  ['false compiler-check claim', r => { r.entryCompilerChecksExecuted = true; }],
  ['sanitizer claim', r => { r.optimizedOnly = false; }],
  ['different timeout', r => { r.perEntryTimeoutMs++; }],
  ['production claim', r => { r.productionAccepted = true; }],
  ['typecheck claim', r => { r.entryTypecheckExecuted = true; }],
  ['Rust-removal claim', r => { r.defaultRustHostRemoved = true; }],
]) test(`rejects ${name}`, () => { const value = sweep(); mutate(value); assert.throws(() => summarizeSweep(value)); });
test('requires the same declared roots even if acceptance totals match', () => {
  assert.throws(() => compareSweeps(sweep({ 'a.oox': 'accepted' }), sweep({ 'b.oox': 'accepted' })), /membership changed/);
});
test('baseline reader verifies scope and digest before returning captured evidence', () => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-reader-'));
  const path = join(directory, 'baseline.json');
  try {
    const value = sweep();
    writeFileSync(path, JSON.stringify({ repositorySweep: value }));
    assert.deepEqual(readSweep(path), value);
    value.inventorySha256 = 'b'.repeat(64);
    writeFileSync(path, JSON.stringify({ repositorySweep: value }));
    assert.throws(() => readSweep(path), /digest differs/);
    writeFileSync(path, JSON.stringify({ repositorySweep: null }));
    assert.throws(() => readSweep(path), /expected JSON object/);
    writeFileSync(path, Buffer.from([0xff]));
    assert.throws(() => readSweep(path), /invalid UTF-8/);
    writeFileSync(path, ' '.repeat(2 * 1024 * 1024 + 1));
    assert.throws(() => readSweep(path), /invalid evidence file/);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
test('baseline reader and smoke preflight refuse shadowed keys without rewriting and recover', t => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-duplicate-json-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const path = join(directory, 'baseline.json'), value = sweep();
  const clean = JSON.stringify({ repositorySweep: value });
  const smoke = fileURLToPath(new URL('./native-package-entries-smoke.mjs', import.meta.url));
  for (const text of [
    `{"repositorySweep":null,"repositorySweep":${JSON.stringify(value)}}`,
    clean.replace('"productionAccepted":false', '"productionAccepted":true,"productionAccepted":false'),
    clean.replace('"productionAccepted":false', '"production\\u0041ccepted":true,"productionAccepted":false'),
  ]) {
    assert.deepEqual(JSON.parse(text).repositorySweep, value);
    writeFileSync(path, text);
    assert.throws(() => readSweep(path), /duplicate JSON object key/);
    const result = spawnSync(process.execPath, [smoke, '/absent-native-image', '--repository-sweep', '--baseline', path],
      { encoding: 'utf8', timeout: 5000, maxBuffer: 2 * 1024 * 1024 });
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /duplicate JSON object key/);
    assert.doesNotMatch(result.stderr, /ENOENT/);
    assert.equal(fs.readFileSync(path, 'utf8'), text);
  }
  writeFileSync(path, clean);
  assert.deepEqual(readSweep(path), value);
});
test('baseline reader accepts exact capture ceiling without changing validated content', t => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-ceiling-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const path = join(directory, 'baseline.json'), value = sweep();
  const json = JSON.stringify({ repositorySweep: value });
  writeFileSync(path, json + ' '.repeat(2 * 1024 * 1024 - Buffer.byteLength(json)));
  assert.deepEqual(readSweep(path), value);
});
test('oversized sparse baseline is rejected before opening or reading content', t => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-sparse-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const path = join(directory, 'baseline.json');
  writeFileSync(path, '{}'); fs.truncateSync(path, 1024 * 1024 * 1024);
  t.mock.method(fs, 'openSync', () => assert.fail('oversized baseline opened'));
  t.mock.method(fs, 'readSync', () => assert.fail('oversized baseline read'));
  assert.throws(() => readSweep(path), /invalid evidence file/);
});
for (const kind of ['directory', 'symlink', 'hardlink', 'setuid']) {
  test(`baseline reader refuses ${kind} evidence before opening`, t => {
    const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-file-kind-'));
    t.after(() => rmSync(directory, { recursive: true, force: true }));
    const path = join(directory, 'baseline.json');
    if (kind === 'directory') fs.mkdirSync(path);
    else {
      writeFileSync(path, JSON.stringify({ repositorySweep: sweep() }));
      if (kind === 'symlink') { fs.renameSync(path, `${path}.real`); symlinkSync(`${path}.real`, path); }
      if (kind === 'hardlink') fs.linkSync(path, `${path}.link`);
      if (kind === 'setuid') {
        const stat = fs.lstatSync;
        t.mock.method(fs, 'lstatSync', (...args) => { const value = stat(...args); value.mode |= 0o4000n; return value; });
      }
    }
    t.mock.method(fs, 'openSync', () => assert.fail('unsafe baseline opened'));
    assert.throws(() => readSweep(path), /invalid evidence file/);
  });
}
for (const mutation of ['grow', 'truncate', 'replace', 'rewrite', 'read-error']) {
  test(`baseline reader rejects ${mutation} during capture and closes descriptor`, t => {
    const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-change-'));
    t.after(() => rmSync(directory, { recursive: true, force: true }));
    const path = join(directory, 'baseline.json');
    writeFileSync(path, JSON.stringify({ repositorySweep: sweep() }));
    const read = fs.readSync, close = fs.closeSync, stat = fs.fstatSync;
    let changed = false, closed;
    t.mock.method(fs, 'readSync', (...args) => {
      if (mutation === 'read-error') throw new Error('injected read failure');
      const count = read(...args);
      if (!changed) {
        changed = true;
        if (mutation === 'grow') fs.appendFileSync(path, ' ');
        if (mutation === 'truncate') fs.truncateSync(path, 0);
        if (mutation === 'replace') { fs.renameSync(path, `${path}.old`); writeFileSync(path, '{}'); }
        if (mutation === 'rewrite') {
          writeFileSync(path, fs.readFileSync(path, 'utf8').replace('"accepted"', '"rejected"'));
          fs.utimesSync(path, 1, 1);
        }
      }
      return count;
    });
    t.mock.method(fs, 'closeSync', fd => { closed = fd; return close(fd); });
    assert.throws(() => readSweep(path), mutation === 'read-error' ? /injected read failure/ : /changed during read/);
    assert.equal(typeof closed, 'number');
    assert.throws(() => stat(closed), { code: 'EBADF' });
  });
}
for (const arguments_ of [
  ['--baseline', 'baseline.json'],
  ['--repository-sweep', '--baseline'],
  ['--repository-sweep', '--baseline', ''],
  ['--diagnose-entry', 'a.oox', '--baseline', 'baseline.json'],
  ['--repository-sweep', '--baseline', 'baseline.json', '--extra'],
]) test(`native smoke rejects invalid baseline arguments ${JSON.stringify(arguments_)}`, () => {
  const script = fileURLToPath(new URL('./native-package-entries-smoke.mjs', import.meta.url));
  const result = spawnSync(process.execPath, [script, '/absent-native-image', ...arguments_],
    { encoding: 'utf8', timeout: 5000, maxBuffer: 2 * 1024 * 1024 });
  assert.equal(result.status, 1);
  assert.equal(result.stdout, '');
  assert.match(result.stderr, /usage: native-package-entries-smoke/);
});
test('native smoke rejects malformed baseline before inspecting an image or running children', () => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-baseline-'));
  const baseline = join(directory, 'baseline.json');
  const script = fileURLToPath(new URL('./native-package-entries-smoke.mjs', import.meta.url));
  try {
    const value = sweep();
    value.productionAccepted = true;
    writeFileSync(baseline, JSON.stringify({ repositorySweep: value }));
    const result = spawnSync(process.execPath, [script, '/absent-native-image', '--repository-sweep', '--baseline', baseline],
      { encoding: 'utf8', timeout: 5000, maxBuffer: 2 * 1024 * 1024 });
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /overclaimed productionAccepted/);
    assert.doesNotMatch(result.stderr, /ENOENT/);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
test('native smoke rejects an oversized baseline before image inspection', t => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-oversized-cli-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  const baseline = join(directory, 'baseline.json');
  writeFileSync(baseline, '{}'); fs.truncateSync(baseline, 1024 * 1024 * 1024);
  const script = fileURLToPath(new URL('./native-package-entries-smoke.mjs', import.meta.url));
  const result = spawnSync(process.execPath, [script, '/absent-native-image', '--repository-sweep', '--baseline', baseline],
    { encoding: 'utf8', timeout: 5000, maxBuffer: 2 * 1024 * 1024 });
  assert.equal(result.status, 1);
  assert.equal(result.stdout, '');
  assert.match(result.stderr, /invalid evidence file/);
  assert.doesNotMatch(result.stderr, /ENOENT/);
});
test('CLI exits nonzero for a masked loss and malformed UTF-8, zero for stable coverage', () => {
  const directory = mkdtempSync(join(tmpdir(), 'oxide-sweep-progress-'));
  const before = join(directory, 'before.json'), after = join(directory, 'after.json');
  const cli = fileURLToPath(new URL('./native-package-sweep-progress.mjs', import.meta.url));
  const run = (entry = cli) => spawnSync(process.execPath, [entry, before, after], { encoding: 'utf8', timeout: 5000, maxBuffer: 2 * 1024 * 1024 });
  try {
    writeFileSync(before, JSON.stringify({ repositorySweep: sweep() }));
    writeFileSync(after, JSON.stringify({ repositorySweep: sweep() }));
    let result = run();
    assert.equal(result.status, 0, result.stderr);
    assert.equal(JSON.parse(result.stdout).noAcceptanceRegression, true);
    writeFileSync(after, JSON.stringify({ repositorySweep: sweep({ 'a.oox': 'timeout', 'b.oox': 'accepted', 'c.oox': 'accepted' }) }));
    result = run();
    assert.equal(result.status, 1);
    assert.deepEqual(JSON.parse(result.stdout).lost, ['a.oox']);
    if (process.platform !== 'win32') {
      const alias = join(directory, 'comparison.mjs');
      symlinkSync(cli, alias);
      result = run(alias);
      assert.equal(result.status, 1, result.stderr);
      assert.deepEqual(JSON.parse(result.stdout).lost, ['a.oox']);
    }
    writeFileSync(after, Buffer.from([0xff]));
    result = run();
    assert.equal(result.status, 1);
    assert.match(result.stderr, /invalid UTF-8/);
    assert.equal(result.stdout, '');
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
