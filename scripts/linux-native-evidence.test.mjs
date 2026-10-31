import assert from 'node:assert/strict';
import test from 'node:test';
import fs from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { createHash } from 'node:crypto';
import { checkEvidence, createEvidenceReceipt, reports, readEvidenceFile, evidencePaths } from './linux-native-evidence.mjs';
import { workload, queuedSlowWorkload, resourceProbeFlags, summarizeLatencies, summarizeLatencyTail } from './native-service-soak.mjs';

const digest = 'a'.repeat(64);
test('runner and CI layouts cover the same required reports without a fallback', () => {
  const runner = evidencePaths('/tmp/receipt', 'runner');
  const ci = evidencePaths('/tmp/receipt', 'ci');
  assert.equal(runner.image, '/tmp/receipt/compiler-image');
  assert.equal(ci.image, '/tmp/receipt/native-compiler-image');
  assert.deepEqual(Object.keys(runner.reports), reports);
  assert.deepEqual(Object.keys(ci.reports), reports);
  assert.equal(ci.reports['concurrent-soak'], '/tmp/receipt/native-service-concurrent-soak-verification');
  assert.equal(ci.reports['queued-shutdown'], '/tmp/receipt/native-service-queued-shutdown-verification');
  assert.equal(ci.reports.selection, '/tmp/receipt/native-selection-verification');
  assert.equal(ci.reports['image-bootstrap'], '/tmp/receipt/native-bootstrap-verification');
  assert.throws(() => evidencePaths('/tmp/receipt', 'unknown'), /unsupported/);
});
test('evidence files require bounded regular unlinked snapshots and empty stderr', t => {
  const root = fs.mkdtempSync(join(tmpdir(), 'oxide-evidence-unit-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const path = join(root, 'report'); fs.writeFileSync(path, '{}');
  assert.equal(readEvidenceFile(path, 2).toString(), '{}');
  assert.throws(() => readEvidenceFile(path, 1));
  assert.throws(() => readEvidenceFile(path, 0));
  fs.symlinkSync(path, join(root, 'link'));
  assert.throws(() => readEvidenceFile(join(root, 'link'), 2));
  fs.linkSync(path, join(root, 'hardlink'));
  assert.throws(() => readEvidenceFile(path, 2));
  assert.throws(() => readEvidenceFile(root, 2));
  assert.throws(() => readEvidenceFile(join(root, 'missing'), 2));
  const empty = join(root, 'stderr'); fs.writeFileSync(empty, '');
  assert.equal(readEvidenceFile(empty, 0).length, 0);
});

test('evidence replacement between preflight and open is refused', t => {
  const root = fs.mkdtempSync(join(tmpdir(), 'oxide-evidence-race-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const path = join(root, 'report'); fs.writeFileSync(path, '{}');
  const open = fs.openSync;
  t.mock.method(fs, 'openSync', (...args) => {
    fs.renameSync(path, `${path}.old`); fs.writeFileSync(path, '{}');
    return open(...args);
  });
  assert.throws(() => readEvidenceFile(path, 2), /changed before read/);
});
test('evidence byte limits reject invalid numeric values', () => {
  for (const limit of [-1, 1.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1, '2', null]) {
    assert.throws(() => readEvidenceFile('/missing', limit), /invalid evidence byte limit/);
  }
});

test('same-inode same-size changes before opening are refused and closed', t => {
  const root = fs.mkdtempSync(join(tmpdir(), 'oxide-evidence-rewrite-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const path = join(root, 'report'); fs.writeFileSync(path, '{}');
  const open = fs.openSync, close = fs.closeSync;
  let descriptor, closed;
  t.mock.method(fs, 'openSync', (...args) => {
    fs.writeFileSync(path, '[]');
    fs.utimesSync(path, 1, 1);
    descriptor = open(...args);
    return descriptor;
  });
  t.mock.method(fs, 'closeSync', fd => { closed = fd; return close(fd); });
  assert.throws(() => readEvidenceFile(path, 2), /changed before read/);
  assert.equal(closed, descriptor);
  assert.throws(() => fs.fstatSync(descriptor), { code: 'EBADF' });
});

test('sub-millisecond timestamp changes are refused before and after reading', async t => {
  for (const inspection of [1, 2]) {
    for (const field of ['mtimeNs', 'ctimeNs']) {
      await t.test(`${inspection}: ${field}`, t => {
        const root = fs.mkdtempSync(join(tmpdir(), 'oxide-evidence-timestamp-'));
        t.after(() => fs.rmSync(root, { recursive: true, force: true }));
        const path = join(root, 'report'); fs.writeFileSync(path, '{}');
        const stat = fs.fstatSync;
        let calls = 0;
        t.mock.method(fs, 'fstatSync', (...args) => {
          const result = stat(...args);
          if (++calls === inspection) result[field] += 1n;
          return result;
        });
        assert.throws(() => readEvidenceFile(path, 2), inspection === 1 ? /changed before read/ : /changed during read/);
      });
    }
  }
});

test('mutations during reading and after descriptor inspection are refused', async t => {
  for (const phase of ['read', 'final-stat']) {
    for (const mutation of ['rewrite', 'grow', 'truncate', 'mode', 'hardlink', 'replace', 'symlink']) {
      await t.test(`${phase}: ${mutation}`, t => {
        const root = fs.mkdtempSync(join(tmpdir(), 'oxide-evidence-mutation-'));
        t.after(() => fs.rmSync(root, { recursive: true, force: true }));
        const path = join(root, 'report'); fs.writeFileSync(path, '{}');
        // The full gate uses umask 077; ensure the mode mutation actually changes bits.
        if (mutation === 'mode') fs.chmodSync(path, 0o644);
        const mutate = () => {
          if (mutation === 'rewrite') { fs.writeFileSync(path, '[]'); fs.utimesSync(path, 1, 1); }
          if (mutation === 'grow') fs.appendFileSync(path, 'x');
          if (mutation === 'truncate') fs.truncateSync(path, 0);
          if (mutation === 'mode') fs.chmodSync(path, 0o600);
          if (mutation === 'hardlink') fs.linkSync(path, `${path}.link`);
          if (['replace', 'symlink'].includes(mutation)) {
            fs.renameSync(path, `${path}.old`);
            if (mutation === 'replace') fs.writeFileSync(path, '{}');
            else fs.symlinkSync(`${path}.old`, path);
          }
        };
        const read = fs.readSync, stat = fs.fstatSync, close = fs.closeSync;
        let reads = 0, stats = 0, descriptor;
        t.mock.method(fs, 'readSync', (...args) => {
          const result = read(...args);
          if (phase === 'read' && ++reads === 1) mutate();
          return result;
        });
        t.mock.method(fs, 'fstatSync', (...args) => {
          const result = stat(...args);
          if (phase === 'final-stat' && ++stats === 2) mutate();
          return result;
        });
        t.mock.method(fs, 'closeSync', fd => { descriptor = fd; return close(fd); });
        assert.throws(() => readEvidenceFile(path, 2), /changed during read/);
        assert.equal(typeof descriptor, 'number');
        assert.throws(() => stat(descriptor), { code: 'EBADF' });
      });
    }
  }
});

function fixture() {
  const evidence = Object.fromEntries(reports.map(name => [name, { platform: 'linux', architecture: 'arm64' }]));
  Object.assign(evidence.platform, { expectedArchitecture: 'arm64', productionAccepted: false, hostedRunnerAccepted: false });
  for (const name of ['seed-bootstrap', 'image-bootstrap']) Object.assign(evidence[name], {
    exactNativeRegeneration: true, exactNativeEntryRegeneration: true, exactNativeEntrySourceExecution: true,
    exactNestedImportExecution: true, rustLauncherInvoked: false, physicalResourceAcceptance: false,
    compilerCSha256: digest, driverCSha256: digest, entryCSha256: digest, backendSourceSha256: digest,
    nativeBuildFlags: ['-std=c11', '-O2', '-B/usr/bin/'],
  });
  Object.assign(evidence.process, { cases: 64, normalAndSanitized: true, nativeCompiler: true, rustHostExecution: false });
  for (const name of ['process', 'process-admission', 'selection', 'concurrent-soak', 'queued-shutdown']) {
    evidence[name].manifestSha256 = digest;
  }
  Object.assign(evidence['process-admission'], { checks: 60, optimizedAndSanitized: true, executeDirectorySymlinkAndMissingRejected: true });
  for (const name of ['process', 'process-admission']) Object.assign(evidence[name], {
    imageIntegrityVerified: true, checkExecRaceProtection: false, productionAccepted: false,
  });
  Object.assign(evidence.tcp, { manifestSha256: digest, slowClientAbsoluteDeadlineRecoveryCases: 4,
    queuedSlowClientRecoveryCases: 4, slowClientSanitizerVerified: true,
    slowClientDefaultAndServiceProfilesVerified: true, sanitizerWireExecutionVerified: true,
    queuedSlowClientEvidence: [false, true].flatMap(sanitized => [false, true].map(serviceProfile =>
      ({ sanitized, serviceProfile, queuedAtMs: 0, slowClosedMs: 1000, healthyClosedMs: 1001 }))),
  });
  Object.assign(evidence.selection, { nativeSelection: true, postFailureRecovery: true, pinnedDigestRejection: true,
    commands: ['bytecode', 'compile', 'lower', 'run', 'build', 'serve'],
    nativeFailures: ['compile', 'run', 'build'].map(command =>
      ({ command, exitCode: 1, exactNativeDiagnostic: true, existingProgramPreserved: true })),
    cancellations: ['SIGINT', 'SIGTERM'].flatMap(signal => [false, true].map(activePartialRequest =>
      ({ signal, activePartialRequest, exitCode: signal === 'SIGINT' ? 130 : 143,
        elapsedMs: 1000, immediateRebind: true, partialResponseBytes: activePartialRequest ? 25 : 0 }))),
    emptySelectionNoFallback: true, tamperedLauncherNotExecuted: true, unsupportedCommandNoFallback: true,
    exactTcpResponse: true,
    staticSite: { requests: 5, exactHtmlAndCss: true, headLengthAndEmptyBody: true,
      postDenialRecovery: true, ungrantedAmbientFileDenied: true, cleanExit: true },
    defaultRustHostRemoved: false, checkExecRaceProtection: false,
  });
  Object.assign(evidence['concurrent-soak'], { requests: 8320, elapsedMs: 30000, concurrentLoad: true, concurrentClients: 8,
    requestLatencies: Object.fromEntries(['healthy', 'notFound', 'badRequest', 'handlerFailure'].map(name =>
      [name, { requests: 2080, minMs: 1, p50Ms: 5, p95Ms: 7, p99Ms: 10, maxMs: 20 }])),
    kernelPeakMeasured: true, kernelResources: { elapsedNanoseconds: 31000000000, userMicroseconds: 1,
      systemMicroseconds: 1, peakResidentBytes: 4194304, exitCode: 0, signal: 0, timedOut: false },
    resourceProbe: { sourceSha256: digest, binarySha256: digest, compiler: '/usr/bin/cc', flags: [...resourceProbeFlags] },
    fixtureSha256: digest, cSha256: digest, sourceHashes: { 'runtime/http-server.oox': digest },
    handlerFailures: 2080, latencySloAccepted: false, parallelHandlers: false, slowClientsIncluded: false,
    shutdownAndRebind: true, samples: Array.from({ length: workload.batches + 1 }, (_, index) =>
      ({ requests: (index + 1) * workload.batch, rssKiB: 4096, descriptors: 4 })),
  });
  const latencySamples = [1, ...Array(1040).fill(5), ...Array(935).fill(7), ...Array(83).fill(10), ...Array(21).fill(20)];
  const soak = evidence['concurrent-soak'];
  soak.requestLatencySamples = Object.fromEntries(Object.keys(soak.requestLatencies).map(name => [name, [...latencySamples]]));
  soak.requestLatencies = Object.fromEntries(Object.keys(soak.requestLatencySamples).map(name => [name, summarizeLatencies(latencySamples)]));
  soak.requestLatencyTails = Object.fromEntries(Object.keys(soak.requestLatencySamples).map(name => [name, summarizeLatencyTail(latencySamples)]));
  Object.assign(evidence['queued-shutdown'], structuredClone(evidence['concurrent-soak']), {
    slowClientsIncluded: true, peakClientSockets: 12, acceptedConnections: 8353, sanitizerMeasured: false,
    queuedSlowWorkload, queuedShutdown: { connectedClients: 12, closedClients: 12, responseBytes: 0,
      signal: 'SIGTERM', elapsedMs: 800, processReapedMs: 1100, activeConnectionsAccepted: 1 },
    queuedSlowRounds: Array.from({ length: 8 }, (_, index) => ({ batch: index * 8 + 1,
      queuedAtMs: 200, healthyClosedMs: 4100, healthyRequests: 128,
      peers: Array.from({ length: 4 }, (_, peer) => ({ elapsedMs: (peer + 1) * 1000, responseBytes: 0,
        writes: Array.from({ length: (peer + 1) * 10 }, (_, i) => i * 100) })),
    })),
  });
  for (const name of ['tcp', 'concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], {
    rustLauncherInvoked: false, physicalResourceAcceptance: false, productionListenerMigrated: false,
  });
  return evidence;
}

test('completion receipt records only scoped gates and does not mutate evidence', () => {
  const evidence = fixture(), original = structuredClone(evidence);
  const receipt = checkEvidence(evidence, digest);
  assert.deepEqual(evidence, original);
  assert.equal(receipt.gateSequenceCompleted, true);
  assert.equal(receipt.formatVersion, 7);
  assert.equal(receipt.resourceProbeSourceSha256, digest);
  assert.deepEqual(receipt.resourceProbeBinarySha256, { 'concurrent-soak': digest, 'queued-shutdown': digest });
  assert.equal(receipt.productionAccepted, false);
  assert.equal(receipt.hostedRunnerAccepted, false);
  assert.deepEqual(receipt.reports, reports);
});

test('completion accepts matching O1 and O2 bootstrap policy but rejects mixed or unsafe flags', () => {
  for (const optimization of ['O1', 'O2']) {
    const evidence = fixture();
    for (const name of ['seed-bootstrap', 'image-bootstrap'])
      evidence[name].nativeBuildFlags = ['-std=c11', `-${optimization}`, '-B/usr/bin/'];
    assert.equal(checkEvidence(evidence, digest).productionAccepted, false);
  }
  const mixed = fixture();
  mixed['image-bootstrap'].nativeBuildFlags[1] = '-O1';
  assert.throws(() => checkEvidence(mixed, digest), /mixed bootstrap build policy/);
  for (const name of ['seed-bootstrap', 'image-bootstrap']) {
    for (const flags of [undefined, [], ['-std=c11', '-O3', '-B/usr/bin/'],
      ['-O1', '-std=c11', '-B/usr/bin/'], ['-std=c11', '-O1'],
      ['-std=c11', '-O1', '-B/usr/bin/', '-Dunsafe']]) {
      const changed = fixture(); changed[name].nativeBuildFlags = flags;
      assert.throws(() => checkEvidence(changed, digest), /invalid bootstrap build flags/);
    }
  }
});

test('receipt snapshots reject duplicate decoded keys in every report without mutation', () => {
  for (const name of reports) {
    for (const prefix of ['"shadow":false,"shadow":true,', '"ignored":{"token":0,"to\\u006ben":1},']) {
      const bytes = snapshots();
      bytes[name] = Buffer.from(bytes[name].toString().replace('{', `{${prefix}`));
      const before = Buffer.from(bytes[name]);
      assert.throws(() => createEvidenceReceipt(bytes, digest), /duplicate JSON object key/);
      assert.deepEqual(bytes[name], before);
    }
  }
  const receipt = createEvidenceReceipt(snapshots(), digest);
  assert.equal(receipt.gateSequenceCompleted, true);
  assert.equal(receipt.productionAccepted, false);
});

function snapshots(evidence = fixture()) {
  return Object.fromEntries(reports.map(name => [name, Buffer.from(JSON.stringify(evidence[name]))]));
}

test('completion accepts matching optional descriptor policies without widening acceptance', () => {
  for (const limit of [16, 32, 1024]) {
    const evidence = fixture();
    for (const name of ['concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], {
      descriptorLimitRequested: limit, descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard',
    });
    const original = structuredClone(evidence);
    const receipt = createEvidenceReceipt(snapshots(evidence), digest);
    assert.equal(receipt.gateSequenceCompleted, true);
    assert.equal(receipt.productionAccepted, false);
    assert.equal(receipt.hostedRunnerAccepted, false);
    assert.deepEqual(evidence, original);
  }
  assert.equal(createEvidenceReceipt(snapshots(), digest).gateSequenceCompleted, true);
});

test('completion rejects incomplete malformed and mixed descriptor policies', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const fields of [
      { descriptorLimitRequested: 32 },
      { descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard' },
      ...[null, '32', 15, 1025, 32.5, false].map(descriptorLimitRequested => ({
        descriptorLimitRequested, descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard',
      })),
      { descriptorLimitRequested: 32, descriptorLimitPolicy: 'parent-and-child' },
      { descriptorLimitRequested: 32, descriptorLimitPolicy: null },
    ]) {
      const evidence = fixture();
      Object.assign(evidence[name], fields);
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /descriptor/);
    }
  }
  const evidence = fixture();
  for (const name of ['concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], {
    descriptorLimitRequested: 32, descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard',
  });
  evidence['queued-shutdown'].descriptorLimitRequested = 64;
  assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /mixed soak descriptor limits/);
});

test('completion checks every descriptor sample against the configured ceiling', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const index of [0, 32, 64]) {
      const evidence = fixture();
      for (const report of [evidence['concurrent-soak'], evidence['queued-shutdown']]) {
        Object.assign(report, { descriptorLimitRequested: 32,
          descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard' });
        for (const sample of report.samples) sample.descriptors = 32;
      }
      assert.equal(createEvidenceReceipt(snapshots(evidence), digest).gateSequenceCompleted, true);
      evidence[name].samples[index].descriptors = 33;
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /sample exceeds requested descriptor limit/);
      for (const report of [evidence['concurrent-soak'], evidence['queued-shutdown']]) {
        delete report.descriptorLimitRequested;
        delete report.descriptorLimitPolicy;
        for (const sample of report.samples) sample.descriptors = 33;
      }
      assert.equal(createEvidenceReceipt(snapshots(evidence), digest).gateSequenceCompleted, true);
    }
  }
});

