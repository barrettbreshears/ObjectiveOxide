import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { createConnection, createServer } from 'node:net';
import { setTimeout as delay } from 'node:timers/promises';
import { createHash } from 'node:crypto';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 4, 'usage: node repo-native-launcher-smoke.mjs <accepted-image> <trusted-verifier>');
const image = resolve(process.argv[2]);
const verifier = resolve(process.argv[3]);
verifyCompilerImage(image);
// The harness pins an already accepted local fixture; the launcher never derives trust.
const digest = createHash('sha256').update(readFileSync(join(image, 'manifest.json'))).digest('hex');
const launcher = new URL('../bin/oox', import.meta.url).pathname;
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-selection-smoke-'));
function invoke(args, overrides = {}) {
  const result = spawnSync('/bin/sh', [launcher, ...args], {
    cwd: scratch, env: { PATH: '/usr/bin:/bin', OOX_NATIVE_IMAGE: image, OOX_NATIVE_VERIFIER: verifier, OOX_NATIVE_MANIFEST_SHA256: digest, ...overrides },
    encoding: 'utf8', timeout: 240000, maxBuffer: 16 * 1024 * 1024,
  });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return result;
}
function accepted(args) {
  const result = invoke(args);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  return result.stdout;
}
async function verifyServe(signal = null, active = false) {
  const wire = 'HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok';
  const interim = active ? 'HTTP/1.1 100 Continue\r\n\r\n' : '';
  const request = 'GET / HTTP/1.1\r\nHost:x\r\n\r\n';
  const exchange = `let connection = Tcp.accept(); if Number.isPositive(connection) { ${interim ? `Tcp.write(connection, ${JSON.stringify(interim)});` : ''} let remaining = ${Buffer.byteLength(request)}; while Number.isPositive(remaining) { let byte = Tcp.readByte(connection); remaining = Number.subtract(remaining, 1); } println(Tcp.write(connection, ${JSON.stringify(wire)})); Tcp.close(connection); } else { return; }`;
  writeFileSync(join(scratch, 'server.oox'), `fn main() { println(Tcp.port()); ${signal ? `while true { ${exchange} }` : exchange} }\n`);
  const child = spawn('/bin/sh', [launcher, 'serve', 'server.oox', '--resource-profile', 'compiler', '--', '--listen', '127.0.0.1:0', '1000'], {
    cwd: scratch, env: { PATH: '/usr/bin:/bin', OOX_NATIVE_IMAGE: image, OOX_NATIVE_VERIFIER: verifier, OOX_NATIVE_MANIFEST_SHA256: digest },
    detached: true,
  });
  let stdout = '', stderr = '', ended = false, timedOut = false, socket, partial;
  let partialResponse = '', partialDone;
  // Only the owned test process group is killed if lifecycle regression stalls cleanup.
  const watchdog = setTimeout(() => {
    timedOut = true;
    try { process.kill(-child.pid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
  }, 25000);
  child.stdout.on('data', data => { stdout += data; });
  child.stderr.on('data', data => { stderr += data; });
  const closed = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', (code, signal) => { ended = true; resolve({ code, signal }); });
  });
  try {
    const deadline = performance.now() + 15000;
    while (!stdout.includes('\n') && !ended && performance.now() < deadline) await delay(20);
    assert.match(stdout, /^\d+\n/, stderr);
    const port = Number(stdout.split('\n')[0]);
    assert.ok(port > 0 && port <= 65535);
    const response = await new Promise((resolve, reject) => {
      let data = '';
      socket = createConnection({ host: '127.0.0.1', port });
      socket.setTimeout(3000, () => socket.destroy(new Error('native selection TCP deadline')));
      socket.on('connect', () => socket.write(request));
      socket.on('data', chunk => { data += chunk; });
      socket.once('error', reject);
      socket.once('end', () => resolve(data));
    });
    assert.equal(response, interim + wire);
    if (signal) {
      assert.equal(ended, false, 'persistent service exited before cancellation');
      if (active) {
        await new Promise((resolve, reject) => {
          partial = createConnection({ host: '127.0.0.1', port });
          partialDone = new Promise((resolve, reject) => { partial.once('end', resolve); partial.once('error', reject); });
          partialDone.catch(() => {});
          partial.setTimeout(3000, () => partial.destroy(new Error('partial request acceptance deadline')));
          partial.once('error', reject);
          partial.once('connect', () => partial.write('GET /'));
          partial.on('data', chunk => {
            partialResponse += chunk;
            if (partialResponse.length >= interim.length) {
              if (partialResponse === interim) resolve();
              else reject(new Error('unexpected partial request acknowledgement'));
            }
          });
        });
      }
      const started = performance.now();
      assert.equal(child.kill(signal), true);
      const result = await closed;
      assert.equal(timedOut, false, 'native service watchdog expired');
      const elapsedMs = Math.round((performance.now() - started) * 1000) / 1000;
      assert.deepEqual(result, { code: signal === 'SIGINT' ? 130 : 143, signal: null }, stderr);
      assert.ok(elapsedMs < 5000, `native shutdown took ${elapsedMs}ms`);
      assert.equal(stderr, '');
      assert.equal(stdout, `${port}\ntrue\n${active ? 'false\n' : ''}`);
      if (active) {
        await partialDone;
        assert.equal(partialResponse, interim, 'partial request received a final response');
      }
      const rebound = createServer();
      try {
        await new Promise((resolve, reject) => { rebound.once('error', reject); rebound.listen(port, '127.0.0.1', resolve); });
      } finally {
        await new Promise(resolve => rebound.close(resolve));
      }
      return { signal, activePartialRequest: active, partialResponseBytes: Buffer.byteLength(partialResponse), exitCode: result.code, elapsedMs, immediateRebind: true };
    }
    const result = await closed;
    assert.equal(timedOut, false, 'native service watchdog expired');
    assert.deepEqual(result, { code: 0, signal: null }, stderr);
    assert.equal(stderr, '');
    assert.equal(stdout, `${port}\ntrue\n`);
  } finally {
    socket?.destroy();
    partial?.destroy();
    if (!ended) child.kill('SIGTERM');
    try { await closed; } finally { clearTimeout(watchdog); }
  }
}
async function verifyStaticSite() {
  const grants = [];
  for (const name of ['http-file-response', 'source-path', 'http-application', 'http-public-response',
    'http-public-request', 'json-string-codec', 'http-request-framing', 'http-response-framing', 'http-router',
    'http-header-fields', 'http-media-type', 'http-form', 'http-legacy-url', 'http-body-framing', 'http-host',
    'http-url-encoding', 'http-server', 'http-transport']) {
    const path = join(scratch, `${name}.oox`);
    writeFileSync(path, readFileSync(new URL(`../runtime/${name}.oox`, import.meta.url)));
    grants.push('--source', `${name}.oox`, path);
  }
  const html = '<!doctype html><html><head><title>Personal site</title></head><body><h1>Portfolio</h1></body></html>\n';
  const css = 'body { color: #222; background: #fff; }\n';
  writeFileSync(join(scratch, 'index.html'), html);
  writeFileSync(join(scratch, 'site.css'), css);
  writeFileSync(join(scratch, 'private.txt'), 'must not be served');
  const source = `import "http-server.oox"; import "http-file-response.oox";
fn home(request: &Request) -> Response { return Response.file("index.html", "text/html"); }
fn style(request: &Request) -> Response { return Response.file("site.css", "text/css"); }
fn privateFile(request: &Request) -> Response { return Response.file("private.txt", "text/plain"); }
fn main() {
 let router = HttpRouter routes: 3 target: 128 handler: 32 bytes: 1024;
 [router bind: "GET" path: "/" callback: home];
 [router bind: "GET" path: "/site.css" callback: style];
 [router bind: "GET" path: "/private.txt" callback: privateFile];
 let application = HttpApplication router: router body: 1024 headers: 4 head: 512;
 let transport = HttpTransport body: 0 headers: 4 head: 512 line: 128;
 println(Tcp.port()); let remaining = 5;
 while Number.isPositive(remaining) {
  let handle = Tcp.accept(); let result = [transport exchange: handle application: application];
  println(result.written); println(result.error); Tcp.close(handle);
  remaining = Number.subtract(remaining, 1);
 }
}`;
  writeFileSync(join(scratch, 'personal-site.oox'), source);
  const child = spawn('/bin/sh', [launcher, 'serve', 'personal-site.oox', '--resource-profile', 'compiler', ...grants,
    '--', '--listen', '127.0.0.1:0', '1000', '--asset', 'index.html', join(scratch, 'index.html'),
    '--asset', 'site.css', join(scratch, 'site.css')], {
    cwd: scratch, detached: true,
    env: { PATH: '/usr/bin:/bin', OOX_NATIVE_IMAGE: image, OOX_NATIVE_VERIFIER: verifier, OOX_NATIVE_MANIFEST_SHA256: digest },
  });
  let stdout = '', stderr = '', ended = false, timedOut = false;
  const sockets = new Set();
  child.stdout.on('data', data => { stdout += data; });
  child.stderr.on('data', data => { stderr += data; });
  const closed = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', (code, signal) => { ended = true; resolve({ code, signal }); });
  });
  const watchdog = setTimeout(() => {
    timedOut = true;
    try { process.kill(-child.pid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
  }, 60000);
  try {
    const deadline = performance.now() + 45000;
    while (!stdout.includes('\n') && !ended && performance.now() < deadline) await delay(20);
    assert.match(stdout, /^\d+\n/, stderr);
    const port = Number(stdout.split('\n')[0]);
    assert.ok(port > 0 && port <= 65535);
    const cases = [['GET', '/', 200, 'text/html', html], ['HEAD', '/', 200, 'text/html', html],
      ['GET', '/site.css', 200, 'text/css', css], ['GET', '/private.txt', 404, 'text/plain', ''],
      ['GET', '/', 200, 'text/html', html]];
    for (const [method, path, status, type, body] of cases) {
      const actual = await new Promise((resolve, reject) => {
        const socket = createConnection({ host: '127.0.0.1', port });
        sockets.add(socket);
        const chunks = [];
        socket.setTimeout(5000, () => socket.destroy(new Error('static site response timeout')));
        socket.on('connect', () => socket.end(`${method} ${path} HTTP/1.1\r\nHost: local\r\n\r\n`));
        socket.on('data', data => chunks.push(data));
        socket.on('error', reject);
        socket.on('close', () => sockets.delete(socket));
        socket.on('end', () => resolve(Buffer.concat(chunks)));
      });
      const expected = `HTTP/1.1 ${status} ${status === 200 ? 'OK' : 'Not Found'}\r\nContent-Length: ${Buffer.byteLength(body)}\r\nContent-Type: ${type}\r\nConnection: close\r\n\r\n${method === 'HEAD' ? '' : body}`;
      assert.deepEqual(actual, Buffer.from(expected), `${method} ${path}`);
    }
    assert.deepEqual(await closed, { code: 0, signal: null }, stderr);
    assert.equal(timedOut, false);
    assert.equal(stderr, '');
    assert.equal(stdout, `${port}\n${'true\n\n'.repeat(cases.length)}`);
    return { requests: cases.length, exactHtmlAndCss: true, headLengthAndEmptyBody: true,
      ungrantedAmbientFileDenied: true, postDenialRecovery: true, cleanExit: true };
  } finally {
    for (const socket of sockets) socket.destroy();
    if (!ended) child.kill('SIGTERM');
    try { await closed; } finally { clearTimeout(watchdog); }
  }
}
try {
  writeFileSync(join(scratch, 'app with spaces.oox'), 'fn main() { println(String.concat("native ", "selection")); }\n');
  const source = 'app with spaces.oox';
  const bytecode = accepted(['bytecode', source, '--resource-profile', 'compiler']);
  assert.ok(bytecode.startsWith('oox-bytecode 1\n'));
  writeFileSync(join(scratch, 'app.ooxbc'), bytecode);
  const c = accepted(['compile', source, '--resource-profile', 'compiler']);
  assert.ok(c.startsWith('#define _POSIX_C_SOURCE 200809L\n'));
  assert.equal(accepted(['lower', 'app.ooxbc', '--resource-profile', 'compiler']), c);
  assert.equal(accepted(['run', source, '--resource-profile', 'compiler']), 'native selection\n');
  assert.equal(accepted(['build', source, 'new build', '--resource-profile', 'compiler']), '');
  const built = spawnSync(join(scratch, 'new build/program'), [], { env: {}, encoding: 'utf8', timeout: 10000 });
  assert.ifError(built.error);
  assert.equal(built.status, 0, built.stderr);
  assert.equal(built.stdout, 'native selection\n');
  const programPath = join(scratch, 'new build/program');
  const programBytes = readFileSync(programPath);
  const programStat = statSync(programPath);
  const outputEntries = readdirSync(join(scratch, 'new build')).sort();
  writeFileSync(join(scratch, 'invalid.oox'), 'fn main() { MissingFunction(); }\n');
  const nativeFailures = [];
  for (const command of ['compile', 'run', 'build']) {
    const args = [command, 'invalid.oox', ...(command === 'build' ? ['new build'] : []), '--resource-profile', 'compiler'];
    const direct = spawnSync(join(image, 'bin/oox'), args, {
      cwd: scratch, env: { PATH: '/usr/bin:/bin' }, encoding: 'utf8', timeout: 240000, maxBuffer: 16 * 1024 * 1024,
    });
    assert.ifError(direct.error);
    assert.equal(direct.signal, null);
    assert.ok(direct.status > 0, `${command} unexpectedly accepted invalid source`);
    assert.equal(direct.stdout, '');
    assert.notEqual(direct.stderr, '');
    const selected = invoke(args);
    assert.ifError(selected.error);
    assert.deepEqual({ status: selected.status, signal: selected.signal, stdout: selected.stdout, stderr: selected.stderr },
      { status: direct.status, signal: direct.signal, stdout: direct.stdout, stderr: direct.stderr });
    assert.deepEqual(readFileSync(programPath), programBytes);
    const after = statSync(programPath);
    assert.equal(after.ino, programStat.ino);
    assert.equal(after.mode, programStat.mode);
    assert.deepEqual(readdirSync(join(scratch, 'new build')).sort(), outputEntries);
    nativeFailures.push({ command, exitCode: selected.status, exactNativeDiagnostic: true, existingProgramPreserved: true });
  }
  const recovered = spawnSync(programPath, [], { env: {}, encoding: 'utf8', timeout: 10000 });
  assert.ifError(recovered.error);
  assert.equal(recovered.status, 0, recovered.stderr);
  assert.equal(recovered.stdout, 'native selection\n');
  assert.equal(accepted(['compile', source, '--resource-profile', 'compiler']), c);
  await verifyServe();
  const cancellations = [];
  for (const signal of ['SIGINT', 'SIGTERM']) {
    for (const active of [false, true]) cancellations.push(await verifyServe(signal, active));
  }
  const staticSite = await verifyStaticSite();
  for (const args of [['release'], ['run', source]]) {
    const result = invoke(args, args[0] === 'run' ? { OOX_NATIVE_MANIFEST_SHA256: '0'.repeat(64) } : {});
    assert.notEqual(result.status, 0);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /no Rust fallback/);
  }
  const emptySelection = invoke(['run', source], { OOX_NATIVE_IMAGE: '', OOX_NATIVE_VERIFIER: '', OOX_NATIVE_MANIFEST_SHA256: '' });
  assert.equal(emptySelection.status, 1);
  assert.equal(emptySelection.stdout, '');
  assert.match(emptySelection.stderr, /native selection requires image, verifier and trusted manifest digest/);
  const candidate = join(scratch, 'tampered image');
  cpSync(image, candidate, { recursive: true });
  const marker = join(scratch, 'candidate-executed');
  writeFileSync(join(candidate, 'bin/oox'), `#!/bin/sh\n: > '${marker}'\n`, { mode: 0o755 });
  const rejected = invoke(['run', source], { OOX_NATIVE_IMAGE: candidate });
  assert.notEqual(rejected.status, 0);
  assert.equal(rejected.stdout, '');
  assert.equal(existsSync(marker), false);
  console.log(JSON.stringify({ platform: process.platform, architecture: process.arch, manifestSha256: digest, nativeSelection: true, commands: ['bytecode', 'compile', 'lower', 'run', 'build', 'serve'], nativeFailures, postFailureRecovery: true, exactTcpResponse: true, cancellations, staticSite, pinnedDigestRejection: true, emptySelectionNoFallback: true, tamperedLauncherNotExecuted: true, unsupportedCommandNoFallback: true, defaultRustHostRemoved: false, checkExecRaceProtection: false }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
