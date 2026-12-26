// Audit every application artifact. Only run the fixed, local fixtures below.
// Reference artifacts must come from a fresh package build on the same inputs.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';
import { stageLocalLauncher } from './native-local-launcher.mjs';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
import { checkedPackagePlan, hashPackageBytes as hash, packageArtifactFromCli,
  packageArtifactName } from './native-pipeline-package-artifacts.mjs';
import { systemCompiler } from './native-system-compiler.mjs';
import { parseUniqueJson } from './unique-json.mjs';

const [, , flag, build, receipt, sweepFile, artifacts] = process.argv;
assert.ok(flag === '--local-build' && process.argv.length === 7,
  'usage: native-application-audit.mjs --local-build directory receipt-sha256 sweep.json build/bytecode');
const root = fileURLToPath(new URL('..', import.meta.url));
const read = p => readCheckedFile(p, 8388608);
const sweep = parseUniqueJson(read(resolve(sweepFile)).toString());
assert.equal(sweep.kind, 'native-local-entry-sweep');
assert.equal(sweep.receiptSha256, receipt);
const { inventory, inventorySha256 } = sweep.repositorySweep;
assert.equal(entryInventoryDigest(inventory), inventorySha256);
const entries = Object.keys(inventory.attempts).sort();
assert.equal(entries.length, inventory.attemptedEntryCount);

const manifest = read(join(root, 'oox.pkg'));
assert.equal(hash(manifest), sweep.inputSha256['oox.pkg'], 'manifest changed');
// In this package the explicit application and example roles select
// entries. The main directive references an existing declaration.
const applications = [...manifest.toString().matchAll(/^(?:application|example) "([^"]+)"$/gm)].map(m => m[1]);
assert.deepEqual(entries, applications.sort(), 'sweep must cover the full application set');
// Validate all snapshot paths before reading or copying them into the sandbox.
const sources = [...manifest.toString().matchAll(/^(?:application|example|library|compiler) "([^"]+)"$/gm)]
  .map(m => m[1]);