test('completion accepts matching optional CPU policies without upgrading production acceptance', () => {
  const baseline = createEvidenceReceipt(snapshots(fixture()), digest);
  for (const limit of [1, 3, 190]) {
    const evidence = fixture();
    for (const name of ['concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], {
      cpuSecondsRequested: limit, cpuLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard',
      cpuEnforcement: 'kernel-rlimit-cpu', addressSpaceMiBRequested: 64,
      addressSpacePolicy: 'linux-child-only-never-raise-inherited-soft-or-hard',
      descriptorLimitRequested: 32, descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard',
    });
    const original = structuredClone(evidence);
    const receipt = createEvidenceReceipt(snapshots(evidence), digest);
    assert.equal(receipt.formatVersion, 8);
    assert.equal(receipt.gateSequenceCompleted, true);
    assert.equal(receipt.productionAccepted, false);
    assert.equal(receipt.hostedRunnerAccepted, false);
    for (const name of ['concurrent-soak', 'queued-shutdown']) {
      assert.notEqual(receipt.reportSha256[name], baseline.reportSha256[name]);
    }
    assert.deepEqual(evidence, original);
  }
});

test('completion rejects partial malformed non-Linux and mixed CPU policies', () => {
  const fields = { cpuSecondsRequested: 3, cpuLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard', cpuEnforcement: 'kernel-rlimit-cpu' };
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    const changes = [
      ...Object.keys(fields).map(key => Object.fromEntries(Object.entries(fields).filter(([field]) => field !== key))),
      ...[null, '3', 0, 191, 3.5, false].map(cpuSecondsRequested => ({ ...fields, cpuSecondsRequested })),
      ...[null, 'aggregate', ''].map(cpuLimitPolicy => ({ ...fields, cpuLimitPolicy })),
      ...[null, 'darwin-owned-leader-sampling-10ms-and-rlimit-cpu', ''].map(cpuEnforcement => ({ ...fields, cpuEnforcement })),
      fields,
    ];
    for (const change of changes) {
      const evidence = fixture();
      Object.assign(evidence[name], change);
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /CPU/);
    }
  }
  const evidence = fixture();
  for (const name of ['concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], fields);
  evidence['queued-shutdown'].cpuSecondsRequested = 4;
  assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /mixed soak CPU limits/);
});

