import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

assert.equal(process.argv.length, 3, 'usage: native-launcher-compiler-smoke.mjs <native-image>');
const launcher = join(resolve(process.argv[2]), 'bin/oox');
const scratch = mkdtempSync(join(tmpdir(), 'oxide-launcher-compiler-'));
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env: { OOX_TEST_SECRET: 'must-not-leak' },
    timeout: 180000, maxBuffer: 2097152, shell: false });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return result;
}
try {
  const source = join(scratch, 'hello with spaces.oox');
  writeFileSync(source, 'fn main() { println("native launcher compiler"); }\n');
  const expected = 'native launcher compiler\n';
  const executed = run(launcher, ['run', source]);
  assert.equal(executed.status, 0, executed.stderr.toString());
  assert.equal(executed.stderr.length, 0);
  assert.equal(executed.stdout.toString(), expected);
  const destination = join(scratch, 'published build');
  const built = run(launcher, ['build', source, destination]);
  assert.equal(built.status, 0, built.stderr.toString());
  assert.equal(built.stdout.length, 0); assert.equal(built.stderr.length, 0);
  const executable = join(destination, 'program');
  const bytes = readFileSync(executable), inode = statSync(executable).ino;
  const application = run(executable, []);
  assert.equal(application.status, 0);
  assert.equal(application.stderr.length, 0);
  assert.equal(application.stdout.toString(), expected);
  const rejected = run(launcher, ['build', source, destination]);
  assert.equal(rejected.status, 1);
  assert.equal(rejected.stdout.length, 0);
  assert.match(rejected.stderr.toString(), /destination already exists/);
  assert.deepEqual(readFileSync(executable), bytes);
  assert.equal(statSync(executable).ino, inode);
  console.log(JSON.stringify({ platform: process.platform, cases: 4,
    nativeLauncherBuildAndRun: true, rustInvoked: false,
    verifiedImageExport: false, productionAccepted: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
