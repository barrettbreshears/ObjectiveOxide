import assert from 'node:assert/strict';
import test from 'node:test';
import { EventEmitter, once } from 'node:events';
import { createConnection, createServer } from 'node:net';
import { checkKernelResources, checkLatencyEvidence, parseSoakOptions, readSoakResponse, requireSilentSoakPeer, runSoakPhase, summarizeLatencyTail } from './native-service-soak.mjs';

test('silent soak peer guard permits empty data and detaches when the peer closes', () => {
  const socket = responseSocket();
  requireSilentSoakPeer(socket);
  for (let index = 0; index < 1000; index++) socket.emit('data', Buffer.alloc(0));
  assert.equal(socket.destroyed, false);
  socket.emit('close');
  assert.equal(socket.listenerCount('data'), 0);
  assert.equal(socket.listenerCount('close'), 0);
});
test('silent soak peer guard rejects the first response chunk without waiting for EOF', () => {
  for (const bytes of [Buffer.from('x'), Buffer.alloc(65536), 'text']) {
    const socket = responseSocket(), errors = [];
    socket.destroy = error => { errors.push(error); socket.destroyed = true; socket.emit('close'); };
    requireSilentSoakPeer(socket);
    socket.emit('data', bytes); socket.emit('data', bytes);
    assert.equal(errors.length, 1);
    assert.equal(errors[0].message, 'unexpected slow-peer response');
    assert.equal(socket.destroyed, true);
    assert.equal(socket.listenerCount('data'), 0);
  }
});
test('silent soak peer failure does not poison a subsequent silent peer', () => {
  const failed = responseSocket();
  requireSilentSoakPeer(failed); failed.emit('data', Buffer.from('unexpected'));
  assert.equal(failed.destroyed, true);
  const fresh = responseSocket();
  requireSilentSoakPeer(fresh); fresh.emit('end'); fresh.emit('close');
  assert.equal(fresh.destroyed, false);
  assert.equal(fresh.listenerCount('data'), 0);
});
test('silent soak peer policy rejects output through real owned sockets', {timeout:5000}, async () => {
  for (const payload of ['', 'unexpected']) {
    const server = createServer(peer => peer.end(payload));
    server.listen(0, '127.0.0.1'); await once(server, 'listening');
    const socket = createConnection({host:'127.0.0.1', port:server.address().port});
    const closed = once(socket, 'close');
    requireSilentSoakPeer(socket);
    try {
      if (payload) await assert.rejects(closed, /unexpected slow-peer response/);
      else await closed;
    } finally {
      socket.destroy(); await new Promise(resolve => server.close(resolve));
    }
    assert.equal(socket.listenerCount('data'), 0);
  }
});