test('completion accepts paired address-space policies without upgrading acceptance', () => {
  for (const limit of [64, 128, 4096]) {
    const evidence = fixture();
    for (const name of ['concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], {
      addressSpaceMiBRequested: limit, addressSpacePolicy: 'linux-child-only-never-raise-inherited-soft-or-hard',
      descriptorLimitRequested: 32, descriptorLimitPolicy: 'child-only-never-raise-inherited-soft-or-hard',
    });
    const original = structuredClone(evidence);
    const receipt = createEvidenceReceipt(snapshots(evidence), digest);
    assert.equal(receipt.gateSequenceCompleted, true);
    assert.equal(receipt.productionAccepted, false);
    assert.equal(receipt.hostedRunnerAccepted, false);
    assert.deepEqual(evidence, original);
  }
});

test('completion rejects partial malformed unknown and mixed address-space policies', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const fields of [{ addressSpaceMiBRequested: 64 },
      { addressSpacePolicy: 'linux-child-only-never-raise-inherited-soft-or-hard' },
      ...[null, '64', 63, 4097, 64.5, false].map(addressSpaceMiBRequested => ({
        addressSpaceMiBRequested, addressSpacePolicy: 'linux-child-only-never-raise-inherited-soft-or-hard',
      })), { addressSpaceMiBRequested: 64, addressSpacePolicy: 'rss' },
      { addressSpaceMiBRequested: 64, addressSpacePolicy: null },
      { addressSpaceMiBRequested: 64, addressSpacePolicy: 'linux-child-only-never-raise-inherited-soft-or-hard' }]) {
      const evidence = fixture();
      Object.assign(evidence[name], fields);
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /address-space/);
    }
  }
  const evidence = fixture();
  for (const name of ['concurrent-soak', 'queued-shutdown']) Object.assign(evidence[name], {
    addressSpaceMiBRequested: 64, addressSpacePolicy: 'linux-child-only-never-raise-inherited-soft-or-hard',
  });
  evidence['queued-shutdown'].addressSpaceMiBRequested = 128;
  assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /mixed soak address-space limits/);
});

