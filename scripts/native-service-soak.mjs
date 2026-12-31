import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { createConnection, createServer } from 'node:net';
import { fileURLToPath } from 'node:url';
import { setTimeout as delay } from 'node:timers/promises';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';
import { checkSlowClientEvidence, checkQueuedClientEvidence } from './native-tcp-smoke.mjs';
import { parseResourceReport } from './native-resource-report.mjs';

export function requireSilentSoakPeer(socket) {
  const data = bytes => {
    if (Buffer.isBuffer(bytes) && bytes.length === 0) return;
    socket.off('data', data);
    socket.destroy(new Error('unexpected slow-peer response'));
  };
  socket.on('data', data);
  socket.once('close', () => socket.off('data', data));
}

export function readSoakResponse(socket, maximumBytes) {
  assert.ok(Number.isSafeInteger(maximumBytes) && maximumBytes >= 0 && maximumBytes <= 65536,
    'invalid soak response byte limit');
  return new Promise((resolve, reject) => {
    const chunks = [];
    let size = 0, settled = false;
    const finish = (error, value) => {
      if (settled) return;
      settled = true;
      socket.setTimeout(0);
      socket.off('data', data); socket.off('end', end);
      socket.off('error', failed); socket.off('close', closed);
      if (error) { reject(error); socket.destroy(); }
      else resolve(value);
    };
    const failed = error => finish(error);
    const closed = () => finish(new Error('connection closed before response EOF'));
    const end = () => finish(null, Buffer.concat(chunks, size).toString('utf8'));
    const data = bytes => {
      if (!Buffer.isBuffer(bytes) || bytes.length > maximumBytes - size) {
        finish(new Error('soak response byte limit exceeded')); return;
      }
      size += bytes.length;
      if (bytes.length) chunks.push(Buffer.from(bytes));
    };
    socket.on('data', data); socket.once('end', end);
    socket.once('error', failed); socket.once('close', closed);
    socket.setTimeout(10000, () => finish(new Error('request timeout')));
  });
}

export function checkKernelResources(stderr) {
  const report = parseResourceReport(stderr);
  assert.equal(report.exitCode, 0);
  assert.equal(report.signal, 0);
  assert.equal(report.timedOut, false);
  assert.ok(report.elapsedNanoseconds >= workload.minimumMs * 1000000, 'kernel measurement must cover sustained service');
  assert.ok(report.peakResidentBytes <= limits.rssKiB * 1024, 'kernel peak RSS exceeded soak limit');
  return report;
}

export const limits = Object.freeze({ rssKiB: 131072, growthKiB: 16384, descriptorGrowth: 0 });
export const workload = Object.freeze({ batch: 128, batches: 64, pauseMs: 500, minimumMs: 30000 });
export const concurrentClients = 8;
export const resourceProbeCompiler = '/usr/bin/cc';
export const resourceProbeFlags = Object.freeze(['-std=c11', '-O2', '-Wall', '-Wextra', '-Werror']);
export function checkResourceProbeIdentity(identity) {
  assert.ok(identity && typeof identity === 'object' && !Array.isArray(identity), 'resource probe identity required');
  assert.deepEqual(Object.keys(identity).sort(), ['binarySha256', 'compiler', 'flags', 'sourceSha256']);
  for (const field of ['sourceSha256', 'binarySha256']) assert.match(identity[field], /^[a-f0-9]{64}$/);
  assert.equal(identity.compiler, resourceProbeCompiler);
  assert.deepEqual(identity.flags, resourceProbeFlags);
}
export const slowClientWorkload = Object.freeze({ rounds: 32, intervalMs: 100, timeoutMs: 1000 });
export const queuedSlowWorkload = Object.freeze({ rounds: 8, peers: 4, batchStride: 8,
  intervalMs: slowClientWorkload.intervalMs, timeoutMs: slowClientWorkload.timeoutMs });
export function checkQueuedShutdown(evidence) {
  assert.equal(evidence.connectedClients, queuedSlowWorkload.peers + concurrentClients);
  assert.equal(evidence.closedClients, evidence.connectedClients);
  assert.equal(evidence.responseBytes, 0, 'queued shutdown must not serve a new request');
  assert.equal(evidence.signal, 'SIGTERM');
  assert.ok(Number.isFinite(evidence.elapsedMs) && evidence.elapsedMs >= 0 && evidence.elapsedMs < 2500,
    'queued shutdown exceeded bounded drain window');
  assert.equal(evidence.activeConnectionsAccepted, 1);
  assert.ok(Number.isFinite(evidence.processReapedMs) && evidence.processReapedMs >= 0 && evidence.processReapedMs < 3000,
    'queued shutdown child reap exceeded bounded window');
}