function responseSocket() {
  const socket = new EventEmitter();
  socket.destroyed = false;
  socket.setTimeout = (milliseconds, callback) => {
    socket.timeout = milliseconds;
    if (callback) socket.expire = callback;
  };
  socket.destroy = () => { socket.destroyed = true; socket.emit('close'); };
  return socket;
}
test('soak response reader accepts exact byte ceiling across chunks and owns captured bytes', async () => {
  for (const size of [0, 65536]) {
    const socket = responseSocket(), response = readSoakResponse(socket, size);
    const bytes = Buffer.alloc(size, 97);
    socket.emit('data', bytes.subarray(0, size / 2));
    socket.emit('data', bytes.subarray(size / 2));
    bytes.fill(98);
    socket.emit('end');
    assert.equal(await response, 'a'.repeat(size));
    assert.equal(socket.timeout, 0);
    assert.equal(socket.destroyed, false);
    for (const event of ['data','end','error','close']) assert.equal(socket.listenerCount(event), 0);
  }
});
test('soak response reader rejects oversized output immediately without requiring EOF', async () => {
  for (const chunks of [[Buffer.alloc(5)], [Buffer.alloc(4), Buffer.alloc(1)], ['text']]) {
    const socket = responseSocket(), response = readSoakResponse(socket, 4);
    const refused = assert.rejects(response, /soak response byte limit exceeded/);
    for (const chunk of chunks) socket.emit('data', chunk);
    await refused;
    assert.equal(socket.destroyed, true);
    assert.equal(socket.timeout, 0);
    assert.equal(socket.listenerCount('data'), 0);
  }
});
test('soak response reader refuses errors, missing EOF and stalled peers then permits recovery', async () => {
  for (const event of ['error','close','timeout']) {
    const socket = responseSocket(), response = readSoakResponse(socket, 4);
    const refused = assert.rejects(response, /peer failed|before response EOF|request timeout/);
    if (event === 'timeout') socket.expire();
    else socket.emit(event, new Error('peer failed'));
    await refused;
    assert.equal(socket.destroyed, true);
  }
  const socket = responseSocket(), response = readSoakResponse(socket, 4);
  socket.emit('data', Buffer.from('ok')); socket.emit('end');
  assert.equal(await response, 'ok');
});
test('soak phase identifies the failing batch and preserves the original socket reset', async () => {
  const socket = responseSocket();
  const reset = Object.assign(new Error('read ECONNRESET'), { code: 'ECONNRESET' });
  const phase = runSoakPhase('queued slow-client batch 17', () => readSoakResponse(socket, 4));
  socket.emit('error', reset);
  await assert.rejects(phase, error => {
    assert.equal(error.message, 'service soak failed during queued slow-client batch 17');
    assert.equal(error.cause, reset);
    return true;
  });
  assert.equal(socket.destroyed, true);
  const report = { responseBytes: 0 };
  assert.equal(await runSoakPhase('queued shutdown', async () => report), report);
});
test('soak response reader rejects invalid budgets before attaching listeners', () => {
  for (const limit of [-1, 65537, 0.5, NaN, Infinity, '4', null]) {
    const socket = responseSocket();
    assert.throws(() => readSoakResponse(socket, limit), /invalid soak response byte limit/);
    assert.deepEqual(socket.eventNames(), []);
  }
});
test('soak response bounds work with real owned loopback sockets', { timeout: 5000 }, async () => {
  for (const payload of ['ok', 'extra']) {
    const server = createServer(peer => peer.end(payload));
    server.listen(0, '127.0.0.1');
    await once(server, 'listening');
    const socket = createConnection({host:'127.0.0.1', port:server.address().port});
    try {
      const response = readSoakResponse(socket, 2);
      if (payload === 'ok') assert.equal(await response, payload);
      else await assert.rejects(response, /soak response byte limit exceeded/);
    } finally {
      socket.destroy();
      await new Promise(resolve => server.close(resolve));
    }
  }
});

const latencyEvidence = values => ({ requests: values.length * 4,
  requestLatencies: Object.fromEntries(['healthy', 'notFound', 'badRequest', 'handlerFailure']
    .map(name => [name, summarizeLatencies(values)])),
  requestLatencyTails: Object.fromEntries(['healthy', 'notFound', 'badRequest', 'handlerFailure']
    .map(name => [name, summarizeLatencyTail(values)])) });

test('latency validation accepts legacy summaries and raw-threshold rounding boundaries without mutation', () => {
  for (const values of [[0], [100.0001], [999.9999, 1000, 1000.0001],
    [...Array(2072).fill(5), ...Array(8).fill(3800)]]) {
    const evidence = latencyEvidence(values), original = structuredClone(evidence);
    checkLatencyEvidence(evidence);
    assert.deepEqual(evidence, original);
    delete evidence.requestLatencyTails;
    checkLatencyEvidence(evidence);
  }
});

