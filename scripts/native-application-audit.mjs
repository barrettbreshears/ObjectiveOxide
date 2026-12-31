// Compare, lower, link and exercise each package entry in isolation.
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
import { compilerToolPrefix, systemCompiler } from './native-system-compiler.mjs';
import { parseUniqueJson } from './unique-json.mjs';
import { loadPipelineImagePayloads } from './native-pipeline-image-payloads.mjs';
import { applicationFixtures, checkApplicationEvidence } from './native-application-fixtures.mjs';
import { providerFixtures, providerLinkArgs } from './native-provider-fixtures.mjs';
import { verifyNativeApplicationHttp } from './native-tcp-smoke.mjs';

const [, , flag, build, receipt, sweepFile, artifacts, bootstrapFile] = process.argv;
assert.ok(flag === '--local-build' && [7, 8].includes(process.argv.length),
  'usage: native-application-audit.mjs --local-build directory receipt-sha256 sweep.json build/bytecode [full-bootstrap.json]');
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

const fixtures = new Map([...applicationFixtures, ...providerFixtures]);
assert.equal(fixtures.size, applicationFixtures.size + providerFixtures.size, 'duplicate application fixture');
assert.deepEqual([...fixtures.keys()].sort(), entries, 'fixture inventory must match all package applications');
const reportBytes = read(resolve(bootstrapFile ?? join(dirname(sweepFile), 'full-bootstrap.json')));
const report = parseUniqueJson(reportBytes.toString());
const pipeline = loadPipelineImagePayloads(build, receipt, { sourceRoot: root });
const built = new Map();
const scratch = mkdtempSync(join(tmpdir(), 'oox-app-audit-'));
const project = join(scratch, 'project');
const rows = [];
function invoke(program, args, cwd = scratch) {
  const result = spawnSync(program, args, { cwd, env: {}, timeout: 170000, maxBuffer: 8388609 });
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
  // Compiler child probes must run the exact artifact reproduced by the
  // pinned stages, never a stale local seed or an arbitrary supplied file.
  const compilerSource = 'compiler/ooxc.oox';
  const compilerArtifact = join(scratch, 'compiler.ooxbc');
  const seed = read(join(resolve(artifacts), packageArtifactName(compilerSource)));
  const compiled = invoke(launcher, ['--project-root', project, 'bytecode', join(project, compilerSource)]);
  assert.ok(packageArtifactFromCli(compiled).equals(seed), 'compiler artifact differs');
  writeFileSync(compilerArtifact, seed, { flag: 'wx' });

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
    if (!row.reproduced) {
      row.error = 'reference artifact differs';
      continue;
    }
    const directory = mkdtempSync(join(scratch, 'app-'));
    const path = join(directory, 'app.ooxbc');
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
    const c = join(directory, 'app.c'), executable = join(directory, 'app');
    writeFileSync(c, lowered.stdout);
    // Rebuild the bootstrap image fixture at its approved optimization level.
    // Never pass unchecked flags from the evidence file to the compiler.
    const flags = ['-std=c11', '-O0', ...compilerToolPrefix()];
    if (entry === 'oox-native.oox') {
      flags[1] = process.platform === 'linux' && report.nativeBuildFlags?.includes('-O1') ? '-O1' : '-O2';
      assert.deepEqual(flags, report.nativeBuildFlags, 'bootstrap flags differ');
    }
    const link = invoke(compiler, [...flags, c, ...providerLinkArgs(entry), '-o', executable,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    if ((row.error = failure(link))) continue;
    row.linked = true;
    built.set(entry, { bytecode: path, c, executable });
  }

  // A second pass lets pipeline, package and image fixtures consume only the
  // freshly reproduced child binaries, independently of manifest ordering.
  for (const row of rows) {
    if (!row.linked) continue;
    const { entry } = row;
    const { bytecode, executable } = built.get(entry);
    const cwd = mkdtempSync(join(scratch, 'run-'));
    process.stderr.write('Executing ' + entry + '\n');
    try {
      let succeeded = false;
      const run = args => {
        const result = invoke(executable, args, cwd);
        row.executed = true;
        if (result.status === 0 && result.stderr.length === 0) succeeded = true;
        return result;
      };
      const runHttp = async () => {
        const wire = await verifyNativeApplicationHttp(entry, executable, cwd);
        row.executed = true;
        succeeded = true;
        return wire;
      };
      const verification = await fixtures.get(entry)({ entry, cwd, run, runHttp, invoke, built,
        artifact: read(bytecode), launcher, compilerArtifact, project, report, pipeline });
      assert.ok(succeeded, 'fixture did not execute successfully');
      checkApplicationEvidence(entry, verification, providerFixtures.has(entry));
      if (verification.compiledChild) assert.equal(verification.compiledChild.moduleSha256, hash(seed));
      row.outputMatches = true;
      row.verification = verification;
    } catch (error) {
      row.error = error.message.replaceAll(scratch, '<scratch>').slice(0, 500);
      process.stderr.write('Failed ' + entry + ': ' + row.error + '\n');
    }
  }
  const count = field => rows.filter(row => row[field]).length;
  const admitted = rows.filter(row => row.admission === 'accepted').length;
  const summary = { entries: entries.length, admitted, reproduced: count('reproduced'), lowered: count('lowered'),
    linked: count('linked'), executed: count('executed'), matched: count('outputMatches'),
    unverified: rows.length - count('verification'),
    providerGrantRefusals: rows.filter(row => row.verification?.providerGrantRefused).length,
    compiledChildMatches: rows.filter(row => row.verification?.compiledChild?.kind === 'fixture').length,
    fullCompilerProbes: rows.filter(row => row.verification?.fullCompiler).length,
    fullCompilerRefusals: rows.filter(row => row.verification?.fullCompiler?.kind === 'resource-refusal').length };
  console.log(JSON.stringify({ receipt, inventorySha256, manifestSha256: hash(manifest),
    bootstrapSha256: hash(reportBytes), compilerArtifactSha256: hash(seed),
    platform: process.platform, arch: process.arch, summary, rows }, null, 2));
  // Preserve the evidence for every independent execution even when a
  // compiler policy check was refused in the upstream sweep.
  if (summary.unverified || admitted !== entries.length || inventory.counts.accepted !== admitted
      || inventory.pendingEntries.length || sweep.repositorySweep.completeEntryCoverage !== true
      || sweep.repositorySweep.entryCompilerChecksExecuted !== true) process.exitCode = 1;
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
