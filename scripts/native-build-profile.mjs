import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { lstatSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';

// Diagnostic only: never admit these executables or export a compiler image.
export function profileNativeBuilds(paths, { run = spawnSync, now = process.hrtime.bigint,
  toolResolution = 'default', platform = process.platform, optimization = 'O2', checks = [], sanitized = false } = {}) {
  assert.equal(typeof sanitized, 'boolean', 'invalid diagnostic sanitizer option');
  assert.ok(!sanitized || optimization === 'O1', 'sanitized diagnostic requires O1');
  assert.ok(Array.isArray(checks) && checks.length <= 16, 'invalid diagnostic checks');
  const workloads = checks.map(check => {
    assert.ok(check && typeof check.name === 'string' && /^[a-z][a-z0-9-]{0,63}$/.test(check.name), 'invalid check name');
    assert.ok(Array.isArray(check.args) && check.args.length <= 256 && check.args.every(arg =>
      typeof arg === 'string' && arg.length <= 4096 && !arg.includes('\0')), 'invalid check arguments');
    assert.ok(Buffer.isBuffer(check.expectedStdout) && check.expectedStdout.length <= 2097152, 'invalid check output');
    return { name: check.name, args: [...check.args], expectedStdout: Buffer.from(check.expectedStdout) };
  });
  assert.ok(optimization === 'O2' || optimization === 'O1', 'invalid diagnostic optimization');
  assert.ok(toolResolution === 'default' || toolResolution === 'linux-system-prefix', 'invalid tool resolution');
  assert.ok(toolResolution === 'default' || platform === 'linux', 'system-prefix diagnostic requires Linux');
  assert.ok(Array.isArray(paths) && paths.length > 0 && paths.length <= 16, 'expected one to sixteen C sources');
  const inputs = paths.map(path => {
    assert.equal(typeof path, 'string', 'invalid C source path');
    assert.ok(path.endsWith('.c') && !path.includes('\0'), 'expected C source path');
    const bytes = readCheckedFile(path, 16 * 1024 * 1024, stat => {
      assert.ok(stat.size > 0n, 'invalid C source size');
    });
    return { path: resolve(path), bytes };
  });
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-build-profile-'));
  const report = { diagnosticOnly: true, nativeBootstrapAccepted: false,
    platform, architecture: process.arch, compiler: '/usr/bin/cc', toolResolution,
    flags: ['-std=c11', `-${optimization}`,
      ...(sanitized ? ['-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : []),
      ...(toolResolution === 'linux-system-prefix' ? ['-B/usr/bin/'] : [])],
    childTimeoutMilliseconds: 170000, builds: [] };
  try {
    for (const [index, input] of inputs.entries()) {
      const source = join(scratch, `input-${index}.c`), binary = join(scratch, `program-${index}`);
      writeFileSync(source, input.bytes);
      const start = now();
      const result = run(report.compiler, [...report.flags, source, '-o', binary], {
        cwd: scratch, env: {}, timeout: report.childTimeoutMilliseconds,
        maxBuffer: 2097152, shell: false,
      });
      const elapsedNanoseconds = now() - start;
      assert.ok(elapsedNanoseconds >= 0n && elapsedNanoseconds <= BigInt(Number.MAX_SAFE_INTEGER), 'invalid build clock');
      let executableBytes = 0;
      let validExecutable = false;
      try {
        const info = lstatSync(binary);
        executableBytes = info.size;
        validExecutable = info.isFile() && info.size > 0 && info.size <= 8 * 1024 * 1024 &&
          (info.mode & 0o111) !== 0 && (info.mode & 0o6000) === 0;
      } catch (error) {
        if (error.code !== 'ENOENT') throw error;
      }
      const stdout = result.stdout ?? Buffer.alloc(0), stderr = result.stderr ?? Buffer.alloc(0);
      let success = !result.error && result.status === 0 && !result.signal && stdout.length === 0 && validExecutable;
      const executionChecks = [];
      if (success) {
        for (const check of workloads) {
          const checkStart = now();
          const executed = run(binary, check.args, { cwd: scratch, env: {},
            timeout: report.childTimeoutMilliseconds, maxBuffer: 2097152, shell: false });
          const duration = now() - checkStart;
          assert.ok(duration >= 0n && duration <= BigInt(Number.MAX_SAFE_INTEGER), 'invalid check clock');
          const actual = executed.stdout ?? Buffer.alloc(0), diagnostics = executed.stderr ?? Buffer.alloc(0);
          const exact = actual.equals(check.expectedStdout);
          success = !executed.error && executed.status === 0 && !executed.signal && diagnostics.length === 0 && exact;
          executionChecks.push({ name: check.name, elapsedNanoseconds: Number(duration),
            exitCode: executed.status ?? null, signal: executed.signal ?? null, errorCode: executed.error?.code ?? null,
            stdoutBytes: actual.length, stdoutSha256: createHash('sha256').update(actual).digest('hex'),
            expectedStdoutSha256: createHash('sha256').update(check.expectedStdout).digest('hex'),
            exactOutput: exact, stderr: diagnostics.toString('utf8'), success });
          if (!success) break;
        }
      }
      report.builds.push({ source: input.path, sourceBytes: input.bytes.length,
        sourceSha256: createHash('sha256').update(input.bytes).digest('hex'),
        elapsedNanoseconds: Number(elapsedNanoseconds), exitCode: result.status ?? null,
        signal: result.signal ?? null, errorCode: result.error?.code ?? null,
        stdoutBytes: stdout.length, stderr: stderr.toString('utf8'), executableBytes, success,
        ...(workloads.length ? { executionChecks } : {}) });
      if (!success) break;
    }
    report.success = report.builds.length === inputs.length && report.builds.every(row => row.success);
    return report;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  const prefix = args[0] === '--linux-system-prefix';
  const inputs = prefix ? args.slice(1) : args;
  const lowerOptimization = inputs[0] === '--diagnostic-o1';
  const report = profileNativeBuilds(lowerOptimization ? inputs.slice(1) : inputs,
    { toolResolution: prefix ? 'linux-system-prefix' : 'default', optimization: lowerOptimization ? 'O1' : 'O2' });
  console.log(JSON.stringify(report, null, 2));
  if (!report.success) process.exitCode = 1;
}
