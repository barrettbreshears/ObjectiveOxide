import assert from 'node:assert/strict';
import fs from 'node:fs';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { repeatOnnxReadiness } from './onnx-readiness-repeat.mjs';

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-onnx-repeat-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const executor = join(root, 'executor.py'), model = join(root, 'model directory');
  writeFileSync(executor, 'fixture');
  mkdirSync(model);
  return { python: '/usr/bin/python3', executor, model, runs: 3 };
}

test('readiness repetition records every attempt without masking an earlier abort', t => {
  const options = fixture(t);
  let calls = 0;
  const report = repeatOnnxReadiness(options, { run(python, args, policy) {
    assert.equal(python, options.python);
    assert.deepEqual(args, ['-X', 'faulthandler', options.executor, '--check', options.model]);
    assert.equal(policy.shell, false);
    assert.equal(policy.killSignal, 'SIGKILL');
    assert.equal(policy.maxBuffer, 65536);
    calls++;
    return calls === 2 ? { status: null, signal: 'SIGABRT', stderr: 'fault trace' }
      : { status: 0, signal: null, stderr: 'warning' };
  } });
  assert.equal(calls, 3);
  assert.equal(report.success, false);
  assert.equal(report.failedAttempts, 1);
  assert.deepEqual(report.attempts.map(attempt => attempt.success), [true, false, true]);
  assert.equal(report.attempts[1].stderr, 'fault trace');
  assert.equal(report.productionAccepted, false);
  assert.equal(report.inferenceAccepted, false);
  assert.match(report.executorSha256, /^[a-f0-9]{64}$/);
});

for (const code of ['ETIMEDOUT', 'ENOBUFS', 'ENOENT']) {
  test(`readiness repetition refuses ${code} even with zero exit status`, t => {
    const report = repeatOnnxReadiness(fixture(t), { run: () => ({
      status: 0, error: Object.assign(new Error(code), { code }), stderr: Buffer.alloc(70000, 120),
    }) });
    assert.equal(report.failedAttempts, 3);
    assert.equal(report.success, false);
    assert.equal(report.attempts[0].timedOut, code === 'ETIMEDOUT');
    assert.equal(Buffer.byteLength(report.attempts[0].stderr), 16384);
    assert.equal(report.attempts[0].stderrTruncated, true);
  });
}

test('readiness repetition accepts completed checks without claiming inference', t => {
  const report = repeatOnnxReadiness(fixture(t), { run: () => ({ status: 0 }) });
  assert.equal(report.success, true);
  assert.equal(report.failedAttempts, 0);
  assert.equal(report.attempts.length, 3);
  assert.equal(report.inferenceAccepted, false);
  assert.equal(report.executorUnchanged, true);
  assert.equal(report.executorIntegrityFailure, null);
  assert.equal(report.executedAttempts, 3);
  assert.equal(report.unstartedAttempts, 0);
});

test('readiness stops after source mutation without masking exit status or fatal diagnostics', t => {
  for (const mutation of ['rewrite', 'missing', 'symlink', 'hardlink']) {
    for (const signal of [null, 'SIGABRT']) {
      const options = fixture(t);
      let calls = 0;
      const report = repeatOnnxReadiness(options, { run: () => {
        calls++;
        if (mutation === 'rewrite') writeFileSync(options.executor, 'changed');
        if (mutation === 'missing') fs.unlinkSync(options.executor);
        if (mutation === 'symlink') {
          fs.renameSync(options.executor, `${options.executor}.old`);
          fs.symlinkSync(`${options.executor}.old`, options.executor);
        }
        if (mutation === 'hardlink') fs.linkSync(options.executor, `${options.executor}.link`);
        return { status: signal ? null : 0, signal, stderr: 'retained failure trace' };
      } });
      assert.equal(calls, 1);
      assert.equal(report.success, false);
      assert.equal(report.executorUnchanged, false);
      assert.equal(report.executorIntegrityFailure.phase, 'after-execution');
      assert.equal(report.executorIntegrityFailure.attempt, 1);
      assert.equal(report.executedAttempts, 1);
      assert.equal(report.unstartedAttempts, 2);
      assert.equal(report.failedAttempts, 1);
      assert.equal(report.attempts[0].signal, signal);
      assert.equal(report.attempts[0].stderr, 'retained failure trace');
      assert.equal(report.attempts[0].executorUnchanged, false);
    }
  }
});

test('readiness refuses changed source before a later attempt without starting that child', t => {
  const options = fixture(t);
  const open = fs.openSync;
  let reads = 0, calls = 0;
  t.mock.method(fs, 'openSync', (...args) => {
    if (args[0] === options.executor && typeof args[1] === 'number' && ++reads === 4) {
      const descriptor = open(options.executor, 'r+');
      try { fs.writeSync(descriptor, Buffer.from('changed'), 0, 7, 0); }
      finally { fs.closeSync(descriptor); }
      fs.utimesSync(options.executor, 1, 1);
    }
    return open(...args);
  });
  const report = repeatOnnxReadiness(options, { run: () => { calls++; return { status: 0 }; } });
  assert.equal(calls, 1);
  assert.equal(report.success, false);
  assert.equal(report.executedAttempts, 1);
  assert.equal(report.unstartedAttempts, 2);
  assert.equal(report.failedAttempts, 0);
  assert.equal(report.attempts[0].success, true);
  assert.equal(report.executorIntegrityFailure.phase, 'before-execution');
  assert.equal(report.executorIntegrityFailure.attempt, 2);
});