test('latency validation rejects misleading percentiles, counts, category coverage and malformed tails', () => {
  for (const change of [r => { r.requestLatencies.healthy.minMs = -1; },
    r => { r.requestLatencies.healthy.p95Ms = NaN; },
    r => { r.requestLatencies.healthy.requests--; },
    r => { delete r.requestLatencies.notFound; },
    r => { r.requestLatencyTails = null; },
    r => { r.requestLatencyTails.healthy.over100Ms = 0; },
    r => { r.requestLatencyTails.healthy.over1000Ms = 9; },
    r => { r.requestLatencyTails.healthy.over2500Ms = -1; },
    r => { r.requestLatencyTails.healthy.over100Ms = 8.5; },
    r => { r.requestLatencyTails.healthy.requests--; },
    r => { r.requestLatencyTails.healthy.p999Ms = 5; },
    r => { r.requestLatencyTails.healthy.extra = 1; }]) {
    const evidence = latencyEvidence([...Array(2072).fill(5), ...Array(8).fill(3800)]);
    change(evidence); assert.throws(() => checkLatencyEvidence(evidence));
  }
});

test('latency rank/count checks accept deterministic mixed threshold distributions', () => {
  let seed = 19;
  const next = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed; };
  const boundaries = [0, 5, 99.9999, 100, 100.0001, 999.9999, 1000, 1000.0001,
    2499.9999, 2500, 2500.0001, 3800];
  for (let i = 0; i < 200; i++) {
    const values = Array.from({ length: 1 + next() % 3000 }, () => boundaries[next() % boundaries.length]);
    checkLatencyEvidence(latencyEvidence(values));
  }
});

test('raw latency samples exactly reproduce summaries and tails without mutation', () => {
  const values = [...Array(2072).fill(5), ...Array(8).fill(3800)];
  const evidence = latencyEvidence(values);
  evidence.requestLatencySamples = Object.fromEntries(Object.keys(evidence.requestLatencies)
    .map(name => [name, [...values]]));
  const original = structuredClone(evidence);
  checkLatencyEvidence(evidence);
  assert.deepEqual(evidence, original);
  delete evidence.requestLatencySamples;
  checkLatencyEvidence(evidence);
});

test('raw latency validation refuses incomplete, invalid or statistically inconsistent observations', () => {
  for (const change of [r => { r.requestLatencySamples = null; },
    r => { delete r.requestLatencySamples.badRequest; },
    r => { r.requestLatencySamples.healthy.pop(); },
    r => { r.requestLatencySamples.healthy[0] = NaN; },
    r => { r.requestLatencySamples.healthy[0] = -1; },
    r => { r.requestLatencySamples.healthy[0] = '5'; },
    r => { r.requestLatencySamples.healthy[0] = 4; },
    r => { r.requestLatencySamples.healthy[0] = 100.0001; },
    r => { delete r.requestLatencyTails; }]) {
    const values = [5, 5, 5, 5, 3800];
    const evidence = latencyEvidence(values);
    evidence.requestLatencySamples = Object.fromEntries(Object.keys(evidence.requestLatencies)
      .map(name => [name, [...values]]));
    change(evidence); assert.throws(() => checkLatencyEvidence(evidence));
  }
});

test('tail summaries expose rare stalls hidden below one percent without mutating input', () => {
  const values = [...Array(2072).fill(5), ...Array(8).fill(3800)];
  const original = [...values];
  assert.equal(summarizeLatencies(values).p99Ms, 5);
  assert.deepEqual(summarizeLatencyTail(values), { requests: 2080, p999Ms: 3800,
    over100Ms: 8, over1000Ms: 8, over2500Ms: 8 });
  assert.deepEqual(values, original);
});

test('tail thresholds count strictly greater raw durations before millisecond rounding', () => {
  assert.deepEqual(summarizeLatencyTail([0, 100, 100.0001, 1000, 1000.0001, 2500, 2500.0001]),
    { requests: 7, p999Ms: 2500, over100Ms: 5, over1000Ms: 3, over2500Ms: 1 });
  assert.deepEqual(summarizeLatencyTail([0]), { requests: 1, p999Ms: 0,
    over100Ms: 0, over1000Ms: 0, over2500Ms: 0 });
  assert.equal(summarizeLatencyTail(Array.from({ length: 1000 }, (_, i) => i + 1)).p999Ms, 999);
});

