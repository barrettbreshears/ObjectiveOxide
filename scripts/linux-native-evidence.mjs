import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { checkSamples, checkLatencyEvidence, checkKernelResources, checkResourceProbeIdentity, checkQueuedSlowRounds, checkQueuedShutdown, queuedSlowWorkload, workload } from './native-service-soak.mjs';
import { checkQueuedClientEvidence } from './native-tcp-smoke.mjs';
import { readCheckedFile as readEvidenceFile } from './checked-file-read.mjs';
import { parseUniqueJson } from './unique-json.mjs';
export { readEvidenceFile };

export const reports = Object.freeze(['platform', 'seed-bootstrap', 'image-bootstrap', 'process', 'process-admission', 'tcp', 'selection', 'concurrent-soak', 'queued-shutdown']);
const ciReports = Object.freeze({ platform: 'native-platform-preflight',
  'seed-bootstrap': 'native-c-seed-bootstrap-verification', 'image-bootstrap': 'native-bootstrap-verification',
  process: 'native-process-verification', 'process-admission': 'native-process-admission-verification',
  tcp: 'native-tcp-verification', selection: 'native-selection-verification',
  'concurrent-soak': 'native-service-concurrent-soak-verification', 'queued-shutdown': 'native-service-queued-shutdown-verification' });

export function evidencePaths(root, layout = 'runner') {
  assert.ok(['runner', 'ci'].includes(layout), 'unsupported evidence layout');
  root = resolve(root);
  return { image: join(root, layout === 'ci' ? 'native-compiler-image' : 'compiler-image'),
    reports: Object.fromEntries(reports.map(name => [name, join(root, layout === 'ci' ? ciReports[name] : name)])) };
}