async function stopWithQueuedClients(port, child) {
  const clients = [];
  let signaledAt;
  try {
    for (let i = 0; i < queuedSlowWorkload.peers + concurrentClients; i++) {
      const socket = createConnection({ host: '127.0.0.1', port });
      const client = { socket, responseBytes: 0, closed: false };
      clients.push(client);
      const connected = new Promise((resolve, reject) => { socket.once('connect', resolve); socket.once('error', reject); });
      client.finished = new Promise((resolve, reject) => {
        socket.on('data', bytes => { client.responseBytes += bytes.length; });
        socket.on('error', error => { if (!['ECONNRESET', 'EPIPE'].includes(error.code)) reject(error); });
        socket.once('end', () => socket.end());
        socket.once('close', () => { client.closed = true; clearInterval(client.interval); clearTimeout(client.watchdog); resolve(); });
      }).then(() => ({}), error => ({ error }));
      client.watchdog = setTimeout(() => socket.destroy(new Error('queued shutdown client timed out')), 5000);
      await connected;
      if (i < queuedSlowWorkload.peers) {
        socket.write('GET / HTTP/1.1\r\nHost:');
        client.interval = setInterval(() => socket.write('x'), slowClientWorkload.intervalMs);
      } else socket.end('GET / HTTP/1.1\r\nHost:x\r\n\r\n');
    }
    await delay(200);
    signaledAt = performance.now();
    assert.equal(child.kill('SIGTERM'), true);
    for (const client of clients) { const result = await client.finished; if (result.error) throw result.error; }
    return { connectedClients: clients.length, closedClients: clients.filter(client => client.closed).length,
      responseBytes: clients.reduce((sum, client) => sum + client.responseBytes, 0), signal: 'SIGTERM',
      elapsedMs: performance.now() - signaledAt };
  } finally {
    for (const client of clients) { clearInterval(client.interval); clearTimeout(client.watchdog); client.socket.destroy(); }
    for (const client of clients) await client.finished;
  }
}
export function checkQueuedSlowRounds(rounds) {
  assert.equal(rounds.length, queuedSlowWorkload.rounds, 'every queued slow-client cohort required');
  for (const [index, round] of rounds.entries()) {
    assert.equal(round.batch, index * queuedSlowWorkload.batchStride + 1);
    assert.equal(round.peers.length, queuedSlowWorkload.peers);
    let previous = 0;
    for (const peer of round.peers) {
      assert.ok(Number.isFinite(peer.elapsedMs) && peer.elapsedMs >= previous);
      assert.ok(Array.isArray(peer.writes) && peer.writes.every((time, i) =>
        Number.isFinite(time) && time >= 0 && time <= peer.elapsedMs && (i === 0 || time >= peer.writes[i - 1])));
      checkSlowClientEvidence({ elapsedMs: peer.elapsedMs - previous, responseBytes: peer.responseBytes,
        writes: peer.writes.filter(time => time >= previous).map(time => time - previous) });
      previous = peer.elapsedMs;
    }
    assert.ok(Number.isFinite(round.queuedAtMs) && round.queuedAtMs >= 0 &&
      round.queuedAtMs + 100 <= round.peers[0].elapsedMs, 'healthy client did not overlap the first slow peer');
    checkQueuedClientEvidence({ queuedAtMs: round.queuedAtMs, slowClosedMs: previous, healthyClosedMs: round.healthyClosedMs });
    assert.equal(round.healthyRequests, workload.batch);
  }
}
export function checkSlowRounds(rounds) {
  assert.equal(rounds.length, slowClientWorkload.rounds, 'every slow-client round required');
  for (const [index, round] of rounds.entries()) {
    assert.equal(round.batch, index * 2 + 1, 'missing or out-of-order slow-client round');
    checkSlowClientEvidence(round);
    checkQueuedClientEvidence({ queuedAtMs: round.queuedAtMs, slowClosedMs: round.elapsedMs, healthyClosedMs: round.healthyClosedMs });
    assert.equal(round.healthyRequests, workload.batch, 'incomplete healthy workload during slow-client round');
  }
}
export function summarizeLatencies(values) {
  assert.ok(Array.isArray(values) && values.length > 0, 'latency evidence must not be empty');
  for (const value of values) assert.ok(Number.isFinite(value) && value >= 0, 'invalid latency evidence');
  const sorted = values.toSorted((a, b) => a - b);
  const rounded = value => Number(value.toFixed(3));
  // Nearest-rank percentiles include connection setup, queueing and response EOF.
  const percentile = fraction => rounded(sorted[Math.ceil(sorted.length * fraction) - 1]);
  return { requests: sorted.length, minMs: rounded(sorted[0]), p50Ms: percentile(0.5),
    p95Ms: percentile(0.95), p99Ms: percentile(0.99), maxMs: rounded(sorted.at(-1)) };
}
export function summarizeLatencyTail(values) {
  const summary = summarizeLatencies(values);
  const sorted = values.toSorted((a, b) => a - b);
  return { requests: summary.requests,
    p999Ms: Number(sorted[Math.ceil(sorted.length * 0.999) - 1].toFixed(3)),
    over100Ms: values.filter(value => value > 100).length,
    over1000Ms: values.filter(value => value > 1000).length,
    over2500Ms: values.filter(value => value > 2500).length };
}
export function checkLatencyEvidence(report) {
  const categories = ['healthy', 'notFound', 'badRequest', 'handlerFailure'];
  const fields = ['minMs', 'p50Ms', 'p95Ms', 'p99Ms', 'maxMs'];
  assert.ok(Number.isSafeInteger(report.requests) && report.requests > 0 && report.requests % 4 === 0);
  const count = report.requests / 4;
  const exactKeys = (value, keys) => assert.deepEqual(Object.keys(value).sort(), [...keys].sort());
  exactKeys(report.requestLatencies, categories);
  const hasTails = Object.hasOwn(report, 'requestLatencyTails');
  if (hasTails) exactKeys(report.requestLatencyTails, categories);
  const hasSamples = Object.hasOwn(report, 'requestLatencySamples');
  if (hasSamples) {
    assert.ok(hasTails, 'raw latency evidence requires tail summaries');
    exactKeys(report.requestLatencySamples, categories);
  }
  for (const category of categories) {
    const summary = report.requestLatencies[category];
    exactKeys(summary, ['requests', ...fields]);
    assert.equal(summary.requests, count, 'incomplete latency category');
    let previous = 0;
    for (const field of fields) {
      assert.ok(Number.isFinite(summary[field]) && summary[field] >= previous, 'invalid latency percentile order');
      previous = summary[field];
    }
    if (hasSamples) {
      const samples = report.requestLatencySamples[category];
      assert.ok(Array.isArray(samples) && samples.length === count, 'incomplete raw latency samples');
      assert.deepEqual(summary, summarizeLatencies(samples), 'latency summary does not match raw samples');
      assert.deepEqual(report.requestLatencyTails[category], summarizeLatencyTail(samples),
        'latency tail does not match raw samples');
    }
    if (!hasTails) continue;
    const tail = report.requestLatencyTails[category];
    exactKeys(tail, ['requests', 'p999Ms', 'over100Ms', 'over1000Ms', 'over2500Ms']);
    assert.equal(tail.requests, count);
    assert.ok(Number.isFinite(tail.p999Ms) && tail.p999Ms >= summary.p99Ms && tail.p999Ms <= summary.maxMs);
    let priorCount = count;
    for (const threshold of [100, 1000, 2500]) {
      const exceeded = tail[`over${threshold}Ms`];
      assert.ok(Number.isSafeInteger(exceeded) && exceeded >= 0 && exceeded <= priorCount, 'invalid latency tail count');
      priorCount = exceeded;
      // Displayed milliseconds are rounded to 0.001; counts use raw durations.
      for (const [field, rank] of [['minMs', 1], ['p50Ms', Math.ceil(count * 0.5)],
        ['p95Ms', Math.ceil(count * 0.95)], ['p99Ms', Math.ceil(count * 0.99)],
        ['p999Ms', Math.ceil(count * 0.999)], ['maxMs', count]]) {
        const value = field === 'p999Ms' ? tail[field] : summary[field];
        assert.ok(exceeded > count - rank ? value + 0.0005 >= threshold : value <= threshold + 0.0005,
          'latency percentile contradicts tail count');
      }
    }
  }
}
export async function runSoakPhase(phase, operation) {
  try { return await operation(); }
  catch (cause) { throw new Error(`service soak failed during ${phase}`, { cause }); }
}
export async function runRequestBatch(count, concurrency, exchange) {
  assert.ok(Number.isSafeInteger(count) && count > 0 && count <= 4096);
  assert.ok(Number.isSafeInteger(concurrency) && concurrency > 0 && concurrency <= 32);
  let next = 0, failed = false, failure;
  const worker = async () => {
    while (!failed && next < count) {
      const index = next++;
      try { await exchange(index); }
      catch (error) { if (!failed) failure = error; failed = true; }
    }
  };
  // Settle active exchanges before returning failure to the socket/process cleanup.
  await Promise.all(Array.from({ length: Math.min(count, concurrency) }, worker));
  if (failed) throw failure;
}
export function parseRss(output) {
  assert.match(output.trim(), /^[1-9][0-9]*$/, 'missing or invalid process RSS');
  const value = Number(output.trim());
  assert.ok(Number.isSafeInteger(value));
  return value;
}
export function parseDescriptors(output) {
  const descriptors = output.split('\n').filter(line => /^f[0-9]+$/.test(line));
  assert.ok(descriptors.length >= 3, 'missing numeric descriptor evidence');
  assert.equal(new Set(descriptors).size, descriptors.length, 'duplicate descriptor evidence');
  return descriptors.length;
}
export function checkSamples(samples, descriptorLimit = null) {
  assert.ok(descriptorLimit === null || (Number.isSafeInteger(descriptorLimit)
    && descriptorLimit >= 16 && descriptorLimit <= 1024), 'invalid descriptor limit');
  assert.equal(samples.length, workload.batches + 1, 'warmup and every workload sample required');
  for (const [index, sample] of samples.entries()) {
    assert.equal(sample.requests, (index + 1) * workload.batch, 'missing or out-of-order workload sample');
    assert.ok(Number.isSafeInteger(sample.rssKiB) && sample.rssKiB > 0);
    assert.ok(Number.isSafeInteger(sample.descriptors) && sample.descriptors >= 3);
    if (descriptorLimit !== null) assert.ok(sample.descriptors <= descriptorLimit, 'sample exceeds requested descriptor limit');
    assert.ok(sample.rssKiB <= limits.rssKiB, 'RSS ceiling exceeded');
    assert.ok(sample.rssKiB - samples[0].rssKiB <= limits.growthKiB, 'post-warmup RSS growth exceeded');
    assert.ok(sample.descriptors - samples[0].descriptors <= limits.descriptorGrowth, 'descriptor growth detected');
  }
}

