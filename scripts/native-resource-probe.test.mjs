import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { parseResourceReport } from './native-resource-report.mjs';

let scratch, probe, fixture;
before(() => {
  scratch = mkdtempSync(join(tmpdir(), 'oxide-resource-test-'));
  probe = join(scratch, 'probe');
  fixture = join(scratch, 'fixture');
  const source = join(scratch, 'fixture.c');
  writeFileSync(source, `#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
int main(int argc, char **argv) {
  const char *mode = argc > 1 ? argv[1] : "payload";
  if (!strcmp(mode, "signal")) { raise(SIGTERM); return 1; }
  puts(mode); fflush(stdout);
  if (!strcmp(mode, "sleep")) sleep(5);
  return !strcmp(mode, "fail") ? 7 : 0;
}
`);
  for (const [input, output] of [
    [join(dirname(fileURLToPath(import.meta.url)), 'native-resource-probe.c'), probe],
    [source, fixture],
  ]) {
    const result = spawnSync('/usr/bin/cc', ['-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output]);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr.toString());
  }
});
after(() => { if (scratch) rmSync(scratch, { recursive: true, force: true }); });

function run(args) {
  const result = spawnSync(probe, args, { env: {}, timeout: 10000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return result;
}

test('probe preserves literal arguments/output and measures the child', () => {
  const result = run([fixture, 'literal;not-a-shell']);
  assert.equal(result.status, 0);
  assert.equal(result.stdout.toString(), 'literal;not-a-shell\n');
  const report = parseResourceReport(result.stderr);
  assert.ok(report.elapsedNanoseconds > 0);
  assert.equal(report.exitCode, 0);
  assert.equal(report.signal, 0);
  assert.equal(report.timedOut, false);
});

test('probe preserves child failure and signal status', () => {
  const failure = run([fixture, 'fail']);
  assert.equal(failure.status, 7);
  assert.equal(parseResourceReport(failure.stderr).exitCode, 7);
  const signaled = run([fixture, 'signal']);
  const report = parseResourceReport(signaled.stderr);
  assert.equal(signaled.status, 128 + report.signal);
  assert.ok(report.signal > 0);
  assert.equal(report.exitCode, 0);
  assert.equal(report.timedOut, false);
});

test('probe deadline kills and reaps a sleeping child', () => {
  const result = run(['--timeout-seconds', '1', fixture, 'sleep']);
  const report = parseResourceReport(result.stderr);
  assert.equal(result.status, 137);
  assert.equal(report.signal, 9);
  assert.equal(report.timedOut, true);
  assert.ok(report.elapsedNanoseconds >= 900000000);
  assert.ok(report.elapsedNanoseconds < 5000000000);
});

test('probe forwards termination to its child and reaps it', async () => {
  const child = spawn(probe, [fixture, 'sleep'], { env: {} });
  let stderr = '';
  child.stderr.on('data', chunk => { stderr += chunk; });
  const completion = new Promise((resolve, reject) => {
    child.on('error', reject);
    child.on('close', (code, signal) => resolve({ code, signal }));
  });
  child.stdout.once('data', () => { child.kill('SIGTERM'); });
  const result = await completion;
  assert.equal(result.signal, null);
  const report = parseResourceReport(Buffer.from(stderr));
  assert.equal(result.code, 128 + report.signal);
  assert.ok(report.signal > 0);
  assert.equal(report.timedOut, false);
});

test('probe rejects malformed arguments before launching a child', () => {
  for (const args of [[], ['relative-command'], ...['0', '191', '-1', '', 'abc', '999999999999999999'].map(
    timeout => ['--timeout-seconds', timeout, fixture]), ['--timeout-seconds', '1']]) {
    const result = run(args);
    assert.equal(result.status, 64);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.stderr.length, 0);
  }
});

test('resource decoding rejects missing, malformed and contaminated evidence', () => {
  const valid = { elapsedNanoseconds: 1, userMicroseconds: 0, systemMicroseconds: 0,
    peakResidentBytes: 1024, exitCode: 0, signal: 0, timedOut: false };
  const encode = value => Buffer.from(`native-resource ${JSON.stringify(value)}\n`);
  assert.deepEqual(parseResourceReport(encode(valid)), valid);
  for (const input of [Buffer.from(''), Buffer.from('native-resource invalid\n'),
    Buffer.concat([Buffer.from('native diagnostic\n'), encode(valid)]),
    Buffer.concat([encode(valid), encode(valid)]),
    encode({ ...valid, peakResidentBytes: 0 }), encode({ ...valid, signal: -1 }),
    encode({ ...valid, elapsedNanoseconds: 1.5 }), encode({ ...valid, timedOut: 'false' }),
    encode({ ...valid, extra: 1 })]) {
    assert.throws(() => parseResourceReport(input));
  }
});