test('tail summaries reject malformed, sparse and nonfinite durations', () => {
  for (const values of [[], null, '12', [-1], [NaN], [Infinity], ['1'], [undefined], Array(2)]) {
    assert.throws(() => summarizeLatencyTail(values));
  }
});

test('peak CLI flag composes with exactly one workload mode in either order', () => {
  assert.deepEqual(parseSoakOptions([]), { concurrent: false, slowClients: false,
    queuedSlowClients: false, queuedShutdown: false, peakResources: false, descriptorLimit: null, addressSpaceMiB: null, cpuSeconds: null });
  assert.equal(parseSoakOptions(['--peak-resources']).concurrent, true);
  for (const mode of ['--concurrent', '--slow-clients', '--queued-slow-clients', '--queued-shutdown']) {
    const options = parseSoakOptions([mode]);
    for (const args of [[mode, '--peak-resources'], ['--peak-resources', mode]]) {
      assert.deepEqual(parseSoakOptions(args), { ...options, peakResources: true });
    }
  }
  for (const args of [null, ['--unknown'], ['--peak-resources', '--peak-resources'],
    ['--concurrent', '--queued-shutdown'], ['--queued-shutdown', '--peak-resources', '--concurrent']]) {
    assert.throws(() => parseSoakOptions(args));
  }
});
import { checkSamples, checkSlowRounds, checkQueuedSlowRounds, checkQueuedShutdown, verifyServiceSoak, queuedSlowWorkload, slowClientWorkload, limits, parseDescriptors, parseRss, workload, concurrentClients, runRequestBatch, summarizeLatencies } from './native-service-soak.mjs';

const shutdownEvidence = () => ({ connectedClients: 12, closedClients: 12, responseBytes: 0,
  signal: 'SIGTERM', elapsedMs: 800, processReapedMs: 1100, activeConnectionsAccepted: 1 });

test('kernel resources require full lifetime, successful termination and bounded high-water RSS', () => {
  const evidence = { elapsedNanoseconds: workload.minimumMs * 1000000, userMicroseconds: 1,
    systemMicroseconds: 1, peakResidentBytes: limits.rssKiB * 1024, exitCode: 0, signal: 0, timedOut: false };
  const report = value => `native-resource ${JSON.stringify(value)}\n`;
  assert.deepEqual(checkKernelResources(report(evidence)), evidence);
  for (const invalid of [{ elapsedNanoseconds: 1 }, { peakResidentBytes: evidence.peakResidentBytes + 1 },
    { peakResidentBytes: 0 }, { exitCode: 1 }, { signal: 15 }, { timedOut: true }]) {
    assert.throws(() => checkKernelResources(report({ ...evidence, ...invalid })));
  }
  assert.throws(() => checkKernelResources('service diagnostic\n' + report(evidence)));
});

test('kernel resource admission refuses shadowed failure or excessive measurement fields', () => {
  const evidence = { elapsedNanoseconds: workload.minimumMs * 1000000, userMicroseconds: 1,
    systemMicroseconds: 1, peakResidentBytes: limits.rssKiB * 1024, exitCode: 0, signal: 0, timedOut: false };
  const clean = JSON.stringify(evidence);
  for (const [field, bad] of [['exitCode', 1], ['signal', 15], ['timedOut', true],
    ['peakResidentBytes', evidence.peakResidentBytes + 1], ['elapsedNanoseconds', 1]]) {
    const token = JSON.stringify(field);
    const json = clean.replace(`${token}:`, `${token}:${JSON.stringify(bad)},${token}:`);
    assert.deepEqual(JSON.parse(json), evidence);
    const text = `native-resource ${json}\n`;
    for (const capture of [text, Buffer.from(text)]) {
      assert.throws(() => checkKernelResources(capture), /duplicate JSON object key/);
    }
  }
  assert.deepEqual(checkKernelResources(`native-resource ${clean}\n`), evidence);
});