export function checkEvidence(evidence, manifestSha256) {
  assert.match(manifestSha256, /^[a-f0-9]{64}$/);
  const platform = evidence.platform;
  assert.equal(platform.platform, 'linux');
  assert.ok(['x64', 'arm64'].includes(platform.architecture));
  assert.equal(platform.productionAccepted, false);
  assert.equal(platform.hostedRunnerAccepted, false);
  assert.ok(platform.expectedArchitecture === null || platform.expectedArchitecture === platform.architecture);
  for (const name of reports.filter(name => name !== 'platform')) {
    assert.equal(evidence[name].platform, 'linux', name);
    assert.equal(evidence[name].architecture, platform.architecture, name);
  }
  for (const name of ['seed-bootstrap', 'image-bootstrap']) {
    const report = evidence[name];
    for (const key of ['exactNativeRegeneration', 'exactNativeEntryRegeneration', 'exactNativeEntrySourceExecution', 'exactNestedImportExecution']) assert.equal(report[key], true, `${name}:${key}`);
    assert.equal(report.rustLauncherInvoked, false);
    assert.equal(report.physicalResourceAcceptance, false);
    assert.ok(['O1', 'O2'].some(optimization => Array.isArray(report.nativeBuildFlags)
      && report.nativeBuildFlags.length === 3
      && ['-std=c11', `-${optimization}`, '-B/usr/bin/'].every((flag, index) => report.nativeBuildFlags[index] === flag)),
    `${name}: invalid bootstrap build flags`);
  }
  assert.deepEqual(evidence['seed-bootstrap'].nativeBuildFlags, evidence['image-bootstrap'].nativeBuildFlags,
    'mixed bootstrap build policy');
  for (const key of ['compilerCSha256', 'driverCSha256', 'entryCSha256', 'backendSourceSha256']) {
    assert.match(evidence['seed-bootstrap'][key], /^[a-f0-9]{64}$/);
    assert.equal(evidence['seed-bootstrap'][key], evidence['image-bootstrap'][key], key);
  }
  const process = evidence.process, admission = evidence['process-admission'];
  for (const name of ['process', 'process-admission', 'selection', 'concurrent-soak', 'queued-shutdown']) {
    assert.equal(evidence[name].manifestSha256, manifestSha256, `${name}: mixed compiler image`);
  }
  assert.equal(process.cases, 64);
  assert.equal(process.normalAndSanitized, true);
  assert.equal(process.nativeCompiler, true);
  assert.equal(process.rustHostExecution, false);
  assert.equal(admission.checks, 60);
  assert.equal(admission.optimizedAndSanitized, true);
  assert.equal(admission.executeDirectorySymlinkAndMissingRejected, true);
  for (const report of [process, admission]) {
    assert.equal(report.imageIntegrityVerified, true);
    assert.equal(report.productionAccepted, false);
    assert.equal(report.checkExecRaceProtection, false);
  }
  const tcp = evidence.tcp;
  assert.equal(tcp.manifestSha256, manifestSha256);
  assert.equal(tcp.slowClientAbsoluteDeadlineRecoveryCases, 4);
  assert.equal(tcp.queuedSlowClientRecoveryCases, 4);
  assert.equal(tcp.slowClientSanitizerVerified, true);
  assert.equal(tcp.slowClientDefaultAndServiceProfilesVerified, true);
  assert.equal(tcp.sanitizerWireExecutionVerified, true);
  assert.equal(tcp.queuedSlowClientEvidence.length, 4);
  const combinations = new Set();
  for (const record of tcp.queuedSlowClientEvidence) {
    assert.equal(typeof record.sanitized, 'boolean');
    assert.equal(typeof record.serviceProfile, 'boolean');
    combinations.add(`${record.sanitized}:${record.serviceProfile}`);
    checkQueuedClientEvidence(record);
  }
  assert.equal(combinations.size, 4);
  const selection = evidence.selection;
  assert.deepEqual(selection.commands, ['bytecode', 'compile', 'lower', 'run', 'build', 'serve']);
  assert.deepEqual(selection.nativeFailures.map(record => record.command), ['compile', 'run', 'build']);
  for (const record of selection.nativeFailures) {
    assert.equal(record.exitCode, 1);
    assert.equal(record.exactNativeDiagnostic, true);
    assert.equal(record.existingProgramPreserved, true);
  }
  assert.equal(selection.cancellations.length, 4);
  const cancellations = new Set();
  for (const record of selection.cancellations) {
    assert.ok(['SIGINT', 'SIGTERM'].includes(record.signal));
    assert.equal(typeof record.activePartialRequest, 'boolean');
    cancellations.add(`${record.signal}:${record.activePartialRequest}`);
    assert.equal(record.exitCode, record.signal === 'SIGINT' ? 130 : 143);
    assert.ok(Number.isFinite(record.elapsedMs) && record.elapsedMs >= 0 && record.elapsedMs < 5000);
    assert.equal(record.immediateRebind, true);
    assert.equal(record.partialResponseBytes, record.activePartialRequest ? 25 : 0);
  }
  assert.equal(cancellations.size, 4);
  for (const key of ['nativeSelection', 'postFailureRecovery', 'pinnedDigestRejection', 'emptySelectionNoFallback', 'tamperedLauncherNotExecuted', 'unsupportedCommandNoFallback']) assert.equal(selection[key], true, key);
  assert.equal(selection.staticSite.exactHtmlAndCss, true);
  assert.equal(selection.exactTcpResponse, true);
  assert.equal(selection.staticSite.requests, 5);
  assert.equal(selection.staticSite.headLengthAndEmptyBody, true);
  assert.equal(selection.staticSite.postDenialRecovery, true);
  assert.equal(selection.staticSite.ungrantedAmbientFileDenied, true);
  assert.equal(selection.staticSite.cleanExit, true);
  assert.equal(selection.defaultRustHostRemoved, false);
  assert.equal(selection.checkExecRaceProtection, false);
  const soak = evidence['concurrent-soak'];
  const shutdown = evidence['queued-shutdown'];
  for (const report of [soak, shutdown]) {
    const configured = Object.hasOwn(report, 'descriptorLimitRequested');
    assert.equal(Object.hasOwn(report, 'descriptorLimitPolicy'), configured, 'incomplete descriptor limit metadata');
    if (configured) {
      assert.ok(Number.isSafeInteger(report.descriptorLimitRequested)
        && report.descriptorLimitRequested >= 16 && report.descriptorLimitRequested <= 1024,
      'invalid descriptor limit metadata');
      assert.equal(report.descriptorLimitPolicy, 'child-only-never-raise-inherited-soft-or-hard', 'unsupported descriptor limit policy');
    }
    checkSamples(report.samples, configured ? report.descriptorLimitRequested : null);
    const addressConfigured = Object.hasOwn(report, 'addressSpaceMiBRequested');
    assert.equal(Object.hasOwn(report, 'addressSpacePolicy'), addressConfigured, 'incomplete address-space metadata');
    if (addressConfigured) {
      assert.ok(Number.isSafeInteger(report.addressSpaceMiBRequested)
        && report.addressSpaceMiBRequested >= 64 && report.addressSpaceMiBRequested <= 4096,
      'invalid address-space limit metadata');
      assert.equal(report.addressSpacePolicy, 'linux-child-only-never-raise-inherited-soft-or-hard', 'unsupported address-space policy');
    }
    const cpuConfigured = Object.hasOwn(report, 'cpuSecondsRequested');
    assert.equal(Object.hasOwn(report, 'cpuLimitPolicy'), cpuConfigured, 'incomplete CPU limit metadata');
    assert.equal(Object.hasOwn(report, 'cpuEnforcement'), cpuConfigured, 'incomplete CPU enforcement metadata');
    if (cpuConfigured) {
      assert.ok(Number.isSafeInteger(report.cpuSecondsRequested)
        && report.cpuSecondsRequested >= 1 && report.cpuSecondsRequested <= 190, 'invalid CPU limit metadata');
      assert.equal(report.cpuLimitPolicy, 'child-only-never-raise-inherited-soft-or-hard', 'unsupported CPU limit policy');
      assert.equal(report.cpuEnforcement, 'kernel-rlimit-cpu', 'unsupported Linux CPU enforcement');
    }
  }
  assert.equal(shutdown.descriptorLimitRequested, soak.descriptorLimitRequested, 'mixed soak descriptor limits');
  assert.equal(shutdown.descriptorLimitPolicy, soak.descriptorLimitPolicy, 'mixed soak descriptor policies');
  assert.equal(shutdown.addressSpaceMiBRequested, soak.addressSpaceMiBRequested, 'mixed soak address-space limits');
  assert.equal(shutdown.addressSpacePolicy, soak.addressSpacePolicy, 'mixed soak address-space policies');
  assert.equal(shutdown.cpuSecondsRequested, soak.cpuSecondsRequested, 'mixed soak CPU limits');
  assert.equal(shutdown.cpuLimitPolicy, soak.cpuLimitPolicy, 'mixed soak CPU policies');
  assert.equal(shutdown.cpuEnforcement, soak.cpuEnforcement, 'mixed soak CPU enforcement');
  assert.equal(soak.requests, workload.batch * (workload.batches + 1));
  assert.equal(soak.handlerFailures, soak.requests / 4);
  assert.ok(Number.isFinite(soak.elapsedMs) && soak.elapsedMs >= workload.minimumMs);
  assert.equal(soak.concurrentLoad, true);
  assert.equal(soak.concurrentClients, 8);
  assert.equal(soak.shutdownAndRebind, true);
  for (const field of ['latencySloAccepted', 'parallelHandlers', 'slowClientsIncluded']) assert.equal(soak[field], false);
  checkQueuedSlowRounds(shutdown.queuedSlowRounds);
  checkQueuedShutdown(shutdown.queuedShutdown);
  assert.equal(shutdown.requests, soak.requests);
  assert.equal(shutdown.handlerFailures, soak.handlerFailures);
  assert.equal(shutdown.acceptedConnections, shutdown.requests + queuedSlowWorkload.rounds * queuedSlowWorkload.peers + 1);
  assert.ok(Number.isFinite(shutdown.elapsedMs) && shutdown.elapsedMs >= workload.minimumMs);
  assert.equal(shutdown.concurrentLoad, true);
  assert.equal(shutdown.concurrentClients, 8);
  assert.equal(shutdown.peakClientSockets, 12);
  assert.equal(shutdown.slowClientsIncluded, true);
  assert.equal(shutdown.shutdownAndRebind, true);
  assert.equal(shutdown.sanitizerMeasured, false);
  assert.deepEqual(shutdown.queuedSlowWorkload, queuedSlowWorkload);
  for (const field of ['fixtureSha256', 'cSha256']) {
    assert.match(soak[field], /^[a-f0-9]{64}$/);
    assert.equal(shutdown[field], soak[field], 'mixed soak snapshot: ' + field);
  }
  assert.ok(soak.sourceHashes && Object.keys(soak.sourceHashes).length > 0);
  for (const digest of Object.values(soak.sourceHashes)) assert.match(digest, /^[a-f0-9]{64}$/);
  assert.deepEqual(shutdown.sourceHashes, soak.sourceHashes, 'mixed soak source grants');
  for (const field of ['latencySloAccepted', 'parallelHandlers']) assert.equal(shutdown[field], false);
  for (const report of [soak, shutdown]) {
    assert.ok(Object.hasOwn(report, 'requestLatencySamples'), 'raw request latency samples required');
    assert.ok(Object.hasOwn(report, 'requestLatencyTails'), 'request latency tail summaries required');
    checkLatencyEvidence(report);
    assert.equal(report.kernelPeakMeasured, true, 'lifetime kernel peak required');
    checkResourceProbeIdentity(report.resourceProbe);
    const resources = checkKernelResources(`native-resource ${JSON.stringify(report.kernelResources)}\n`);
    assert.ok(resources.elapsedNanoseconds >= report.elapsedMs * 1000000, 'kernel measurement does not cover soak duration');
  }
  assert.equal(shutdown.resourceProbe.sourceSha256, soak.resourceProbe.sourceSha256, 'mixed resource probe source');
  for (const report of [tcp, soak, shutdown]) {
    assert.equal(report.rustLauncherInvoked, false);
    assert.equal(report.physicalResourceAcceptance, false);
    assert.equal(report.productionListenerMigrated, false);
  }
  return { kind: 'linux-native-run-completion', formatVersion: 7, platform: 'linux',
    architecture: platform.architecture, manifestSha256, reports: [...reports],
    resourceProbeSourceSha256: soak.resourceProbe.sourceSha256,
    resourceProbeBinarySha256: { 'concurrent-soak': soak.resourceProbe.binarySha256,
      'queued-shutdown': shutdown.resourceProbe.binarySha256 },
    gateSequenceCompleted: true, hostedRunnerAccepted: false, productionAccepted: false };
}