test('readiness repetition retains startup context and a late fatal traceback', t => {
  const stderr = Buffer.from('startup dependency warning\n' + 'x'.repeat(30000)
    + '\nFatal Python error: Aborted\nrecursive_mutex lock failed\n');
  const report = repeatOnnxReadiness(fixture(t), { run: () => ({
    status: null, signal: 'SIGABRT', stderr,
  }) });
  assert.equal(report.formatVersion, 3);
  assert.equal(report.stderrRetention, 'utf8-head-tail');
  for (const attempt of report.attempts) {
    assert.match(attempt.stderr, /^startup dependency warning/);
    assert.match(attempt.stderr, /\[stderr middle omitted\]/);
    assert.match(attempt.stderr, /Fatal Python error: Aborted/);
    assert.match(attempt.stderr, /recursive_mutex lock failed\n$/);
    assert.equal(attempt.stderrTruncated, true);
    assert.ok(Buffer.byteLength(attempt.stderr) <= report.retainedStderrLimitBytes);
    assert.equal(attempt.success, false);
  }
});

test('readiness stderr retention bounds normalized malformed and multibyte UTF-8', t => {
  for (const stderr of [Buffer.alloc(16000, 255), Buffer.from('\u96ea'.repeat(10000)),
    Buffer.from('\u{1f600}'.repeat(10000))]) {
    const report = repeatOnnxReadiness(fixture(t), { run: () => ({ status: 1, stderr }) });
    const attempt = report.attempts[0];
    assert.equal(attempt.observedStderrBytes, stderr.length);
    assert.equal(attempt.stderrTruncated, true);
    assert.ok(Buffer.byteLength(attempt.stderr) <= 16384);
    assert.match(attempt.stderr, /\[stderr middle omitted\]/);
  }
});

test('readiness stderr retention preserves short output exactly', t => {
  const stderr = 'dependency warning: \u96ea\n';
  const report = repeatOnnxReadiness(fixture(t), { run: () => ({ status: 0, stderr }) });
  assert.equal(report.attempts[0].stderr, stderr);
  assert.equal(report.attempts[0].stderrTruncated, false);
});

test('readiness repetition validates inputs before starting processes', t => {
  const options = fixture(t);
  for (const change of [{ runs: 0 }, { runs: 11 }, { runs: 1.5 }, { python: 'python3' },
    { timeoutMilliseconds: 0 }, { timeoutMilliseconds: 120001 }, { model: options.executor }]) {
    assert.throws(() => repeatOnnxReadiness({ ...options, ...change }, {
      run: () => assert.fail('invalid input started a process'),
    }));
  }
});

test('readiness repetition bounds an actual stalled child', t => {
  const options = fixture(t);
  options.python = process.execPath;
  options.runs = 1;
  options.timeoutMilliseconds = 100;
  const report = repeatOnnxReadiness(options, { run: (python, _args, policy) =>
    spawnSync(python, ['-e', 'setInterval(() => {}, 1000)'], policy) });
  assert.equal(report.success, false);
  assert.equal(report.attempts[0].timedOut, true);
  assert.equal(report.attempts[0].signal, 'SIGKILL');
});

test('readiness repetition keeps a late diagnostic from an actual noisy failed child', t => {
  const options = fixture(t);
  options.python = process.execPath;
  options.runs = 1;
  const report = repeatOnnxReadiness(options, { run: (python, _args, policy) =>
    spawnSync(python, ['-e', "process.stderr.write('startup\\n' + 'x'.repeat(30000)"
      + " + '\\nlate failure trace\\n', () => { process.exitCode = 7; })"], policy) });
  const attempt = report.attempts[0];
  assert.equal(attempt.exitCode, 7);
  assert.equal(attempt.success, false);
  assert.match(attempt.stderr, /^startup\n/);
  assert.match(attempt.stderr, /late failure trace\n$/);
  assert.equal(attempt.stderrTruncated, true);
  assert.ok(Buffer.byteLength(attempt.stderr) <= 16384);
});

test('readiness repetition refuses an actual capture overflow with bounded report retention', t => {
  const options = fixture(t);
  options.python = process.execPath;
  options.runs = 1;
  const report = repeatOnnxReadiness(options, { run: (python, _args, policy) =>
    spawnSync(python, ['-e', 'process.stderr.write(Buffer.alloc(262144, 120))'], policy) });
  assert.equal(report.success, false);
  assert.equal(report.attempts[0].errorCode, 'ENOBUFS');
  assert.equal(report.attempts[0].stderrTruncated, true);
  assert.equal(Buffer.byteLength(report.attempts[0].stderr), 16384);
});

test('readiness CLI exit status matches all recorded outcomes', t => {
  const options = fixture(t);
  for (const [python, status] of [['/usr/bin/true', 0], ['/usr/bin/false', 1]]) {
    const result = spawnSync(process.execPath, [
      new URL('./onnx-readiness-repeat.mjs', import.meta.url).pathname,
      python, options.executor, options.model, '3',
    ], { encoding: 'utf8', timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stderr);
    const report = JSON.parse(result.stdout);
    assert.equal(report.success, status === 0);
    assert.equal(report.attempts.length, 3);
    assert.equal(report.failedAttempts, status === 0 ? 0 : 3);
  }
});

test('readiness CLI rejects malformed counts without emitting a report', t => {
  const options = fixture(t);
  for (const count of ['0', '11', '1.5', '1e1', '+2']) {
    const result = spawnSync(process.execPath, [
      new URL('./onnx-readiness-repeat.mjs', import.meta.url).pathname,
      options.python, options.executor, options.model, count,
    ], { encoding: 'utf8', timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
  }
});