test('CPU CLI limits require a probe and compose in any order with modes and other limits', () => {
  const permutations = items => items.length ? items.flatMap((item, index) =>
    permutations(items.filter((_, i) => i !== index)).map(rest => [item, ...rest])) : [[]];
  for (const mode of ['--concurrent', '--slow-clients', '--queued-slow-clients', '--queued-shutdown']) {
    const base = [mode, '--peak-resources', '--fd-limit=32', '--cpu-seconds=3'];
    for (const args of permutations(base)) assert.deepEqual(parseSoakOptions(args), {
      ...parseSoakOptions([mode, '--peak-resources', '--fd-limit=32']), cpuSeconds: 3,
    });
    for (const args of permutations([...base, '--address-space-mib=64'])) {
      if (process.platform === 'linux') assert.deepEqual(parseSoakOptions(args), {
        ...parseSoakOptions(base), addressSpaceMiB: 64,
      });
      else assert.throws(() => parseSoakOptions(args), /requires Linux/);
    }
  }
  for (const value of ['1', '190']) assert.equal(parseSoakOptions(['--peak-resources', `--cpu-seconds=${value}`]).cpuSeconds, Number(value));
  for (const args of [['--cpu-seconds=3'],
    ...['', '0', '191', '03', '3.0', '+3', '-3', '3x', '99999999999999999999'].map(value => ['--peak-resources', `--cpu-seconds=${value}`]),
    ['--peak-resources', '--cpu-seconds=3', '--cpu-seconds=4'],
    ['--peak-resources', '--cpu-seconds=3', '--cpu-seconds=3']]) assert.throws(() => parseSoakOptions(args));
});

test('CPU API limits refuse malformed or unprobed configuration before image access', async () => {
  for (const cpuSeconds of [0, 191, '3', 3.5, NaN, Infinity, false]) {
    await assert.rejects(verifyServiceSoak('/missing/image', { peakResources: true, cpuSeconds }), /invalid CPU limit/);
  }
  await assert.rejects(verifyServiceSoak('/missing/image', { cpuSeconds: 3 }), /requires resource probe/);
});

test('descriptor CLI limits require a probe and compose with workload modes', () => {
  for (const mode of ['--concurrent', '--queued-shutdown']) {
    for (const args of [[mode, '--peak-resources', '--fd-limit=32'], ['--fd-limit=32', mode, '--peak-resources']]) {
      assert.deepEqual(parseSoakOptions(args), { ...parseSoakOptions([mode, '--peak-resources']), descriptorLimit: 32 });
    }
  }
  for (const args of [['--fd-limit=32'], ['--peak-resources', '--fd-limit=15'],
    ['--peak-resources', '--fd-limit=1025'], ['--peak-resources', '--fd-limit=032'],
    ['--peak-resources', '--fd-limit=32.0'], ['--peak-resources', '--fd-limit=32', '--fd-limit=64'],
    ['--peak-resources', '--fd-limit=9999999999999999999999']]) assert.throws(() => parseSoakOptions(args));
});

test('descriptor limits reject invalid configuration before image access', async () => {
  for (const descriptorLimit of [0, 15, 1025, '32', 32.5, NaN, Infinity]) {
    await assert.rejects(verifyServiceSoak('/missing/image', { peakResources: true, descriptorLimit }), /invalid descriptor limit/);
  }
  await assert.rejects(verifyServiceSoak('/missing/image', { descriptorLimit: 32 }), /requires resource probe/);
});

