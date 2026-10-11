import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-file-state-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)),
  readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-file-state-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
const dependencies = ['runtime/file-state.oox', 'runtime/source-path.oox'];
const sources = dependencies.flatMap(path => ['--source', path, fileURLToPath(new URL('../' + path, import.meta.url))]);
const destination = join(scratch, 'state.bin');
const output = ['--output', 'state/data', destination];
const snapshot = ['--asset', 'state/data', destination];
let sequence = 0, cases = 0;
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString());
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout.toString();
}
function compile(body) {
  const input = join(scratch, `state-${sequence++}.oox`);
  writeFileSync(input, `import "runtime/file-state.oox"; fn main() { ${body} }`);
  return run(join(image, manifest.commandEntrypoint), ['compile', input, '--resource-profile', 'compiler', ...sources]);
}
function build(c, sanitized) {
  const path = join(scratch, 'case.c'), binary = join(scratch, 'case'); writeFileSync(path, c);
  run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary]);
  return binary;
}
function replaceOnce(c, from, to) {
  assert.equal(c.split(from).length, 2, 'unique fault-injection boundary required'); return c.replace(from, to);
}
function clean() { assert.deepEqual(readdirSync(scratch).filter(name => name.startsWith('.oox-publish-')), []); }
function check(binary, grants, expected) { assert.equal(run(binary, grants), expected); clean(); cases++; }
const init = 'let state = FileState path: "state/data" fallback: Bytes.fromByte(255) bytes: 256;';
const inspect = 'println([state available]); println([state hasSnapshot]); println(Bytes.length([state read])); if Number.isPositive(Bytes.length([state read])) { println(Bytes.at([state read], 0)); } else { println(0); } println([state syncAcknowledged]); println([state diagnostic]);';
try {
  const recovery = compile(init + 'let held = [state read];' + inspect + `
    println([state replace: Bytes.fromByte(0)]); ${inspect}
    println([state replace: Bytes.fromByte(128)]); ${inspect}
    println(Bytes.at(held, 0));
    if File.existsBytes("state/data") { println(Bytes.at(File.readBytes("state/data"), 0)); }
  `);
  const seed = 'true\nfalse\n1\n255\nfalse\n\n';
  const old = 'true\ntrue\n1\n42\nfalse\n\n';
  const committed = byte => `true\ntrue\n1\n${byte}\ntrue\n\n`;
  const reader = compile(init + inspect);
  const bounds = compile(`let state = FileState path: "state/data" fallback: Bytes.empty() bytes: 1;
    println([state replace: Bytes.fromUtf8("oversized")]); println([state diagnostic]);
    println(Bytes.length([state read])); println([state replace: Bytes.fromByte(0)]); ${inspect}`);
  const corrupt = compile(`let state = FileState path: "state/data" fallback: Bytes.empty() bytes: 1;
    ${inspect} println([state replace: Bytes.empty()]); println([state diagnostic]);`);
  const empty = compile(`let state = FileState path: "state/data" fallback: Bytes.empty() bytes: 0;
    println([state replace: Bytes.empty()]); ${inspect}`);
  const byteRange = compile(init + `let body = Bytes.empty(); let i = 0;
    while Number.isPositive(Number.subtract(256, i)) { body = Bytes.concat(body, Bytes.fromByte(i)); i = Number.add(i, 1); }
    println([state replace: body]); println(Bytes.length([state read])); println(Bytes.at([state read], 255));`);
  const retained = compile(init + `let held = [state read];
    println([state replace: Bytes.fromByte(128)]);
    let garbageSeed = Bytes.fromByte(255); let i = 0;
    while Number.isPositive(Number.subtract(15, i)) { garbageSeed = Bytes.concat(garbageSeed, garbageSeed); i = Number.add(i, 1); }
    i = 0;
    while Number.isPositive(Number.subtract(1024, i)) { let garbage = Bytes.concat(garbageSeed, garbageSeed); i = Number.add(i, 1); }
    println(Bytes.at(held, 0)); println(Bytes.at([state read], 0));`);
  for (const sanitized of [false, true]) {
    let binary = build(recovery, sanitized);
    rmSync(destination, { force: true });
    check(binary, output, seed + '1\n' + committed(0) + '1\n' + committed(128) + '255\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([128]));
    // A new process must receive a new explicit snapshot, not a live read handle.
    check(build(reader, sanitized), snapshot, 'true\ntrue\n1\n128\nfalse\n\n');
    writeFileSync(destination, Buffer.from([42])); binary = build(recovery, sanitized);
    check(binary, [...output, ...snapshot], old + '1\n' + committed(0) + '1\n' + committed(128) + '42\n42\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([128]));
    writeFileSync(destination, Buffer.from([42]));
    const failed = byte => `true\ntrue\n1\n${byte}\nfalse\nstate replacement not committed\n`;
    check(binary, snapshot, old + '-1\n' + failed(42) + '-1\n' + failed(42) + '42\n42\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([42]));
    // One failed rename must preserve both states; a subsequent success clears the diagnostic.
    let c = replaceOnce(recovery, 'renameat(output->fd,pub_name,output->fd,output->name)', 'test_rename(output->fd,pub_name,output->fd,output->name)');
    c = replaceOnce(c, 'static V file_publish_bytes(V key,V body,int executable)', 'static int test_rename(int a,const char *b,int d,const char *e){static int first=1;if(first){first=0;errno=EIO;return -1;}return renameat(a,b,d,e);}\nstatic V file_publish_bytes(V key,V body,int executable)');
    check(build(c, sanitized), [...output, ...snapshot], old + '-1\n' + failed(42) + '1\n' + committed(128) + '42\n42\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([128]));
    writeFileSync(destination, Buffer.from([42]));
    c = replaceOnce(recovery, 'fsync(output->fd)', 'test_sync(output->fd)');
    c = replaceOnce(c, 'static V file_publish_bytes(V key,V body,int executable)', 'static int test_sync(int fd){static int first=1;if(first){first=0;errno=EIO;return -1;}return fsync(fd);}\nstatic V file_publish_bytes(V key,V body,int executable)');
    const uncertain = 'true\ntrue\n1\n0\nfalse\nstate replacement committed without directory sync acknowledgement\n';
    check(build(c, sanitized), [...output, ...snapshot], old + '0\n' + uncertain + '1\n' + committed(128) + '42\n42\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([128]));
    writeFileSync(destination, Buffer.from([42]));
    c = replaceOnce(recovery, 'renameat(output->fd,pub_name,output->fd,output->name)', 'test_rename(output->fd,pub_name,output->fd,output->name)');
    c = replaceOnce(c, 'static V file_publish_bytes(V key,V body,int executable)', 'static int test_rename(int a,const char *b,int d,const char *e){static int calls=0;if(++calls==2){errno=EIO;return -1;}return renameat(a,b,d,e);}\nstatic V file_publish_bytes(V key,V body,int executable)');
    check(build(c, sanitized), [...output, ...snapshot], old + '1\n' + committed(0)
      + '-1\ntrue\ntrue\n1\n0\ntrue\nstate replacement not committed\n42\n42\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([0]));
    writeFileSync(destination, Buffer.from([42]));
    check(build(retained, sanitized), [...output, ...snapshot], '1\n42\n128\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([128]));
    rmSync(destination); check(build(bounds, sanitized), output,
      '-1\nstate replacement too large\n0\n1\n' + committed(0));
    writeFileSync(destination, Buffer.from([1, 2]));
    check(build(corrupt, sanitized), [...output, ...snapshot],
      'false\nfalse\n0\n0\nfalse\nstate snapshot too large\n-1\nstate snapshot too large\n');
    assert.deepEqual(readFileSync(destination), Buffer.from([1, 2]));
    rmSync(destination); check(build(empty, sanitized), output, '1\ntrue\ntrue\n0\n0\ntrue\n\n');
    assert.equal(readFileSync(destination).length, 0);
    check(build(byteRange, sanitized), output, '1\n256\n255\n');
    assert.deepEqual(readFileSync(destination), Buffer.from(Array.from({ length: 256 }, (_, i) => i)));
  }
  const application = join(scratch, 'installed-state.oox');
  writeFileSync(application, `import "runtime/file-state.oox"; fn main() {
    ${init} println(Bytes.length([state read])); println([state replace: Bytes.fromByte(64)]);
  }`);
  const installedArgs = ['run', application, '--resource-profile', 'compiler', ...sources, '--', ...snapshot, ...output];
  assert.equal(run(join(image, manifest.commandEntrypoint), installedArgs), '256\n1\n');
  assert.deepEqual(readFileSync(destination), Buffer.from([64])); clean();
  assert.equal(run(join(image, manifest.commandEntrypoint), installedArgs), '1\n1\n');
  assert.deepEqual(readFileSync(destination), Buffer.from([64])); clean();
  console.log(JSON.stringify({ normalAndSanitized: true, cases, restartSnapshotVerified: true,
    precommitFailurePreservesMemoryAndDisk: true, committedWithoutSyncUpdatesMemory: true,
    retryClearsDiagnostic: true, immutablePriorValues: true, allOctets: true, installedRunRestartVerified: true,
    productionHostMigrated: false, physicalCrashDurabilityVerified: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