const modules = ['http-server', 'http-transport', 'http-application', 'http-request-framing',
  'http-body-framing', 'http-host', 'http-response-framing', 'http-router', 'http-header-fields',
  'http-media-type', 'http-form', 'http-url-encoding', 'http-legacy-url', 'http-public-response',
  'http-public-request', 'json-string-codec'];
const source = `import "runtime/http-server.oox";
fn health(request: &HttpApplicationRequest, response: &mut HttpApplicationResponse) { response.body = "ok"; }
fn broken(request: &HttpApplicationRequest, response: &mut HttpApplicationResponse) { response.body = "private"; Runtime.fail("private diagnostic"); }
fn main() {
 let router = HttpRouter routes: 2 target: 128 handler: 32 bytes: 256;
 [router bind: "GET" path: "/" callback: health];
 [router bind: "GET" path: "/broken" callback: broken];
 let application = HttpApplication router: router body: 1024 headers: 4 head: 256;
 let transport = HttpTransport body: 1024 headers: 4 head: 256 line: 128;
 let server = HttpServer application: application transport: transport;
 println(Tcp.port());
 let result = [server run: 0 idle: 0];
 println(result.accepted); println(result.written); println(result.failed);
 println(result.handlerFailures); println(result.error); println(result.reason);
}
`;
const wire = (status, reason, body = '') => `HTTP/1.1 ${status} ${reason}\r\nContent-Length: ${Buffer.byteLength(body)}\r\nConnection: close\r\n\r\n${body}`;
const cases = [
  ['GET / HTTP/1.1\r\nHost:x\r\n\r\n', wire(200, 'OK', 'ok')],
  ['GET /missing HTTP/1.1\r\nHost:x\r\n\r\n', wire(404, 'Not Found')],
  ['GET / HTTP/1.1\r\nHost:x\r\nHost:y\r\n\r\n', wire(400, 'Bad Request')],
  ['GET /broken HTTP/1.1\r\nHost:x\r\n\r\n', wire(500, 'Internal Server Error')],
];