test('address-space CLI limits compose with probes workload modes and descriptor limits on Linux only', () => {
  for (const mode of ['--concurrent', '--slow-clients', '--queued-slow-clients', '--queued-shutdown']) {
    for (const args of [[mode, '--peak-resources', '--fd-limit=32', '--address-space-mib=64'],
      ['--address-space-mib=64', '--fd-limit=32', '--peak-resources', mode]]) {
      if (process.platform === 'linux') assert.deepEqual(parseSoakOptions(args), {
        ...parseSoakOptions([mode, '--peak-resources', '--fd-limit=32']), addressSpaceMiB: 64,
      });
      else assert.throws(() => parseSoakOptions(args), /requires Linux/);
    }
  }
  for (const value of ['64', '4096']) {
    const args = ['--peak-resources', `--address-space-mib=${value}`];
    if (process.platform === 'linux') assert.equal(parseSoakOptions(args).addressSpaceMiB, Number(value));
    else assert.throws(() => parseSoakOptions(args), /requires Linux/);
  }
  for (const args of [['--address-space-mib=64'], ['--peak-resources', '--address-space-mib=63'],
    ['--peak-resources', '--address-space-mib=4097'], ['--peak-resources', '--address-space-mib=064'],
    ['--peak-resources', '--address-space-mib=64.0'], ['--peak-resources', '--address-space-mib=999999999999999999999'],
    ['--peak-resources', '--address-space-mib=64', '--address-space-mib=128']]) {
    assert.throws(() => parseSoakOptions(args));
  }
});

test('address-space API limits refuse invalid and unsupported configuration before image access', async () => {
  for (const addressSpaceMiB of [0, 63, 4097, '64', 64.5, NaN, Infinity]) {
    await assert.rejects(verifyServiceSoak('/missing/image', { peakResources: true, addressSpaceMiB }), /invalid address-space limit/);
  }
  await assert.rejects(verifyServiceSoak('/missing/image', { addressSpaceMiB: 64 }), /requires resource probe/);
  if (process.platform !== 'linux') {
    await assert.rejects(verifyServiceSoak('/missing/image', { peakResources: true, addressSpaceMiB: 64 }), /requires Linux/);
  }
});

test('descriptor-constrained samples must fit the requested ceiling', () => {
  const samples = Array.from({ length: workload.batches + 1 }, (_, index) => ({
    requests: (index + 1) * workload.batch, rssKiB: 1000, descriptors: 32,
  }));
  checkSamples(samples, 32);
  const oversized = samples.map(sample => ({ ...sample, descriptors: 33 }));
  assert.throws(() => checkSamples(oversized, 32), /exceeds requested descriptor limit/);
  checkSamples(oversized);
  assert.throws(() => checkSamples(samples, '32'), /invalid descriptor limit/);
});

test('peak measurement rejects nonboolean mode before image access', async () => {
  await assert.rejects(verifyServiceSoak('/missing/image', { peakResources: 'yes' }));
});

test('queued shutdown requires all clients closed, one active exchange, bounded drain and reap', () => {
  const evidence = shutdownEvidence(), snapshot = structuredClone(evidence);
  checkQueuedShutdown(evidence);
  assert.deepEqual(evidence, snapshot);
  for (const invalid of [{ connectedClients: 11 }, { closedClients: 11 }, { responseBytes: 1 },
    { signal: 'SIGKILL' }, { elapsedMs: 2500 }, { elapsedMs: -1 }, { elapsedMs: NaN },
    { activeConnectionsAccepted: 2 }, { activeConnectionsAccepted: 0 }, { processReapedMs: 3000 },
    { processReapedMs: Infinity }, { processReapedMs: -1 }]) {
    assert.throws(() => checkQueuedShutdown({ ...evidence, ...invalid }));
  }
});

test('queued shutdown rejects invalid mode combinations before image access', async () => {
  await assert.rejects(verifyServiceSoak('/missing/image', { queuedShutdown: true }), /requires queued slow-client mode/);
  await assert.rejects(verifyServiceSoak('/missing/image', { queuedShutdown: 'yes' }));
});

const queuedEvidence = () => Array.from({ length: queuedSlowWorkload.rounds }, (_, index) => ({
  batch: index * queuedSlowWorkload.batchStride + 1, queuedAtMs: 200, healthyClosedMs: 4100, healthyRequests: workload.batch,
  peers: Array.from({ length: queuedSlowWorkload.peers }, (_, peer) => ({
    elapsedMs: (peer + 1) * 1000, responseBytes: 0,
    writes: Array.from({ length: (peer + 1) * 10 }, (_, i) => i * 100),
  })),
}));

