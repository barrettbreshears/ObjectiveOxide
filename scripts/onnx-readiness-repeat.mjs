import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { lstatSync } from 'node:fs';
import { isAbsolute, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readEvidenceFile } from './linux-native-evidence.mjs';

function boundedUtf8(bytes, limit) {
  const normalized = Buffer.from(bytes.toString('utf8'));
  return new TextDecoder().decode(normalized.subarray(0, limit), { stream: true });
}

function retainStderr(bytes, limit) {
  const normalized = Buffer.from(bytes.toString('utf8'));
  if (normalized.length <= limit) return { text: normalized.toString('utf8'), truncated: false };
  const marker = '\n[stderr middle omitted]\n';
  const headBytes = Math.floor((limit - Buffer.byteLength(marker)) / 2);
  const tailBytes = limit - Buffer.byteLength(marker) - headBytes;
  return { text: boundedUtf8(normalized.subarray(0, headBytes), headBytes) + marker
    + boundedUtf8(normalized.subarray(-tailBytes), tailBytes), truncated: true };
}

export function repeatOnnxReadiness({ python, executor, model, runs = 5, timeoutMilliseconds = 120000 },
  { run = spawnSync, now = process.hrtime.bigint } = {}) {
  for (const path of [python, executor, model]) {
    assert.ok(typeof path === 'string' && isAbsolute(path) && !path.includes('\0'), 'absolute paths required');
  }
  assert.ok(Number.isInteger(runs) && runs >= 1 && runs <= 10, 'runs must be 1 through 10');
  assert.ok(Number.isInteger(timeoutMilliseconds) && timeoutMilliseconds >= 1 && timeoutMilliseconds <= 120000,
    'timeout must be 1 through 120000 milliseconds');
  const info = lstatSync(executor);
  assert.ok(info.isFile() && info.size > 0 && info.size <= 1048576, 'executor must be a bounded regular file');
  assert.ok(lstatSync(model).isDirectory(), 'model must be a directory');
  const executorSha256 = createHash('sha256').update(readEvidenceFile(executor, 1048576)).digest('hex');
  const report = { formatVersion: 3, diagnosticOnly: true, productionAccepted: false,
    inferenceAccepted: false, platform: process.platform, architecture: process.arch,
    python, executor, executorSha256, model, requestedRuns: runs, timeoutMilliseconds,
    captureLimitBytes: 65536, retainedStderrLimitBytes: 16384,
    stderrRetention: 'utf8-head-tail', executorIntegrity: 'sha256-before-and-after-each-attempt',
    executorUnchanged: true, executorIntegrityFailure: null, attempts: [] };
  const checkExecutor = (attempt, phase) => {
    try {
      const digest = createHash('sha256').update(readEvidenceFile(executor, 1048576)).digest('hex');
      assert.equal(digest, executorSha256, 'executor source changed');
      return true;
    } catch (error) {
      report.executorUnchanged = false;
      report.executorIntegrityFailure = { attempt, phase,
        message: boundedUtf8(Buffer.from(error.message), 2048) };
      return false;
    }
  };
  for (let attempt = 1; attempt <= runs; attempt++) {
    if (!checkExecutor(attempt, 'before-execution')) break;
    const started = now();
    const result = run(python, ['-X', 'faulthandler', executor, '--check', model], {
      timeout: timeoutMilliseconds, killSignal: 'SIGKILL', maxBuffer: report.captureLimitBytes,
      shell: false, stdio: ['ignore', 'pipe', 'pipe'],
    });
    const elapsed = now() - started;
    assert.ok(elapsed >= 0n && elapsed <= BigInt(Number.MAX_SAFE_INTEGER), 'invalid measurement clock');
    const stderr = Buffer.from(result.stderr ?? '');
    const stdout = Buffer.from(result.stdout ?? '');
    const retained = retainStderr(stderr, report.retainedStderrLimitBytes);
    const executorUnchanged = checkExecutor(attempt, 'after-execution');
    const success = !result.error && result.status === 0 && !result.signal && executorUnchanged;
    report.attempts.push({ attempt, elapsedNanoseconds: Number(elapsed),
      exitCode: result.status ?? null, signal: result.signal ?? null,
      errorCode: result.error?.code ?? null, timedOut: result.error?.code === 'ETIMEDOUT',
      observedStdoutBytes: stdout.length, observedStderrBytes: stderr.length,
      stderrTruncated: retained.truncated || result.error?.code === 'ENOBUFS',
      stderr: retained.text, executorUnchanged, success });
    if (!executorUnchanged) break;
  }
  report.executedAttempts = report.attempts.length;
  report.unstartedAttempts = runs - report.executedAttempts;
  report.failedAttempts = report.attempts.filter(attempt => !attempt.success).length;
  report.success = report.failedAttempts === 0 && report.executorUnchanged && report.unstartedAttempts === 0;
  return report;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    assert.ok(process.argv.length === 5 || process.argv.length === 6,
      'usage: onnx-readiness-repeat.mjs <absolute-python> <absolute-executor> <absolute-model> [runs]');
    const [python, executor, model, count] = process.argv.slice(2);
    assert.ok(count === undefined || /^[1-9][0-9]*$/.test(count), 'invalid run count');
    const report = repeatOnnxReadiness({ python, executor, model, runs: count === undefined ? 5 : Number(count) });
    process.stdout.write(`${JSON.stringify(report)}\n`);
    process.exitCode = report.success ? 0 : 1;
  } catch (error) {
    process.stderr.write(`${error.message}\n`);
    process.exitCode = 1;
  }
}
