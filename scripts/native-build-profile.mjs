import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { lstatSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

// Diagnostic only: never admit these executables or export a compiler image.
export function profileNativeBuilds(paths, { run = spawnSync, now = process.hrtime.bigint,
  toolResolution = 'default', platform = process.platform, optimization = 'O2' } = {}) {
  assert.ok(optimization === 'O2' || optimization === 'O1', 'invalid diagnostic optimization');
  assert.ok(toolResolution === 'default' || toolResolution === 'linux-system-prefix', 'invalid tool resolution');
  assert.ok(toolResolution === 'default' || platform === 'linux', 'system-prefix diagnostic requires Linux');
  assert.ok(Array.isArray(paths) && paths.length > 0 && paths.length <= 16, 'expected one to sixteen C sources');
  const inputs = paths.map(path => {
    assert.equal(typeof path, 'string', 'invalid C source path');
    assert.ok(path.endsWith('.c') && !path.includes('\0'), 'expected C source path');
    const bytes = readFileSync(path);
    assert.ok(bytes.length > 0 && bytes.length <= 16 * 1024 * 1024, 'invalid C source size');
    return { path: resolve(path), bytes };
  });
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-build-profile-'));
  const report = { diagnosticOnly: true, nativeBootstrapAccepted: false,
    platform, architecture: process.arch, compiler: '/usr/bin/cc', toolResolution,
    flags: ['-std=c11', `-${optimization}`, ...(toolResolution === 'linux-system-prefix' ? ['-B/usr/bin/'] : [])],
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
      const success = !result.error && result.status === 0 && !result.signal && stdout.length === 0 && validExecutable;
      report.builds.push({ source: input.path, sourceBytes: input.bytes.length,
        sourceSha256: createHash('sha256').update(input.bytes).digest('hex'),
        elapsedNanoseconds: Number(elapsedNanoseconds), exitCode: result.status ?? null,
        signal: result.signal ?? null, errorCode: result.error?.code ?? null,
        stdoutBytes: stdout.length, stderr: stderr.toString('utf8'), executableBytes, success });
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