test('queued slow-client evidence requires eight complete ordered four-peer cohorts', () => {
  const rounds = queuedEvidence(), snapshot = structuredClone(rounds);
  checkQueuedSlowRounds(rounds);
  assert.deepEqual(rounds, snapshot);
  assert.throws(() => checkQueuedSlowRounds(rounds.slice(1)));
  rounds[2].peers.pop();
  assert.throws(() => checkQueuedSlowRounds(rounds));
});

test('queued slow-client evidence rejects missing overlap, incomplete batches and late recovery', () => {
  for (const invalid of [{ batch: 3 }, { queuedAtMs: 950 }, { queuedAtMs: NaN },
    { healthyClosedMs: 5501 }, { healthyRequests: 127 }]) {
    const rounds = queuedEvidence(); Object.assign(rounds[3], invalid);
    assert.throws(() => checkQueuedSlowRounds(rounds));
  }
});

test('queued slow-client evidence checks every peer deadline, response and active-window trickle', () => {
  for (const invalid of [{ elapsedMs: 4001 }, { elapsedMs: 1500 }, { responseBytes: 1 },
    { writes: [0, 100, 200] }, { writes: [0, NaN, 2900] }, { writes: [2000, 2200, 2100, 2900] }]) {
    const rounds = queuedEvidence(); Object.assign(rounds[4].peers[2], invalid);
    assert.throws(() => checkQueuedSlowRounds(rounds));
  }
});

const slowEvidence = () => Array.from({ length: slowClientWorkload.rounds }, (_, index) => ({
  batch: index * 2 + 1, elapsedMs: 1000, queuedAtMs: 200, healthyClosedMs: 1100,
  writes: Array.from({ length: 10 }, (_, i) => i * 100), responseBytes: 0, healthyRequests: workload.batch,
}));

test('sustained slow-client evidence requires all interleaved rounds without mutation', () => {
  const rounds = slowEvidence(), snapshot = structuredClone(rounds);
  checkSlowRounds(rounds);
  assert.deepEqual(rounds, snapshot);
  assert.throws(() => checkSlowRounds(rounds.slice(1)), /every slow-client round/);
});

test('slow-client soak rejects renewed deadlines, missing overlap, responses and incomplete healthy batches', () => {
  for (const invalid of [{ batch: 2 }, { elapsedMs: 2501 }, { elapsedMs: 899 },
    { queuedAtMs: 950 }, { healthyClosedMs: 2501 }, { responseBytes: 1 },
    { writes: [0, 100] }, { writes: [0, 100, 200] }, { healthyRequests: workload.batch - 1 }]) {
    const rounds = slowEvidence();
    Object.assign(rounds[15], invalid);
    assert.throws(() => checkSlowRounds(rounds));
  }
});

test('latency summaries use numeric nearest-rank percentiles without mutating evidence', () => {
  const values = [100, 2, 10, 1];
  assert.deepEqual(summarizeLatencies(values), { requests: 4, minMs: 1, p50Ms: 2, p95Ms: 100, p99Ms: 100, maxMs: 100 });
  assert.deepEqual(values, [100, 2, 10, 1]);
  const hundred = Array.from({ length: 100 }, (_, index) => index + 1);
  assert.deepEqual(summarizeLatencies(hundred), { requests: 100, minMs: 1, p50Ms: 50, p95Ms: 95, p99Ms: 99, maxMs: 100 });
});

test('latency summaries retain zero and single-sample evidence with millisecond precision', () => {
  assert.deepEqual(summarizeLatencies([0]), { requests: 1, minMs: 0, p50Ms: 0, p95Ms: 0, p99Ms: 0, maxMs: 0 });
  assert.deepEqual(summarizeLatencies([1.23456]), { requests: 1, minMs: 1.235, p50Ms: 1.235, p95Ms: 1.235, p99Ms: 1.235, maxMs: 1.235 });
  assert.equal(summarizeLatencies([1e308]).maxMs, 1e308);
});