test('completion rejects missing and mixed process/admission/selection image bindings', () => {
  for (const name of ['process', 'process-admission', 'selection']) {
    for (const value of [undefined, null, '', 'b'.repeat(64), digest.toUpperCase()]) {
      const evidence = fixture();
      evidence[name].manifestSha256 = value;
      assert.throws(() => checkEvidence(evidence, digest), /mixed compiler image/);
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /mixed compiler image/);
    }
  }
});

test('completion rejects launcher-selection evidence from another platform or architecture', () => {
  for (const change of [{ platform: 'darwin' }, { architecture: 'x64' },
    { platform: undefined }, { architecture: undefined }]) {
    const evidence = fixture();
    Object.assign(evidence.selection, change);
    assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /selection/);
  }
});

test('completion rejects missing or mixed soak image identity even with matching workloads', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const value of [undefined, null, '', 'b'.repeat(64), digest.toUpperCase()]) {
      const evidence = fixture();
      evidence[name].manifestSha256 = value;
      assert.equal(evidence['concurrent-soak'].fixtureSha256, evidence['queued-shutdown'].fixtureSha256);
      assert.equal(evidence['concurrent-soak'].cSha256, evidence['queued-shutdown'].cSha256);
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /mixed compiler image/);
    }
  }
  const evidence = fixture();
  for (const name of ['concurrent-soak', 'queued-shutdown']) evidence[name].manifestSha256 = 'b'.repeat(64);
  assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /mixed compiler image/);
});