export function createEvidenceReceipt(reportBytes, manifestSha256) {
  assert.deepEqual(Object.keys(reportBytes).sort(), [...reports].sort(), 'exact report snapshot set required');
  const evidence = {}, reportSha256 = {};
  for (const name of reports) {
    const bytes = reportBytes[name];
    assert.ok(Buffer.isBuffer(bytes) && bytes.length > 0 && bytes.length <= 2 * 1024 * 1024,
      `invalid report snapshot: ${name}`);
    evidence[name] = parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
    reportSha256[name] = createHash('sha256').update(bytes).digest('hex');
  }
  return { ...checkEvidence(evidence, manifestSha256), formatVersion: 8, reportSha256 };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.ok(process.argv.length === 3 || (process.argv.length === 4 && process.argv[3] === '--ci'),
    'usage: linux-native-evidence.mjs <evidence-directory> [--ci]');
  const root = resolve(process.argv[2]);
  const paths = evidencePaths(root, process.argv[3] === '--ci' ? 'ci' : 'runner');
  const image = paths.image;
  const manifest = verifyCompilerImage(image);
  const manifestSha256 = createHash('sha256').update(readEvidenceFile(join(image, 'manifest.json'), 2 * 1024 * 1024)).digest('hex');
  const reportBytes = {};
  for (const name of reports) {
    reportBytes[name] = readEvidenceFile(`${paths.reports[name]}.json`, 2 * 1024 * 1024);
    if (name !== 'platform') assert.equal(readEvidenceFile(`${paths.reports[name]}.err`, 0).length, 0);
  }
  const receipt = createEvidenceReceipt(reportBytes, manifestSha256);
  assert.equal(receipt.architecture, manifest.architecture);
  process.stdout.write(`${JSON.stringify(receipt, null, 2)}\n`);
}
