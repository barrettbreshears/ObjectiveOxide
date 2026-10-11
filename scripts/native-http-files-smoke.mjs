import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync, unlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { createConnection } from 'node:net';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-http-files-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-http-files-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
const octets = Buffer.from(Array.from({ length: 256 }, (_, i) => i));
const grants = [];
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
function build(name, source) {
  const input = join(scratch, name + '.oox');
  writeFileSync(input, source);
  const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler', ...grants]);
  const path = join(scratch, name + '.c');
  writeFileSync(path, c);
  return [false, true].map(sanitized => {
    const executable = join(scratch, name + '-' + sanitized);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', executable]);
    return executable;
  });
}
function response(code, reason, length, fields = '', body = Buffer.alloc(0)) {
  return Buffer.concat([Buffer.from(`HTTP/1.1 ${code} ${reason}\r\nContent-Length: ${length}\r\n${fields}Connection: close\r\n\r\n`), body]);
}
const type = 'Content-Type: application/octet-stream\r\n';
const fallback = response(500, 'Internal Server Error', 0);
const cases = [
  ['GET', '/file', response(200, 'OK', 256, type, octets), ''],
  ['HEAD', '/file', response(200, 'OK', 256, type), ''],
  ['GET', '/empty', response(200, 'OK', 0, type), ''],
  ['GET', '/missing', response(404, 'Not Found', 0, type), ''],
  ['GET', '/unsafe', fallback, 'unsafe source path'],
  ['GET', '/large', fallback, 'response body too large'],
  ['HEAD', '/large', fallback, 'response body too large'],
  ['GET', '/mime', fallback, 'invalid response header'],
  ['GET', '/reserved', fallback, 'response framing header is reserved'],
  ['GET', '/bodyless', fallback, '204 response must be empty'],
  ['GET', '/failed', fallback, 'HTTP handler failed'],
  ['GET', '/secured', response(200, 'OK', 256, type + 'Set-Cookie: asset=one; Path=/; HttpOnly; Secure; SameSite=Lax\r\nX-Asset: snapshot\r\n', octets), ''],
  ['GET', '/file', response(200, 'OK', 256, type, octets), ''],
];
async function exchange(port, method, path) {
  return await new Promise((resolve, reject) => {
    const socket = createConnection({ host: '127.0.0.1', port });
    const chunks = [];
    socket.setTimeout(5000, () => socket.destroy(new Error('HTTP file response timeout')));
    socket.on('connect', () => socket.end(`${method} ${path} HTTP/1.1\r\nHost: local\r\n\r\n`));
    socket.on('data', data => chunks.push(data));
    socket.on('error', reject);
    socket.on('end', () => resolve(Buffer.concat(chunks)));
  });
}
async function wire(binary, selected, limit = 1024) {
  const asset = join(scratch, 'raw.bin');
  writeFileSync(asset, octets);
  writeFileSync(join(scratch, 'empty.bin'), Buffer.alloc(0));
  writeFileSync(join(scratch, 'large.bin'), Buffer.alloc(257, 255));
  writeFileSync(join(scratch, 'ungranted.bin'), octets);
  const child = spawn(binary, ['--asset', 'raw.bin', asset, '--asset', 'empty.bin', join(scratch, 'empty.bin'),
    '--asset', 'large.bin', join(scratch, 'large.bin'), '--listen', '127.0.0.1:0', '2000', '--connection-bytes', '1024', String(limit)], { cwd: scratch, env });
  let stdout = '', stderr = '';
  child.stdout.on('data', data => { stdout += data; });
  child.stderr.on('data', data => { stderr += data; });
  const closed = new Promise((resolve, reject) => {
    child.on('error', reject);
    child.on('close', (code, signal) => resolve({ code, signal }));
  });
  let timer;
  try {
    const port = await Promise.race([
      new Promise((resolve, reject) => {
        child.stdout.on('data', () => { const match = /^(\d+)\n/.exec(stdout); if (match) resolve(Number(match[1])); });
        child.once('close', () => reject(new Error('server closed before ready: ' + stderr)));
      }),
      new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('HTTP file readiness timeout')), 5000); }),
    ]);
    clearTimeout(timer);
    writeFileSync(asset, Buffer.from([65]));
    unlinkSync(asset);
    let expected = port + '\n';
    for (const [method, path, payload, diagnostic] of selected) {
      assert.deepEqual(await exchange(port, method, path), payload, method + ' ' + path);
      expected += (diagnostic === 'response write failed' ? 'false' : 'true') + '\n' + diagnostic + '\n';
    }
    assert.deepEqual(await closed, { code: 0, signal: null }, stderr);
    assert.equal(stderr, '');
    assert.equal(stdout, expected);
  } finally {
    clearTimeout(timer);
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
    await closed;
  }
}
try {
  for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
  for (const name of ['http-file-response', 'source-path', 'http-application', 'http-public-response',
    'http-public-request', 'json-string-codec', 'http-request-framing', 'http-response-framing', 'http-router',
    'http-header-fields', 'http-media-type', 'http-form', 'http-legacy-url', 'http-body-framing', 'http-host',
    'http-url-encoding', 'http-server', 'http-transport']) {
    const path = join(scratch, name + '.oox');
    writeFileSync(path, readFileSync(new URL('../runtime/' + name + '.oox', import.meta.url)));
    grants.push('--source', name + '.oox', path);
  }
  const fixture = build('fixture', readFileSync(new URL('../runtime/http-file-response-driver.oox', import.meta.url)));
  const text = join(scratch, 'utf8.txt');
  writeFileSync(text, readFileSync(new URL('../media/http-text-asset-utf8.txt', import.meta.url)));
  for (const binary of fixture) assert.equal(run(binary, ['--source', 'media/http-text-asset-utf8.txt', text]).toString(), 'binary HTTP response checks passed\n');
  const full = join(scratch, 'full.bin');
  writeFileSync(full, Buffer.alloc(8388608, 255));
  const boundary = build('boundary', `import "http-application.oox"; import "http-file-response.oox";
fn boundaryFile(request: &Request) -> Response {
 let value = Response.file("full.bin", "application/octet-stream");
 value = [value withCookie: "asset" value: "one"];
 return [value withHeader: "X-Asset" value: "snapshot"];
}
fn main() {
 let router = HttpRouter routes: 1 target: 128 handler: 32 bytes: 256;
 [router bind: "GET" path: "/file" callback: boundaryFile];
 let application = HttpApplication router: router body: 8388608 headers: 4 head: 512;
 let request = HttpRequestFraming body: 0 headers: 2 head: 256 line: 128;
 [request feed: "HEAD /file HTTP/1.1\\r\\nHost: local\\r\\n\\r\\n"];
 let response = [application dispatch: request];
 println(Bytes.length([response encodeBytesWithin: true body: 8388608 headers: 4 bytes: 512]));
 println(Bytes.length([response encodeBytesWithin: false body: 8388608 headers: 4 bytes: 512]));
 println(response.framing.error);
}`);
  const fullHead = response(200, 'OK', 8388608, type + 'Set-Cookie: asset=one; Path=/; HttpOnly; Secure; SameSite=Lax\r\nX-Asset: snapshot\r\n');
  for (const binary of boundary) assert.equal(run(binary, ['--asset', 'full.bin', full]).toString(), fullHead.length + '\n' + fallback.length + '\nresponse encoded bytes too large\n');
  const handlers = `import "http-server.oox"; import "http-file-response.oox";
fn assetFile(request: &Request) -> Response { return Response.file("raw.bin", "application/octet-stream"); }
fn assetEmpty(request: &Request) -> Response { return Response.file("empty.bin", "application/octet-stream"); }
fn assetMissing(request: &Request) -> Response { return Response.file("ungranted.bin", "application/octet-stream"); }
fn assetUnsafe(request: &Request) -> Response { return Response.file("../raw.bin", "application/octet-stream"); }
fn assetLarge(request: &Request) -> Response { return Response.file("large.bin", "application/octet-stream"); }
fn assetMime(request: &Request) -> Response { return Response.file("raw.bin", "bad\\nInjected: yes"); }
fn assetReserved(request: &Request) -> Response { let value = assetFile(request); return [value withHeader: "Content-Length" value: "256"]; }
fn assetBodyless(request: &Request) -> Response { let value = assetFile(request); value.status = 204; return value; }
fn assetFailed(request: &Request) -> Response { let value = assetFile(request); Runtime.fail("private binary failure"); return value; }
fn assetSecured(request: &Request) -> Response { let value = assetFile(request); value = [value withCookie: "asset" value: "one"]; return [value withHeader: "X-Asset" value: "snapshot"]; }
fn main() {
 let router = HttpRouter routes: 16 target: 128 handler: 32 bytes: 1024;
 [router bind: "GET" path: "/file" callback: assetFile]; [router bind: "GET" path: "/empty" callback: assetEmpty];
 [router bind: "GET" path: "/missing" callback: assetMissing]; [router bind: "GET" path: "/unsafe" callback: assetUnsafe];
 [router bind: "GET" path: "/large" callback: assetLarge]; [router bind: "GET" path: "/mime" callback: assetMime];
 [router bind: "GET" path: "/reserved" callback: assetReserved]; [router bind: "GET" path: "/bodyless" callback: assetBodyless];
 [router bind: "GET" path: "/failed" callback: assetFailed]; [router bind: "GET" path: "/secured" callback: assetSecured];
 let application = HttpApplication router: router body: 256 headers: 4 head: 512;
 let transport = HttpTransport body: 0 headers: 4 head: 512 line: 128;
 println(Tcp.port()); let remaining = REQUESTS;
 while Number.isPositive(remaining) { let handle = Tcp.accept(); let result = [transport exchange: handle application: application];
 println(result.written); println(result.error); Tcp.close(handle); remaining = Number.subtract(remaining, 1); }
}`;
  for (const binary of build('wire', handlers.replace('REQUESTS', String(cases.length)))) await wire(binary, cases);
  const budgetCases = [['GET', '/file', Buffer.alloc(0), 'response write failed'], cases[3]];
  for (const binary of build('budget', handlers.replace('REQUESTS', '2'))) await wire(binary, budgetCases, cases[0][2].length - 1);
  console.log(JSON.stringify({ nativeHttpFiles: true, normalAndSanitized: true, fixtureVariants: 2,
    wireRequests: cases.length * 2, budgetWireRequests: 4, allOctetsExact: true, headLengthVerified: true,
    noAmbientFallback: true, snapshotDeletionVerified: true, bodyAndHeaderFallbacksVerified: true,
    binaryFailureRecovery: true, cookiesAndHeadersRetainBytes: true, atomicWholeResponseBudgetRejection: true,
    exactEightMiBHeadAndWholeWireBoundary: true,
    fileFactoryMigrated: true, streamingImplemented: false, productionListenerMigrated: false }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