test('published receipts bind exact validated bytes for all nine reports', () => {
  const bytes = snapshots(), original = Object.fromEntries(reports.map(name => [name, Buffer.from(bytes[name])]));
  const receipt = createEvidenceReceipt(bytes, digest);
  assert.equal(receipt.formatVersion, 8);
  assert.deepEqual(Object.keys(receipt.reportSha256), reports);
  for (const name of reports) {
    assert.equal(receipt.reportSha256[name], createHash('sha256').update(bytes[name]).digest('hex'));
    assert.deepEqual(bytes[name], original[name]);
    const changed = { ...bytes, [name]: Buffer.concat([bytes[name], Buffer.from('\n')]) };
    const next = createEvidenceReceipt(changed, digest);
    assert.notEqual(next.reportSha256[name], receipt.reportSha256[name]);
    for (const other of reports.filter(other => other !== name)) assert.equal(next.reportSha256[other], receipt.reportSha256[other]);
  }
  assert.equal(receipt.hostedRunnerAccepted, false);
  assert.equal(receipt.productionAccepted, false);
});

test('snapshot receipts reject incomplete, extra, invalid and oversized inputs', () => {
  for (const name of reports) {
    for (const value of [undefined, '', Buffer.alloc(0), Buffer.from('{'), Buffer.alloc(2 * 1024 * 1024 + 1)]) {
      const bytes = snapshots(); bytes[name] = value;
      assert.throws(() => createEvidenceReceipt(bytes, digest));
    }
    const bytes = snapshots(); delete bytes[name];
    assert.throws(() => createEvidenceReceipt(bytes, digest));
  }
  assert.throws(() => createEvidenceReceipt({ ...snapshots(), extra: Buffer.from('{}') }, digest));
  const invalidUtf8 = snapshots();
  invalidUtf8.platform = Buffer.concat([invalidUtf8.platform.subarray(0, -1), Buffer.from(',"note":"'),
    Buffer.from([0xff]), Buffer.from('"}')]);
  assert.throws(() => createEvidenceReceipt(invalidUtf8, digest));
  const evidence = fixture(); evidence['concurrent-soak'].kernelResources.exitCode = 1;
  assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest));
});