export async function verifyServiceSoak(imageDirectory, { concurrent = false, slowClients = false, queuedSlowClients = false, queuedShutdown = false, peakResources = false, descriptorLimit = null, addressSpaceMiB = null, cpuSeconds = null } = {}) {
  assert.equal(typeof peakResources, 'boolean');
  assert.ok(descriptorLimit === null || (Number.isSafeInteger(descriptorLimit)
    && descriptorLimit >= 16 && descriptorLimit <= 1024), 'invalid descriptor limit');
  assert.ok(descriptorLimit === null || peakResources, 'descriptor limit requires resource probe');
  assert.ok(addressSpaceMiB === null || (Number.isSafeInteger(addressSpaceMiB)
    && addressSpaceMiB >= 64 && addressSpaceMiB <= 4096), 'invalid address-space limit');
  assert.ok(addressSpaceMiB === null || peakResources, 'address-space limit requires resource probe');
  assert.ok(addressSpaceMiB === null || process.platform === 'linux', 'address-space limit requires Linux');
  assert.ok(cpuSeconds === null || (Number.isSafeInteger(cpuSeconds)
    && cpuSeconds >= 1 && cpuSeconds <= 190), 'invalid CPU limit');
  assert.ok(cpuSeconds === null || peakResources, 'CPU limit requires resource probe');
  assert.equal(typeof concurrent, 'boolean');
  assert.equal(typeof slowClients, 'boolean');
  assert.equal(typeof queuedSlowClients, 'boolean');
  assert.equal(typeof queuedShutdown, 'boolean');
  assert.ok(!queuedShutdown || queuedSlowClients, 'queued shutdown requires queued slow-client mode');
  assert.ok(!queuedSlowClients || slowClients, 'queued slow-client soak requires slow-client mode');
  assert.ok(!slowClients || concurrent, 'slow-client soak requires concurrent workload');
  const concurrency = concurrent ? concurrentClients : 1;
  assert.ok(['darwin', 'linux'].includes(process.platform), 'RSS sampling supports macOS/Linux only');
  const image = resolve(imageDirectory);
  const manifest = verifyCompilerImage(image);
  const manifestSha256 = createHash('sha256').update(readFileSync(join(image, 'manifest.json'))).digest('hex');
  for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)),
    readFileSync(new URL('../' + path, import.meta.url)), 'stale compiler image: ' + path);
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-service-soak-'));
  const env = { PATH: '/usr/bin:/bin' };
  const hash = bytes => createHash('sha256').update(bytes).digest('hex');
  const run = (command, args) => {
    const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stderr.length, 0, result.stderr.toString());
    return result.stdout;
  };
  let child, closed, timer, servicePid, peakClientSockets = 0;
  const sockets = new Set();
  try {
    const grants = [], sourceHashes = {};
    for (const name of modules) {
      const logical = `runtime/${name}.oox`;
      const content = readFileSync(new URL('../' + logical, import.meta.url));
      const locator = join(scratch, name + '.oox');
      writeFileSync(locator, content);
      sourceHashes[logical] = hash(content);
      grants.push('--source', logical, locator);
    }
    const input = join(scratch, 'soak.oox');
    writeFileSync(input, source);
    const c = run(join(image, manifest.commandEntrypoint), ['compile', input, '--resource-profile', 'compiler', ...grants]);
    const cPath = join(scratch, 'soak.c'), program = join(scratch, 'soak');
    writeFileSync(cPath, c);
    run('/usr/bin/cc', ['-std=c11', '-O2', cPath, '-o', program]);
    const args = ['--resource-profile', 'service', '--listen', '127.0.0.1:0', String(slowClients ? slowClientWorkload.timeoutMs : 5000)];
    const probe = join(scratch, 'resource-probe');
    let resourceProbe;
    if (peakResources) {
      const probeSource = readFileSync(new URL('./native-resource-probe.c', import.meta.url));
      const probeSourcePath = join(scratch, 'resource-probe.c');
      writeFileSync(probeSourcePath, probeSource);
      run(resourceProbeCompiler, [...resourceProbeFlags, probeSourcePath, '-o', probe]);
      resourceProbe = { sourceSha256: hash(probeSource), binarySha256: hash(readFileSync(probe)),
        compiler: resourceProbeCompiler, flags: [...resourceProbeFlags] };
      checkResourceProbeIdentity(resourceProbe);
    }
    const probeArgs = [...(descriptorLimit === null ? [] : ['--fd-limit', String(descriptorLimit)]),
      ...(addressSpaceMiB === null ? [] : ['--address-space-mib', String(addressSpaceMiB)]),
      ...(cpuSeconds === null ? [] : ['--cpu-seconds', String(cpuSeconds)]), '--pid-fd-3', program, ...args];
    child = spawn(peakResources ? probe : program, peakResources ? probeArgs : args,
      { cwd: scratch, env, stdio: peakResources ? ['ignore', 'pipe', 'pipe', 'pipe'] : ['ignore', 'pipe', 'pipe'] });
    let stdout = '', stderr = '';
    child.stdout.on('data', bytes => { stdout += bytes; });
    child.stderr.on('data', bytes => { stderr += bytes; });
    closed = new Promise((resolve, reject) => { child.once('error', reject); child.once('close', (status, signal) => resolve({ status, signal })); });
    timer = setTimeout(() => child.kill('SIGKILL'), 240000);
    servicePid = child.pid;
    if (peakResources) {
      const pidText = await new Promise((resolve, reject) => {
        let text = '';
        child.stdio[3].on('data', bytes => { text += bytes; });
        child.stdio[3].once('end', () => resolve(text));
        child.stdio[3].once('error', reject);
      });
      assert.match(pidText, /^[1-9][0-9]*\n$/);
      servicePid = Number(pidText.trim());
      assert.ok(Number.isSafeInteger(servicePid) && servicePid !== child.pid);
    }
    const port = await new Promise((resolve, reject) => {
      const readPort = () => {
        if (!stdout.includes('\n')) return;
        const line = stdout.split('\n')[0];
        if (/^[0-9]+$/.test(line) && Number(line) > 0 && Number(line) <= 65535) resolve(Number(line));
        else reject(new Error('invalid listener port: ' + stdout));
      };
      child.stdout.on('data', readPort);
      readPort();
      closed.then(() => reject(new Error('listener exited: ' + stderr)), reject);
    });
    let requests = 0;
    const latencies = cases.map(() => []);
    const batch = (onConnect = () => {}) => runRequestBatch(workload.batch, concurrency, async i => {
      const caseIndex = i % cases.length;
      const [request, expected] = cases[caseIndex];
      const requestStarted = performance.now();
      const socket = createConnection({ host: '127.0.0.1', port });
      sockets.add(socket);
      peakClientSockets = Math.max(peakClientSockets, sockets.size);
      try {
        const response = readSoakResponse(socket, Buffer.byteLength(expected));
        socket.once('connect', () => { onConnect(performance.now()); socket.end(request); });
        const received = await response;
        const latencyMs = performance.now() - requestStarted;
        assert.equal(received, expected, 'wire mismatch at request ' + requests);
        latencies[caseIndex].push(latencyMs);
        requests++;
      } catch (cause) {
        throw new Error(`request ${i + 1} in batch failed`, { cause });
      } finally { socket.destroy(); sockets.delete(socket); }
    });
    const sample = () => ({ requests, rssKiB: parseRss(run(process.platform === 'darwin' ? '/bin/ps' : '/usr/bin/ps', ['-o', 'rss=', '-p', String(servicePid)]).toString()),
      descriptors: process.platform === 'linux' ? readdirSync(`/proc/${servicePid}/fd`).length :
        parseDescriptors(run('/usr/sbin/lsof', ['-a', '-p', String(servicePid), '-F', 'f']).toString()) });
    const slowRounds = [];
    const queuedSlowRounds = [];
    const queuedSlowBatch = async batchIndex => {
      const started = performance.now(), before = requests;
      const peers = [];
      let healthy, queuedAtMs, healthyClosedMs;
      try {
        for (let i = 0; i < queuedSlowWorkload.peers; i++) {
          const socket = createConnection({ host: '127.0.0.1', port });
          sockets.add(socket);
          const peer = { socket, writes: [] };
          peers.push(peer);
          const connected = new Promise((resolve, reject) => { socket.once('connect', resolve); socket.once('error', reject); });
          peer.finished = new Promise((resolve, reject) => {
            requireSilentSoakPeer(socket);
            socket.once('error', reject);
            socket.once('end', () => socket.end());
            socket.once('close', () => { peer.elapsedMs = performance.now() - started; resolve(); });
          }).then(() => ({}), error => ({ error }));
          peer.watchdog = setTimeout(() => socket.destroy(new Error('queued slow-peer deadline exceeded')), 12000);
          await connected;
          const write = () => { peer.writes.push(performance.now() - started); socket.write(peer.writes.length === 1 ? 'GET / HTTP/1.1\r\nHost:' : 'x'); };
          write(); peer.interval = setInterval(write, slowClientWorkload.intervalMs);
          socket.once('close', () => { clearInterval(peer.interval); clearTimeout(peer.watchdog); });
        }
        await delay(200);
        healthy = batch(time => { queuedAtMs ??= time - started; })
          .then(() => { healthyClosedMs = performance.now() - started; return {}; }, error => ({ error }));
        for (const [index, peer] of peers.entries()) {
          const result = await peer.finished;
          if (result.error) throw new Error(`queued slow peer ${index + 1} failed`, { cause: result.error });
        }
        const result = await healthy;
        if (result.error) throw result.error;
        queuedSlowRounds.push({ batch: batchIndex, queuedAtMs, healthyClosedMs, healthyRequests: requests - before,
          peers: peers.map(peer => ({ elapsedMs: peer.elapsedMs, writes: peer.writes, responseBytes: 0 })) });
      } finally {
        for (const peer of peers) {
          clearInterval(peer.interval); clearTimeout(peer.watchdog);
          peer.socket.destroy(); sockets.delete(peer.socket);
        }
        for (const peer of peers) await peer.finished;
        if (healthy) await healthy;
      }
    };
    const slowBatch = async batchIndex => {
      const socket = createConnection({ host: '127.0.0.1', port });
      sockets.add(socket);
      let interval, watchdog, healthy, elapsedMs, queuedAtMs, healthyClosedMs;
      const writes = [];
      const started = performance.now();
      const before = requests;
      const finished = new Promise((resolve, reject) => {
        requireSilentSoakPeer(socket);
        socket.once('error', reject);
        socket.once('end', () => socket.end());
        socket.once('close', () => { elapsedMs = performance.now() - started; resolve(); });
        socket.once('connect', () => {
          const write = () => { writes.push(performance.now() - started); socket.write(writes.length === 1 ? 'GET / HTTP/1.1\r\nHost:' : 'x'); };
          write(); interval = setInterval(write, slowClientWorkload.intervalMs);
        });
        watchdog = setTimeout(() => socket.destroy(new Error('slow-client round deadline exceeded')), 3000);
      }).then(() => ({}), error => ({ error }));
      try {
        await delay(200);
        healthy = batch(time => { queuedAtMs ??= time - started; })
          .then(() => { healthyClosedMs = performance.now() - started; return {}; }, error => ({ error }));
        const slowResult = await finished;
        if (slowResult.error) throw slowResult.error;
        clearInterval(interval); clearTimeout(watchdog);
        const result = await healthy;
        if (result.error) throw result.error;
        const round = { batch: batchIndex, elapsedMs, queuedAtMs, healthyClosedMs, writes,
          responseBytes: 0, healthyRequests: requests - before };
        slowRounds.push(round);
      } finally {
        clearInterval(interval); clearTimeout(watchdog);
        socket.destroy(); sockets.delete(socket);
        await finished;
        if (healthy) await healthy;
      }
    };
    const started = performance.now();
    await runSoakPhase('warmup', batch);
    const samples = [sample()];
    for (let i = 0; i < workload.batches; i++) {
      await delay(workload.pauseMs);
      const batchIndex = i + 1;
      if (queuedSlowClients && i % queuedSlowWorkload.batchStride === 0) {
        await runSoakPhase(`queued slow-client batch ${batchIndex}`, () => queuedSlowBatch(batchIndex));
      } else if (slowClients && !queuedSlowClients && i % 2 === 0) {
        await runSoakPhase(`slow-client batch ${batchIndex}`, () => slowBatch(batchIndex));
      } else await runSoakPhase(`request batch ${batchIndex}`, batch);
      samples.push(sample());
    }
    checkSamples(samples, descriptorLimit);
    if (queuedSlowClients) checkQueuedSlowRounds(queuedSlowRounds);
    else if (slowClients) checkSlowRounds(slowRounds);
    const slowFailures = slowRounds.length + queuedSlowRounds.length * queuedSlowWorkload.peers;
    assert.equal(peakClientSockets, concurrency + (queuedSlowClients ? queuedSlowWorkload.peers : slowClients ? 1 : 0), 'requested client concurrency was not exercised');
    const elapsedMs = Math.round(performance.now() - started);
    assert.ok(elapsedMs >= workload.minimumMs, 'sustained duration not reached');
    const requestLatencies = Object.fromEntries(['healthy', 'notFound', 'badRequest', 'handlerFailure'].map((name, index) => {
      assert.equal(latencies[index].length, requests / cases.length, 'incomplete per-case latency evidence');
      return [name, summarizeLatencies(latencies[index])];
    }));
    const requestLatencyTails = Object.fromEntries(['healthy', 'notFound', 'badRequest', 'handlerFailure']
      .map((name, index) => [name, summarizeLatencyTail(latencies[index])]));
    const requestLatencySamples = Object.fromEntries(['healthy', 'notFound', 'badRequest', 'handlerFailure']
      .map((name, index) => [name, latencies[index]]));
    let shutdownEvidence;
    const shutdownStarted = performance.now();
    if (queuedShutdown) shutdownEvidence = await runSoakPhase('queued shutdown', () => stopWithQueuedClients(port, child));
    else assert.equal(child.kill('SIGTERM'), true);
    assert.deepEqual(await closed, { status: 0, signal: null });
    const kernelResources = peakResources ? checkKernelResources(stderr) : undefined;
    if (!peakResources) assert.equal(stderr, '');
    const shutdownFailures = queuedShutdown ? 1 : 0;
    assert.equal(stdout, `${port}\n${requests + slowFailures + shutdownFailures}\n${requests}\n${slowFailures + shutdownFailures}\n${requests / 4}\n\nstopped\n`);
    if (queuedShutdown) {
      shutdownEvidence.activeConnectionsAccepted = Number(stdout.split('\n')[1]) - requests - slowFailures;
      shutdownEvidence.processReapedMs = performance.now() - shutdownStarted;
      checkQueuedShutdown(shutdownEvidence);
    }
    const rebound = createServer();
    try {
      await new Promise((resolve, reject) => { rebound.once('error', reject); rebound.listen(port, '127.0.0.1', resolve); });
    } finally { await new Promise(resolve => rebound.close(resolve)); }
    const report = { platform: process.platform, architecture: process.arch, manifestSha256,
      requests, handlerFailures: requests / 4,
      elapsedMs, limits, workload, samples, requestLatencies, requestLatencyTails, requestLatencySamples,
      latencyMeasurement: 'monotonic client connect-start to exact response EOF; nearest-rank percentiles',
      sourceHashes, fixtureSha256: hash(source),
      cSha256: hash(c), rustLauncherInvoked: false, shutdownAndRebind: true, sanitizerMeasured: false,
      concurrentLoad: concurrent, concurrentClients: concurrency, peakClientSockets,
      parallelHandlers: false, latencySloAccepted: false, slowClientsIncluded: slowClients,
      ...(slowClients ? { acceptedConnections: requests + slowFailures + shutdownFailures } : {}),
      ...(slowClients && !queuedSlowClients ? { slowClientWorkload, slowRounds } : {}),
      ...(queuedSlowClients ? { queuedSlowWorkload, queuedSlowRounds } : {}),
      ...(queuedShutdown ? { queuedShutdown: shutdownEvidence } : {}),
      ...(peakResources ? { resourceProbe, kernelResources, kernelPeakMeasured: true,
        kernelMeasurement: 'wait4 service-child lifetime high-water RSS; bytes normalized per platform' } : {}),
      productionListenerMigrated: false, physicalResourceAcceptance: false };
    if (descriptorLimit !== null) {
      report.descriptorLimitRequested = descriptorLimit;
      report.descriptorLimitPolicy = 'child-only-never-raise-inherited-soft-or-hard';
    }
    if (addressSpaceMiB !== null) {
      report.addressSpaceMiBRequested = addressSpaceMiB;
      report.addressSpacePolicy = 'linux-child-only-never-raise-inherited-soft-or-hard';
    }
    if (cpuSeconds !== null) {
      report.cpuSecondsRequested = cpuSeconds;
      report.cpuLimitPolicy = 'child-only-never-raise-inherited-soft-or-hard';
      report.cpuEnforcement = process.platform === 'darwin'
        ? 'darwin-owned-leader-sampling-10ms-and-rlimit-cpu' : 'kernel-rlimit-cpu';
    }
    checkLatencyEvidence(report);
    return report;
  } finally {
    clearTimeout(timer);
    for (const socket of sockets) socket.destroy();
    if (child && child.exitCode === null && child.signalCode === null) {
      if (peakResources && servicePid !== child.pid && servicePid) {
        try { process.kill(-servicePid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
      }
      child.kill('SIGKILL');
    }
    if (closed) await closed;
    rmSync(scratch, { recursive: true, force: true });
  }
}

export function parseSoakOptions(args) {
  const modes = ['--concurrent', '--slow-clients', '--queued-slow-clients', '--queued-shutdown'];
  assert.ok(Array.isArray(args) && args.length <= 5 && new Set(args).size === args.length &&
    args.every(arg => typeof arg === 'string' && (modes.includes(arg) || arg === '--peak-resources'
      || /^--fd-limit=[1-9][0-9]*$/.test(arg) || /^--address-space-mib=[1-9][0-9]*$/.test(arg)
      || /^--cpu-seconds=[1-9][0-9]*$/.test(arg))) &&
    args.filter(arg => modes.includes(arg)).length <= 1, 'invalid soak options');
  const descriptorOptions = args.filter(arg => arg.startsWith('--fd-limit='));
  assert.ok(descriptorOptions.length <= 1, 'duplicate descriptor limit');
  const descriptorLimit = descriptorOptions.length ? Number(descriptorOptions[0].slice('--fd-limit='.length)) : null;
  assert.ok(descriptorLimit === null || (Number.isSafeInteger(descriptorLimit)
    && descriptorLimit >= 16 && descriptorLimit <= 1024), 'invalid descriptor limit');
  assert.ok(descriptorLimit === null || args.includes('--peak-resources'), 'descriptor limit requires resource probe');
  const addressOptions = args.filter(arg => arg.startsWith('--address-space-mib='));
  assert.ok(addressOptions.length <= 1, 'duplicate address-space limit');
  const addressSpaceMiB = addressOptions.length ? Number(addressOptions[0].slice('--address-space-mib='.length)) : null;
  assert.ok(addressSpaceMiB === null || (Number.isSafeInteger(addressSpaceMiB)
    && addressSpaceMiB >= 64 && addressSpaceMiB <= 4096), 'invalid address-space limit');
  assert.ok(addressSpaceMiB === null || args.includes('--peak-resources'), 'address-space limit requires resource probe');
  assert.ok(addressSpaceMiB === null || process.platform === 'linux', 'address-space limit requires Linux');
  const cpuOptions = args.filter(arg => arg.startsWith('--cpu-seconds='));
  assert.ok(cpuOptions.length <= 1, 'duplicate CPU limit');
  const cpuSeconds = cpuOptions.length ? Number(cpuOptions[0].slice('--cpu-seconds='.length)) : null;
  assert.ok(cpuSeconds === null || (Number.isSafeInteger(cpuSeconds)
    && cpuSeconds >= 1 && cpuSeconds <= 190), 'invalid CPU limit');
  assert.ok(cpuSeconds === null || args.includes('--peak-resources'), 'CPU limit requires resource probe');
  const mode = args.find(arg => modes.includes(arg));
  return { concurrent: args.length > 0, slowClients: modes.slice(1).includes(mode),
    queuedSlowClients: modes.slice(2).includes(mode), queuedShutdown: mode === '--queued-shutdown',
    peakResources: args.includes('--peak-resources'), descriptorLimit, addressSpaceMiB, cpuSeconds };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.ok(process.argv.length >= 3,
    'usage: node native-service-soak.mjs <native-image> [--concurrent|--slow-clients|--queued-slow-clients|--queued-shutdown] [--peak-resources] [--fd-limit=16..1024] [--address-space-mib=64..4096] [--cpu-seconds=1..190]');
  console.log(JSON.stringify(await verifyServiceSoak(process.argv[2], parseSoakOptions(process.argv.slice(3))), null, 2));
}
