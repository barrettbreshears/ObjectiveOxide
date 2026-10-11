import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-sha256-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)),
  readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-sha256-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
let sequence = 0, vectors = 0, faults = 0, artifacts = 0;
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString()); return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout.toString();
}
function compile(source, grants = []) {
  const input = join(scratch, `digest-${sequence++}.oox`); writeFileSync(input, source);
  return run(join(image, manifest.commandEntrypoint), ['compile', input, '--resource-profile', 'compiler', ...grants]);
}
function build(c, sanitized) {
  const path = join(scratch, 'case.c'), binary = join(scratch, 'case'); writeFileSync(path, c);
  const crypto = process.platform === 'darwin' || !/^#define OOX_LINK_CRYPTO 1$/m.test(c) ? [] : ['-lcrypto'];
  run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary, ...crypto]);
  return binary;
}
function replaceOnce(c, from, to) {
  assert.equal(c.split(from).length, 2, 'unique digest injection boundary required'); return c.replace(from, to);
}
function rejected(binary, args, diagnostic) {
  const result = invoke(binary, args);
  assert.equal(result.status, 1, result.stderr.toString()); assert.equal(result.stdout.length, 0);
  assert.ok(result.stderr.toString().includes(diagnostic), result.stderr.toString()); faults++;
}
try {
  const fixture = compile(readFileSync(new URL('../fixtures/crypto-sha256.oox', import.meta.url), 'utf8'));
  const expected = [digest(Buffer.alloc(0)), digest(Buffer.from('abc')), '3',
    digest(Buffer.from('abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq')),
    digest(Buffer.from(Array.from({ length: 256 }, (_, i) => i))), 'global function', ''].join('\n');
  const file = compile('fn main() { let bytes = File.readBytes("input"); println(Bytes.sha256(bytes)); println(Bytes.length(bytes)); }');
  const simple = compile('fn main() { println(Bytes.sha256(Bytes.empty())); }');
  const retained = compile(`class Holder { var hash: String; init value: String { self.hash = value; } }
    fn main() {
      let hash = Bytes.sha256(Bytes.fromUtf8("abc")); let holder = Holder value: Bytes.sha256(Bytes.empty());
      let seed = Bytes.fromByte(255); let i = 0;
      while Number.isPositive(Number.subtract(15, i)) { seed = Bytes.concat(seed, seed); i = Number.add(i, 1); }
      i = 0;
      while Number.isPositive(Number.subtract(1024, i)) { let garbage = Bytes.concat(seed, seed); Bytes.sha256(garbage); i = Number.add(i, 1); }
      println(hash); println(holder.hash);
    }`);
  const without = compile('fn main() { println("no crypto dependency"); }');
  assert.ok(!/^#define OOX_LINK_CRYPTO 1$/m.test(without));
  assert.ok(!without.includes('#include <openssl/sha.h>'));
  const sources = ['runtime/artifact-digest.oox', 'runtime/source-path.oox'].flatMap(path =>
    ['--source', path, fileURLToPath(new URL('../' + path, import.meta.url))]);
  const artifact = compile(`import "runtime/artifact-digest.oox";
    fn main() { let verifier = ArtifactDigest;
      println([verifier verify: Config.get("path") expected: Config.get("expected") bytes: Number.parse(Config.get("limit"))]);
    }`, sources);
  const path = join(scratch, 'input.bin');
  for (const sanitized of [false, true]) {
    assert.equal(run(build(fixture, sanitized), []), expected);
    const binary = build(file, sanitized);
    const cases = [Buffer.alloc(0), Buffer.from([0]), Buffer.from([255]), Buffer.from('雪😀'),
      ...[55, 56, 63, 64, 65, 119, 120, 127, 128, 129, 4096, 1000000, 8388608].map(length =>
        Buffer.from(Array.from({ length }, (_, i) => (i * 37 + 11) & 255)))];
    for (const bytes of cases) {
      writeFileSync(path, bytes);
      assert.equal(run(binary, ['--asset', 'input', path]), digest(bytes) + '\n' + bytes.length + '\n'); vectors++;
    }
    const verifier = build(artifact, sanitized);
    const original = Buffer.from(Array.from({ length: 256 }, (_, i) => i));
    const expectedHash = digest(original);
    for (const [bytes, key, expected, limit, grant, diagnostic] of [
      [original, 'input.bin', expectedHash, '256', 'input.bin', ''],
      [Buffer.from([0, 1]), 'input.bin', expectedHash, '256', 'input.bin', 'artifact digest mismatch'],
      [original, 'input.bin', expectedHash, '255', 'input.bin', 'artifact snapshot too large'],
      [Buffer.alloc(0), 'input.bin', digest(Buffer.alloc(0)), '0', 'input.bin', ''],
      [original, 'input.bin', expectedHash, '256', 'unrelated', 'artifact snapshot not granted'],
      [original, '../escape', expectedHash, '256', 'input.bin', 'unsafe source path'],
      [original, 'input.bin', expectedHash, '-1', 'input.bin', 'invalid artifact byte limit'],
      [original, 'input.bin', expectedHash, '-9223372036854775808', 'input.bin', 'invalid artifact byte limit'],
      [original, 'input.bin', expectedHash, '9223372036854775807', 'input.bin', 'invalid artifact byte limit'],
      [original, 'input.bin', expectedHash, '8388609', 'input.bin', 'invalid artifact byte limit'],
      [original, 'input.bin', expectedHash.toUpperCase(), '256', 'input.bin', 'invalid artifact digest'],
      [original, 'input.bin', expectedHash + '0', '256', 'input.bin', 'invalid artifact digest'],
      [original, 'input.bin', expectedHash.slice(1), '256', 'input.bin', 'invalid artifact digest'],
      [original, 'input.bin', '雪' + expectedHash.slice(1), '256', 'input.bin', 'invalid artifact digest'],
    ]) {
      writeFileSync(path, bytes);
      assert.equal(run(verifier, ['--asset', grant, path, '--config', 'path', key,
        '--config', 'expected', expected, '--config', 'limit', limit]), diagnostic + '\n'); artifacts++;
    }
    assert.equal(run(build(retained, sanitized), []), digest(Buffer.from('abc')) + '\n' + digest(Buffer.alloc(0)) + '\n');
    assert.equal(run(build(without, sanitized), []), 'no crypto dependency\n');
    const provider = process.platform === 'darwin' ? 'CC_SHA256(input.bytes,(CC_LONG)input.length,digest)' : 'SHA256(input.bytes,input.length,digest)';
    rejected(build(replaceOnce(simple, provider, 'NULL'), sanitized), [], 'SHA-256 provider unavailable');
    rejected(build(replaceOnce(simple, 'input=bytes_value(input);if(input.length>8388608)', 'input=bytes_value(input);input.length=8388609;if(input.length>8388608)'), sanitized), [], 'digest byte limit exceeded');
    rejected(build(replaceOnce(simple, 'unsigned char digest[32];tick();', 'unsigned char digest[32];steps=instruction_limit;tick();'), sanitized), [], 'instruction budget exceeded');
    rejected(build(replaceOnce(simple, 'tick();V result=span(reserve(64),64);', 'steps=instruction_limit;tick();V result=span(reserve(64),64);'), sanitized), [], 'instruction budget exceeded');
  }
  const application = join(scratch, 'installed.oox');
  writeFileSync(application, 'fn main() { println(Bytes.sha256(Bytes.fromUtf8("abc"))); }');
  assert.equal(run(join(image, manifest.commandEntrypoint), ['run', application, '--resource-profile', 'compiler']), digest(Buffer.from('abc')) + '\n');
  const directory = join(scratch, 'built');
  run(join(image, manifest.commandEntrypoint), ['build', application, directory, '--resource-profile', 'compiler']);
  assert.equal(run(join(directory, 'program'), []), digest(Buffer.from('abc')) + '\n');
  for (const expression of ['Bytes.sha256()', 'Bytes.sha256(Bytes.empty(), Bytes.empty())', 'Bytes.sha256("text")', 'Bytes.sha256(1)', 'Bytes.sha224(Bytes.empty())']) {
    writeFileSync(application, `fn main() { println(${expression}); }`);
    const result = invoke(join(image, manifest.commandEntrypoint), ['compile', application, '--resource-profile', 'compiler']);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /Bytes|String|Number|unsupported bootstrap bytecode static call/);
  }
  console.log(JSON.stringify({ platform: process.platform, normalAndSanitized: true, vectors, faultCases: faults,
    compilerRejections: 5, artifactCases: artifacts, exactEightMiB: true, retainedDigestCollection: true, installedRunAndBuild: true,
    nonDigestProgramsHaveNoCryptoDependency: true, authenticityVerified: false, productionHostMigrated: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