test('runner and CI snapshots produce identical receipts without reserialization', t => {
  const root = fs.mkdtempSync(join(tmpdir(), 'oxide-receipt-bytes-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const bytes = snapshots(); bytes.platform = Buffer.from(JSON.stringify(fixture().platform, null, 2) + '\n');
  const receipts = [];
  for (const layout of ['runner', 'ci']) {
    const paths = evidencePaths(root, layout);
    for (const name of reports) fs.writeFileSync(`${paths.reports[name]}.json`, bytes[name]);
    receipts.push(createEvidenceReceipt(Object.fromEntries(reports.map(name =>
      [name, readEvidenceFile(`${paths.reports[name]}.json`, 2 * 1024 * 1024)])), digest));
  }
  assert.deepEqual(receipts[0], receipts[1]);
  assert.equal(receipts[0].reportSha256.platform, createHash('sha256').update(bytes.platform).digest('hex'));
});

test('completion refuses missing, malformed and mixed resource probe identities', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const change of [r => { delete r.resourceProbe; }, r => { r.resourceProbe = []; },
      r => { r.resourceProbe.sourceSha256 = 'A'.repeat(64); },
      r => { r.resourceProbe.binarySha256 = 'invalid'; },
      r => { r.resourceProbe.compiler = 'cc'; }, r => { r.resourceProbe.flags.pop(); },
      r => { r.resourceProbe.extra = true; }, r => { r.resourceProbe.sourceSha256 = 'b'.repeat(64); }]) {
      const evidence = fixture(); change(evidence[name]);
      assert.throws(() => checkEvidence(evidence, digest));
    }
  }
  const evidence = fixture();
  evidence['queued-shutdown'].resourceProbe.binarySha256 = 'b'.repeat(64);
  const receipt = checkEvidence(evidence, digest);
  assert.equal(receipt.formatVersion, 7);
  assert.equal(receipt.resourceProbeBinarySha256['queued-shutdown'], 'b'.repeat(64));
});