const linkedSources = [...manifest.toString().matchAll(/^typecheck_set (.*)$/gm)]
  .flatMap(m => [...m[1].matchAll(/"([^"]+)"/g)].map(item => item[1]));
const plan = checkedPackagePlan({ valid: true, graph: { sources, linkedSources } });
assert.deepEqual([...plan.snapshotSources].sort(), Object.keys(sweep.inputSha256).filter(p => p.endsWith('.oox')).sort());
for (const entry of entries) assert.ok(plan.sources.includes(entry), 'missing entry source');

const expected = new Map([
  ['examples/hello.oox', 'Hello from Objective Oxide\n'],
  ['examples/messaging.oox', 'clicked\n'],
  ['examples/nested-import-main.oox', 'nested import\n'],
  ['examples/results.oox', 'catalog-title\nmissing\n'],
]);
function expectHarness(entry, name) {
  const harness = read(join(root, 'harnesses/' + name + '.ooxh')).toString();
  const block = harness.split('check bootstrap-vm ../' + entry + '\n');
  assert.equal(block.length, 2, name);
  const lines = block[1].split(/^check /m)[0];
  assert.doesNotMatch(lines, /^expect-(?!output )/m);
  const output = [...lines.matchAll(/^expect-output (".*")$/gm)].map(m => JSON.parse(m[1]));
  assert.ok(output.length > 0, name);
  expected.set(entry, output.join('\n') + '\n');
}
for (const name of ['buffers', 'constructor-statements', 'cursors', 'functions', 'json',
  'numbers', 'objects', 'program-tables', 'storage', 'strings']) {
  expectHarness('examples/native-' + name + '.oox', 'native-' + name);
}
for (const name of [
  'auth-envelope', 'auth-json-number', 'auth-json-syntax', 'auth-signature', 'auth-text',
  'buffer-index', 'buffer-records', 'call-frames', 'configuration', 'debug-trace',
  'http-application', 'http-body-framing', 'http-form', 'http-header-fields', 'http-host',
  'http-legacy-url', 'http-media-type', 'http-request-form', 'http-request-framing',
  'http-response-framing', 'http-returned-response', 'http-router', 'job-list', 'job-summary',
  'json-object', 'json-parse', 'json-string-codec', 'json-syntax-parser', 'json-tree-parser',
  'local-budget', 'local-records', 'program-limits', 'return-values', 'session-claim-policy',
  'source-files', 'stack-budget', 'stack-trace', 'string-concat', 'string-order',
  'verified-csrf', 'verified-session-claims',
]) expectHarness('runtime/' + name + '-driver.oox', 'runtime-' + name);
expectHarness('runtime/scalar-time-random-driver.oox', 'scalar-time-random');
expectHarness('runtime/native-package-manifest-policy-driver.oox', 'runtime-native-package-manifest');
for (const entry of expected.keys()) assert.ok(entries.includes(entry), 'missing fixture ' + entry);
const scratch = mkdtempSync(join(tmpdir(), 'oox-app-audit-'));
const project = join(scratch, 'project');
const rows = [];
function invoke(program, args) {
  const result = spawnSync(program, args, { cwd: scratch, env: {}, timeout: 170000, maxBuffer: 8388609 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return result;
}
function failure(result) {
  return result.status !== 0 || result.stderr.length > 0
    ? (result.stderr.toString().trim().replaceAll(scratch, '<scratch>').slice(0, 240) || 'exit ' + result.status)
    : null;
}

try {
  const launcher = stageLocalLauncher(scratch, build, receipt);
  const compiler = systemCompiler();
  for (const path of plan.snapshotSources) {
    const bytes = read(join(root, path));
    assert.equal(hash(bytes), sweep.inputSha256[path], 'changed input ' + path);
    const dest = join(project, path);
    mkdirSync(dirname(dest), { recursive: true });
    writeFileSync(dest, bytes, { flag: 'wx' });
  }
  for (const entry of entries) {
    const reference = read(join(resolve(artifacts), packageArtifactName(entry)));
    const row = { entry, admission: inventory.attempts[entry].status, referenceSha256: hash(reference),
      reproduced: false, lowered: false, linked: false, executed: false };
    rows.push(row);
    process.stderr.write('Checking ' + entry + '\n');
    const generated = invoke(launcher, ['--project-root', project, 'bytecode', join(project, entry)]);
    if ((row.error = failure(generated))) continue;
    const artifact = packageArtifactFromCli(generated);
    row.bytecodeSha256 = hash(artifact);
    row.reproduced = artifact.equals(reference);
    const path = join(scratch, 'app.ooxbc');
    writeFileSync(path, artifact);
    const lowered = invoke(launcher, ['lower', path]);
    if ((row.error = failure(lowered))) {
      if (row.error === 'native-error: invalid native backend output') {
        // The top-level launcher does not expose the failing capability.
        const result = invoke(join(scratch, 'bin/oox-backend'), ['--resource-profile', 'compiler',
          '--config', 'native.input', 'app.ooxbc', '--config', 'native.expected_sha256', row.bytecodeSha256,
          '--source', 'app.ooxbc', path]);
        const diagnostic = result.stdout.toString().trim();
        if (!failure(result) && diagnostic.startsWith('compiler-error\n')) row.backend = diagnostic.slice(15, 255);
      }
      continue;
    }
    assert.ok(lowered.stdout.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
    row.lowered = true;
    row.cSha256 = hash(lowered.stdout);
    const c = join(scratch, 'app.c'), executable = join(scratch, 'app');
    writeFileSync(c, lowered.stdout);
    const link = invoke(compiler, ['-std=c11', '-O0', c, '-o', executable,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    if ((row.error = failure(link))) continue;
    row.linked = true;
    if (expected.has(entry)) {
      assert.doesNotMatch(artifact.toString(), /^capability /m, 'fixture now requires grants: ' + entry);
      const run = invoke(executable, []);
      if ((row.error = failure(run))) continue;
      row.executed = true;
      row.outputMatches = run.stdout.equals(Buffer.from(expected.get(entry)));
      if (!row.outputMatches) row.error = 'unexpected application output';
    }
  }
  console.log(JSON.stringify({ receipt, inventorySha256, manifestSha256: hash(manifest),
    platform: process.platform, arch: process.arch, rows }, null, 2));
  if (rows.some(row => !row.reproduced || (expected.has(row.entry) && !row.outputMatches))) {
    process.exitCode = 1;
  }
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
