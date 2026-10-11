import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-http-returned-response-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-returned-http-'));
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
  const compilerSourceHashes = {};
  for (const path of imageSources) {
    const bytes = readFileSync(new URL(`../${path}`, import.meta.url));
    compilerSourceHashes[path] = hash(bytes);
    assert.equal(hash(readFileSync(join(image, 'src', path))), hash(bytes), `stale compiler image: ${path}`);
  }
  const sourceHashes = {};
  const grants = [];
  for (const name of ['http-application', 'http-public-response', 'http-public-request', 'json-string-codec', 'http-request-framing',
    'http-response-framing', 'http-router', 'http-header-fields', 'http-media-type',
    'http-form', 'http-legacy-url', 'http-body-framing', 'http-host', 'http-url-encoding', 'http-server', 'http-transport']) {
    const bytes = readFileSync(new URL(`../runtime/${name}.oox`, import.meta.url));
    const path = join(scratch, `${name}.oox`);
    writeFileSync(path, bytes);
    sourceHashes[name] = hash(bytes);
    grants.push('--source', `${name}.oox`, path);
  }
  const fixtures = [];
  for (const [driver, harness] of [
    ['http-returned-response-driver', 'runtime-http-returned-response'],
    ['http-application-driver', 'runtime-http-application'],
    ['http-router-properties', 'runtime-http-router-properties'],
    ['http-handler-recovery-driver', 'runtime-http-handler-recovery'],
  ]) {
    const bytes = readFileSync(new URL(`../runtime/${driver}.oox`, import.meta.url));
    sourceHashes[driver] = hash(bytes);
    const input = join(scratch, `${driver}.oox`);
    writeFileSync(input, bytes);
    const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler', ...grants]);
    const source = join(scratch, `${driver}.c`);
    writeFileSync(source, c);
    const expected = readFileSync(new URL(`../harnesses/${harness}.ooxh`, import.meta.url), 'utf8')
      .split('\n').filter(line => line.startsWith('expect-output '))
      .map(line => JSON.parse(line.slice('expect-output '.length))).join('\n') + '\n';
    assert.ok(expected.length > 1);
    for (const sanitized of [false, true]) {
      const executable = join(scratch, `${driver}-${sanitized}`);
      const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
      run('/usr/bin/cc', ['-std=c11', ...flags, source, '-o', executable], { PATH: '/usr/bin:/bin' });
      const runtimeGrants = driver === 'http-handler-recovery-driver' ? ['--listen', '127.0.0.1:0', '1000'] : [];
      assert.equal(run(executable, runtimeGrants, sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {}).toString(), expected);
    }
    fixtures.push({ driver, sourceSha256: hash(bytes), cSha256: hash(c), outputSha256: hash(expected) });
  }
  const recoveryDriver = readFileSync(new URL('../runtime/http-handler-recovery-driver.oox', import.meta.url), 'utf8');
  const fatalSource = recoveryDriver.slice(0, recoveryDriver.indexOf('fn main()'))
    .replace('Runtime.fail("private returned failure");', 'while true {}') + `
fn main() {
    let application = HttpApplication router: recoveryRouter() body: 64 headers: 4 head: 512;
    let response = [application dispatch: recoveryFrame("GET", "/returned")];
    println("quota incorrectly recovered");
}
`;
  assert.ok(fatalSource.includes('while true {}'));
  const fatalInput = join(scratch, 'fatal-handler.oox');
  writeFileSync(fatalInput, fatalSource);
  const fatalC = run(join(image, 'bin/oox'), ['compile', fatalInput, '--resource-profile', 'compiler', ...grants]);
  const fatalPath = join(scratch, 'fatal-handler.c');
  writeFileSync(fatalPath, fatalC);
  for (const sanitized of [false, true]) {
    const executable = join(scratch, `fatal-handler-${sanitized}`);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, fatalPath, '-o', executable], { PATH: '/usr/bin:/bin' });
    const result = spawnSync(executable, ['--listen', '127.0.0.1:0', '1000'], {
      cwd: scratch, env: { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' }, timeout: 240000,
    });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 1);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.stderr.toString(), 'native-error: instruction budget exceeded\n');
  }
  console.log(JSON.stringify({ compilerSourceHashes, sourceHashes, fixtures,
    variants: ['normal', 'asan-ubsan'], returnedResponseDispatch: true,
    borrowedReplyCompatibility: true, publicRequestDispatch: true, headAndRoutingVerified: true,
    headerAndBodyLimitsVerified: true, invalidSignatureAdmissionRejected: true,
    routerPropertyCases: 728,
    rustLauncherUsed: false, productionListenerMigrated: false,
    requestLocalFailureContainment: true, handlerRecoveryAssertions: 19,
    handlerQuotaExhaustionRemainsFatal: true,
    fatalHandlerSourceSha256: hash(fatalSource), fatalHandlerCSha256: hash(fatalC),
    fileFactoryMigrated: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