test('latency summaries reject missing, malformed and nonfinite evidence', () => {
  for (const values of [[], null, '12', [-1], [NaN], [Infinity], ['1'], [undefined], Array(2)]) {
    assert.throws(() => summarizeLatencies(values));
  }
});

test('request batches cover every index once with bounded client overlap', async () => {
  for (const concurrency of [1, 3, concurrentClients]) {
    const seen = [], active = new Set();
    let peak = 0;
    await runRequestBatch(19, concurrency, async index => {
      seen.push(index); active.add(index); peak = Math.max(peak, active.size);
      await new Promise(resolve => setImmediate(resolve));
      active.delete(index);
    });
    assert.deepEqual(seen.toSorted((a, b) => a - b), Array.from({ length: 19 }, (_, i) => i));
    assert.equal(peak, concurrency);
    assert.equal(active.size, 0);
  }
});

test('failed request batches stop scheduling and settle active exchanges before rejection', async () => {
  let active = 0, started = 0;
  const failure = new Error('wire mismatch');
  await assert.rejects(runRequestBatch(128, concurrentClients, async index => {
    active++; started++;
    try {
      if (index === 0) throw failure;
      await new Promise(resolve => setImmediate(resolve));
    } finally { active--; }
  }), error => error === failure);
  assert.equal(active, 0);
  assert.equal(started, concurrentClients);
});

test('request batch dimensions fail closed and small batches do not spawn excess work', async () => {
  for (const [count, concurrency] of [[0, 1], [-1, 1], [1.5, 1], [4097, 1], [1, 0], [1, 33], [1, NaN]]) {
    await assert.rejects(runRequestBatch(count, concurrency, () => assert.fail('must not execute')));
  }
  const seen = [];
  await runRequestBatch(2, concurrentClients, async index => seen.push(index));
  assert.deepEqual(seen, [0, 1]);
});

test('RSS evidence requires one positive safe integer', () => {
  assert.equal(parseRss('  2048\n'), 2048);
  for (const value of ['', '0', '-1', '1.5', '12\n34', '9007199254740992']) assert.throws(() => parseRss(value));
});
test('descriptor evidence ignores lsof text mappings, but not numeric handles', () => {
  assert.equal(parseDescriptors('p42\nfcwd\nftxt\nf0\nf1\nf2\nf3\n'), 4);
  for (const value of ['', 'fcwd\nftxt\n', 'f0\nf1\nf2\nf2\n']) assert.throws(() => parseDescriptors(value));
});
test('soak acceptance checks every sample, not just final memory', () => {
  const samples = Array.from({ length: workload.batches + 1 }, (_, index) =>
    ({ requests: (index + 1) * workload.batch, rssKiB: 4096, descriptors: 4 }));
  checkSamples(samples);
  assert.throws(() => checkSamples(samples.slice(1)));
  for (const invalid of [{ rssKiB: limits.rssKiB + 1 }, { rssKiB: 4096 + limits.growthKiB + 1 },
    { descriptors: 5 }, { descriptors: 2 }, { rssKiB: NaN }, { requests: 1 }]) {
    const changed = samples.map(sample => ({ ...sample }));
    Object.assign(changed[4], invalid);
    assert.throws(() => checkSamples(changed));
  }
  samples[4].rssKiB += limits.growthKiB;
  checkSamples(samples);
});

test('absolute RSS ceiling applies even when memory is flat from warmup', () => {
  const samples = Array.from({ length: workload.batches + 1 }, (_, index) =>
    ({ requests: (index + 1) * workload.batch, rssKiB: limits.rssKiB, descriptors: 4 }));
  checkSamples(samples);
  for (const sample of samples) sample.rssKiB++;
  assert.throws(() => checkSamples(samples), /RSS ceiling exceeded/);
});
