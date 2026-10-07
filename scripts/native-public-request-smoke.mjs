import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-public-request-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-public-request-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
try {
  const sources = [
    'http-public-request', 'http-legacy-url', 'http-form', 'http-url-encoding',
    'http-request-framing', 'http-body-framing', 'http-header-fields',
    'http-media-type', 'http-host', 'json-string-codec',
  ];
  const grants = [];
  const sourceHashes = {};
  for (const name of sources) {
    const bytes = readFileSync(new URL(`../runtime/${name}.oox`, import.meta.url));
    const path = join(scratch, `${name}.oox`);
    writeFileSync(path, bytes);
    sourceHashes[name] = hash(bytes);
    grants.push('--source', `${name}.oox`, path);
  }
  const driver = readFileSync(new URL('../runtime/http-public-request-driver.oox', import.meta.url));
  sourceHashes.driver = hash(driver);
  const input = join(scratch, 'request-driver.oox');
  writeFileSync(input, driver);
  const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler', ...grants]);
  const cPath = join(scratch, 'request.c');
  writeFileSync(cPath, c);
  const expected = readFileSync(new URL('../harnesses/runtime-http-public-request.ooxh', import.meta.url), 'utf8')
    .split('\n').filter(line => line.startsWith('expect-output '))
    .map(line => JSON.parse(line.slice('expect-output '.length))).join('\n') + '\n';
  assert.ok(expected.length > 1);
  const variants = [];
  for (const sanitized of [false, true]) {
    const executable = join(scratch, sanitized ? 'request-sanitized' : 'request');
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, cPath, '-o', executable], { PATH: '/usr/bin:/bin' });
    const output = run(executable, [], sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {});
    assert.equal(output.toString(), expected);
    variants.push(sanitized ? 'asan-ubsan' : 'normal');
  }
  console.log(JSON.stringify({ sourceHashes, cSha256: hash(c), variants,
    requestClassExecuted: true, rustLauncherUsed: false,
    productionListenerMigrated: false, responseFactoryMigrated: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