test('completion requires bounded successful lifetime kernel peaks for both soaks', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const change of [r => { delete r.kernelResources; }, r => { r.kernelPeakMeasured = false; },
      r => { r.kernelResources.peakResidentBytes = 134217729; }, r => { r.kernelResources.timedOut = true; },
      r => { r.kernelResources.signal = 15; }, r => { r.kernelResources.exitCode = 1; },
      r => { r.kernelResources.extra = true; }, r => { r.kernelResources.peakResidentBytes = 0; },
      r => { r.kernelResources.elapsedNanoseconds = 30000000000; r.elapsedMs = 30001; }]) {
      const evidence = fixture(); change(evidence[name]);
      assert.throws(() => checkEvidence(evidence, digest));
    }
  }
});

test('completion refuses missing, incomplete and contradictory latency categories in either soak', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const change of [r => { delete r.requestLatencies; },
      r => { delete r.requestLatencies.badRequest; },
      r => { r.requestLatencies.healthy.requests = 2079; },
      r => { r.requestLatencies.healthy.p99Ms = 21; },
      r => { r.requestLatencyTails = {}; },
      r => { r.requestLatencies.healthy.extra = true; }]) {
      const evidence = fixture(); change(evidence[name]);
      assert.throws(() => checkEvidence(evidence, digest));
    }
  }
});

test('completion refuses summary-only latency evidence for either required soak', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const keepTails of [false, true]) {
      const evidence = fixture();
      delete evidence[name].requestLatencySamples;
      if (!keepTails) delete evidence[name].requestLatencyTails;
      assert.throws(() => checkEvidence(evidence, digest), /raw request latency samples required/);
      assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest), /raw request latency samples required/);
    }
    const evidence = fixture(); delete evidence[name].requestLatencyTails;
    assert.throws(() => checkEvidence(evidence, digest), /request latency tail summaries required/);
  }
});

test('completion recomputes every category summary and tail from all raw samples', () => {
  for (const name of ['concurrent-soak', 'queued-shutdown']) {
    for (const category of ['healthy', 'notFound', 'badRequest', 'handlerFailure']) {
      for (const mutate of [
        r => { delete r.requestLatencySamples[category]; },
        r => { r.requestLatencySamples[category].pop(); },
        r => { r.requestLatencySamples[category].push(5); },
        r => { r.requestLatencySamples[category][0] = -1; },
        r => { r.requestLatencySamples[category][0] = null; },
        r => { r.requestLatencies[category].p50Ms = 6; },
        r => { r.requestLatencyTails[category].over100Ms = 1; },
      ]) {
        const evidence = fixture(); mutate(evidence[name]);
        assert.throws(() => checkEvidence(evidence, digest));
        assert.throws(() => createEvidenceReceipt(snapshots(evidence), digest));
      }
    }
  }
});

test('completion requires queued traffic shutdown and matching baseline snapshots', () => {
  for (const change of [
    e => { delete e['queued-shutdown']; },
    e => { e['queued-shutdown'].queuedShutdown.closedClients = 11; },
    e => { e['queued-shutdown'].queuedShutdown.activeConnectionsAccepted = 2; },
    e => { e['queued-shutdown'].queuedShutdown.processReapedMs = 3000; },
    e => { e['queued-shutdown'].queuedSlowRounds.pop(); },
    e => { e['queued-shutdown'].acceptedConnections = 8352; },
    e => { e['queued-shutdown'].peakClientSockets = 8; },
    e => { e['queued-shutdown'].cSha256 = 'b'.repeat(64); },
    e => { e['queued-shutdown'].sourceHashes['runtime/http-server.oox'] = 'b'.repeat(64); },
    e => { e['queued-shutdown'].sanitizerMeasured = true; },
    e => { e['queued-shutdown'].latencySloAccepted = true; },
  ]) {
    const evidence = fixture(); change(evidence);
    assert.throws(() => checkEvidence(evidence, digest));
  }
});

