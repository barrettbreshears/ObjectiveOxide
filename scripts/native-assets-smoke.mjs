import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { createConnection } from 'node:net';
import { spawn, spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-assets-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-assets-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
const octets = Buffer.from(Array.from({ length: 256 }, (_, i) => i));
let cases = 0;
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr.toString());
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
function build(name, source) {
  const input = join(scratch, name + '.oox');
  writeFileSync(input, source);
  const c = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  const path = join(scratch, name + '.c');
  writeFileSync(path, c);
  return [false, true].map(sanitized => {
    const executable = join(scratch, name + '-' + sanitized);
    const flags = sanitized ? ['-O1', '-g', '-fno-omit-frame-pointer', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', executable]);
    return executable;
  });
}
function check(binaries, args, expected, diagnostic = '') {
  for (const binary of binaries) {
    const result = invoke(binary, args);
    assert.equal(result.status, diagnostic ? 1 : 0, result.stderr.toString());
    assert.equal(result.stdout.toString(), expected);
    assert.equal(result.stderr.toString(), diagnostic ? 'native-error: ' + diagnostic + '\n' : '');
    cases++;
  }
}
async function exchange(port) {
  return await new Promise((resolve, reject) => {
    const socket = createConnection({ host: '127.0.0.1', port });
    const chunks = [];
    socket.setTimeout(3000, () => socket.destroy(new Error('binary TCP timeout')));
    socket.on('connect', () => socket.end(Buffer.from([255])));
    socket.on('data', data => chunks.push(data));
    socket.on('error', reject);
    socket.on('end', () => resolve(Buffer.concat(chunks)));
  });
}
async function wire(binary, asset) {
  writeFileSync(asset, octets);
  const child = spawn(binary, ['--asset', 'payload.bin', asset, '--listen', '127.0.0.1:0', '1000',
    '--connection-bytes', '1', '256'], { cwd: scratch, env });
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
      new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('server readiness timeout')), 5000); }),
    ]);
    clearTimeout(timer);
    writeFileSync(asset, Buffer.from([65]));
    unlinkSync(asset);
    assert.deepEqual(await exchange(port), octets, 'startup snapshot must survive mutation and deletion');
    assert.equal((await exchange(port)).length, 0, 'over-budget binary write must send no prefix');
    assert.deepEqual(await exchange(port), octets, 'following connection must recover');
    const result = await closed;
    assert.deepEqual(result, { code: 0, signal: null }, stderr);
    assert.equal(stderr, '');
    assert.equal(stdout, port + '\ntrue\nfalse\ntrue\nfalse\ntrue\n');
    cases++;
  } finally {
    clearTimeout(timer);
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
    await closed;
  }
}
try {
  for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
  const asset = join(scratch, 'binary asset with spaces.bin');
  const text = join(scratch, 'text.txt');
  const empty = join(scratch, 'empty.bin');
  writeFileSync(asset, octets);
  writeFileSync(text, Buffer.from([195, 169, 0]));
  writeFileSync(empty, Buffer.alloc(0));
  writeFileSync(join(scratch, 'ungranted.bin'), octets);
  const reader = build('reader', 'fn main() { println(File.exists("payload.bin")); println(File.existsBytes("payload.bin")); println(File.existsBytes("ungranted.bin")); let value = File.readBytes("payload.bin"); println(Bytes.length(value)); let i = 0; while Number.isPositive(Number.subtract(256, i)) { println(Bytes.at(value, i)); i = Number.add(i, 1); } }');
  check(reader, ['--asset', 'payload.bin', asset], ['false', 'true', 'false', '256', ...Array.from({ length: 256 }, (_, i) => String(i)), ''].join('\n'));
  check(reader, ['--source', 'payload.bin', asset], '', 'invalid UTF-8 grant');
  const textRead = build('text-read', 'fn main() { println(File.read("payload.bin")); }');
  check(textRead, ['--asset', 'payload.bin', text], '', 'source grant is not text');
  const size = build('size', 'fn main() { let value = File.readBytes("payload.bin"); println(Bytes.length(value)); }');
  check(size, ['--source', 'payload.bin', text], '3\n');
  check(size, ['--asset', 'payload.bin', empty], '0\n');
  check(size, ['--asset', 'other.bin', asset], '', 'source file not granted');
  check(size, [], '', 'filesystem capability requires grants');
  for (const flag of ['--asset', '--source']) check(size, ['--asset', 'payload.bin', empty, flag, 'payload.bin', empty], '', 'duplicate source grant');
  for (const key of ['../payload.bin', '/payload.bin', './payload.bin', 'a//b', 'a\\b', 'a\nb']) check(size, ['--asset', key, asset], '', 'unsafe source path');
  const link = join(scratch, 'symlink.bin');
  symlinkSync(asset, link);
  check(size, ['--asset', 'payload.bin', link], '', 'source grant open failed');
  check(size, ['--asset', 'payload.bin', scratch], '', 'source grant requires regular file');
  const fifo = join(scratch, 'fifo');
  run('/usr/bin/mkfifo', [fifo]);
  check(size, ['--asset', 'payload.bin', fifo], '', 'source grant requires regular file');
  const large = join(scratch, 'large.bin');
  writeFileSync(large, Buffer.alloc(8388608, 255));
  check(size, ['--asset', 'payload.bin', large], '8388608\n');
  check(size, ['--source', 'text.txt', text, '--asset', 'payload.bin', large], '', 'source grant byte limit exceeded');
  writeFileSync(large, Buffer.alloc(8388609, 255));
  check(size, ['--asset', 'payload.bin', large], '', 'source grant byte limit exceeded');
  writeFileSync(large, Buffer.alloc(8388605, 255));
  check(size, ['--source', 'text.txt', text, '--asset', 'payload.bin', large], '8388605\n');
  const grants = ['--asset', 'payload.bin', empty, ...Array.from({ length: 255 }, (_, i) => [i % 2 ? '--asset' : '--source', 'files/' + i, empty]).flat()];
  check(size, grants, '0\n');
  check(size, [...grants, '--asset', 'one-more.bin', empty], '', 'source grant limit exceeded');
  const noCapability = build('no-capability', 'fn main() { println("unreachable"); }');
  check(noCapability, ['--asset', 'payload.bin', asset], '', 'filesystem capability not declared');
  const server = build('wire', 'fn main() { println(Tcp.port()); let n = 0; while Number.isPositive(Number.subtract(3, n)) { let handle = Tcp.accept(); Tcp.readByte(handle); let value = File.readBytes("payload.bin"); if String.equals(Number.toString(n), "1") { value = Bytes.concat(value, Bytes.fromByte(0)); } println(Tcp.writeBytes(handle, value)); Tcp.close(handle); n = Number.add(n, 1); } println(File.exists("payload.bin")); println(File.existsBytes("payload.bin")); }');
  for (const binary of server) await wire(binary, asset);
  for (const [expression, diagnostic] of [['File.readBytes(1)', 'expects String but got Number'], ['File.existsBytes()', 'expects 1 arguments, got 0'], ['Tcp.writeBytes(1, "text")', 'expects Bytes but got String']]) {
    const input = join(scratch, 'rejected.oox');
    writeFileSync(input, 'fn main() { ' + expression + '; }');
    const output = run(join(image, manifest.entrypoint), ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode', '--config', 'compiler.input', 'rejected.oox', '--source', 'rejected.oox', input]).toString();
    assert.ok(output.startsWith('compiler-error\n') && output.includes(diagnostic), output);
  }
  console.log(JSON.stringify({ nativeAssets: true, cases, compilerRejections: 3, allOctetsExact: true, snapshotsSurviveDeletion: true,
    textRawIsolation: true, noFilesystemFallback: true, sharedGrantLimit: 256, sharedByteLimit: 8388608,
    specialFilesRejected: true, binaryTcpPreflightAndFollowingConnection: true, normalAndSanitized: true, httpFileFactoryMigrated: false }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