test('completion requires every native failure to preserve existing programs', () => {
  for (const change of [
    e => { e.selection.commands.pop(); },
    e => { e.selection.nativeFailures.pop(); },
    e => { e.selection.nativeFailures[0].exitCode = 0; },
    e => { e.selection.nativeFailures[1].exactNativeDiagnostic = false; },
    e => { e.selection.nativeFailures[2].existingProgramPreserved = false; },
    e => { e.selection.staticSite.headLengthAndEmptyBody = false; },
    e => { e.selection.staticSite.postDenialRecovery = false; },
  ]) {
    const changed = fixture(); change(changed); assert.throws(() => checkEvidence(changed, digest));
  }
});

test('completion requires all signal/active-request cancellation and rebind records', () => {
  for (const change of [
    e => { e.selection.cancellations.pop(); },
    e => { e.selection.cancellations[1] = { ...e.selection.cancellations[0] }; },
    ...['signal', 'activePartialRequest', 'exitCode', 'elapsedMs', 'immediateRebind', 'partialResponseBytes'].map(field => e => {
      e.selection.cancellations[0][field] = ({ signal: 'SIGKILL', activePartialRequest: 'false', exitCode: 0,
        elapsedMs: 5000, immediateRebind: false, partialResponseBytes: 1 })[field];
    }),
    e => { e.selection.cancellations[0].elapsedMs = NaN; },
    e => { e.selection.cancellations[0].elapsedMs = -1; },
    e => { e.selection.cancellations[1].partialResponseBytes = 0; },
  ]) {
    const changed = fixture(); change(changed); assert.throws(() => checkEvidence(changed, digest));
  }
});

test('completion refuses incorrect failure counts or upgraded capacity claims', () => {
  for (const [field, value] of [['handlerFailures', 2079], ['latencySloAccepted', true], ['parallelHandlers', true], ['slowClientsIncluded', true]]) {
    const changed = fixture(); changed['concurrent-soak'][field] = value;
    assert.throws(() => checkEvidence(changed, digest));
  }
});

test('completion refuses every missing report and inconsistent platform', () => {
  for (const name of reports) {
    const missing = fixture(); delete missing[name];
    assert.throws(() => checkEvidence(missing, digest));
    if (name === 'selection') continue;
    for (const change of [{ platform: 'darwin' }, { architecture: 'x64' }]) {
      const changed = fixture(); Object.assign(changed[name], change);
      assert.throws(() => checkEvidence(changed, digest), name);
    }
  }
});

test('completion refuses failed gates, mixed generations and mismatched image evidence', () => {
  for (const [name, field, value] of [
    ['seed-bootstrap', 'exactNativeRegeneration', false], ['image-bootstrap', 'compilerCSha256', 'b'.repeat(64)],
    ['process', 'cases', 63], ['process', 'rustHostExecution', true], ['process', 'normalAndSanitized', false],
    ['process-admission', 'checks', 59], ['process-admission', 'executeDirectorySymlinkAndMissingRejected', false],
    ['tcp', 'manifestSha256', 'b'.repeat(64)], ['tcp', 'slowClientSanitizerVerified', false],
    ['selection', 'postFailureRecovery', false], ['selection', 'defaultRustHostRemoved', true],
    ['concurrent-soak', 'requests', 8319], ['concurrent-soak', 'elapsedMs', NaN],
    ['concurrent-soak', 'shutdownAndRebind', false], ['concurrent-soak', 'concurrentLoad', false],
    ['concurrent-soak', 'physicalResourceAcceptance', true], ['platform', 'expectedArchitecture', 'x64'],
  ]) {
    const changed = fixture(); changed[name][field] = value;
    assert.throws(() => checkEvidence(changed, digest), `${name}:${field}`);
  }
});

test('completion requires all optimized/sanitized profile combinations and actual sampled soak', () => {
  for (const change of [
    e => { e.tcp.queuedSlowClientEvidence.pop(); },
    e => { e.tcp.queuedSlowClientEvidence[1] = { ...e.tcp.queuedSlowClientEvidence[0] }; },
    e => { e.tcp.queuedSlowClientEvidence[0].healthyClosedMs = 3000; },
    e => { e['concurrent-soak'].samples.pop(); },
    e => { e['concurrent-soak'].samples[4].descriptors = 5; },
    e => { e.selection.staticSite.cleanExit = false; },
  ]) {
    const changed = fixture(); change(changed); assert.throws(() => checkEvidence(changed, digest));
  }
});
