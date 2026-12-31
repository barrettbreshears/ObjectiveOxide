import assert from 'node:assert/strict';
import { chmodSync, existsSync, linkSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-file-publication-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)),
  readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-publication-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
let compiled = 0, runtimeRejections = 0, faultCases = 0;
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString());
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout.toString();
}
function compile(source) {
  const input = join(scratch, `input-${compiled++}.oox`); writeFileSync(input, source);
  return run(join(image, manifest.commandEntrypoint), ['compile', input, '--resource-profile', 'compiler']);
}
function build(c, sanitized) {
  const path = join(scratch, 'case.c'), binary = join(scratch, 'case'); writeFileSync(path, c);
  run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary]);
  return binary;
}
function denied(binary, grants, diagnostic) {
  const result = invoke(binary, grants);
  assert.equal(result.status, 1, result.stderr.toString()); assert.equal(result.stdout.length, 0);
  assert.ok(result.stderr.toString().includes(diagnostic), result.stderr.toString()); runtimeRejections++;
}
function replaceOnce(text, from, to) {
  assert.equal(text.split(from).length, 2, 'unique OS fault-injection boundary required'); return text.replace(from, to);
}
function cleanTemporary() {
  assert.deepEqual(readdirSync(scratch).filter(name => name.startsWith('.oox-publish-')), []);
}
const destination = join(scratch, 'state.bin');
const grants = ['--output', 'state/data', destination];
try {
  const fixtureSource = readFileSync(new URL('../fixtures/file-publication.oox', import.meta.url), 'utf8');
  const fixture = compile(fixtureSource);
  const simple = compile('fn main() { println(File.publishBytes("state/data", Bytes.fromUtf8("new"))); }');
  const executable = compile('fn main() { println(File.publishExecutableBytes("state/data", Bytes.fromUtf8("#!/bin/sh\\nexit 0\\n"))); }');
  const mixed = compile('fn main() { File.publishExecutableBytes("other", Bytes.empty()); println(File.publishBytes("state/data", Bytes.fromUtf8("new"))); }');
  const executableGrants = ['--output-executable', 'state/data', destination];
  const empty = compile('fn main() { println(File.publishBytes("state/data", Bytes.empty())); }');
  const emptyExecutable = compile('fn main() { println(File.publishExecutableBytes("state/data", Bytes.empty())); }');
  const octetExecutable = compile(fixtureSource.replace('File.publishBytes', 'File.publishExecutableBytes'));
  const snapshot = compile('fn main() { let old = File.readBytes("state/data"); println(File.publishBytes("state/data", Bytes.fromUtf8("new"))); println(Bytes.at(File.readBytes("state/data"), 0)); println(Bytes.at(old, 0)); }');
  const readOnly = compile('fn main() { println(File.existsBytes("state/data")); }');
  const maximum = compile('fn main() { let body = Bytes.fromByte(255); let count = 0; while Number.isPositive(Number.subtract(23, count)) { body = Bytes.concat(body, body); count = Number.add(count, 1); } println(File.publishBytes("state/data", body)); }');
  const repeated = compile('fn main() { let i = 0; while Number.isPositive(Number.subtract(256, i)) { if Number.isPositive(File.publishBytes("state/data", Bytes.fromByte(i))) {} else { Runtime.fail("publication failed"); } i = Number.add(i, 1); } println("published"); }');
  for (const sanitized of [false, true]) {
    let binary = build(fixture, sanitized);
    writeFileSync(destination, 'old'); chmodSync(destination, 0o644);
    const alias = join(scratch, 'alias.bin'); linkSync(destination, alias);
    assert.equal(run(binary, grants), '1\n');
    assert.deepEqual(readFileSync(destination), Buffer.from(Array.from({ length: 256 }, (_, i) => i)));
    assert.equal(readFileSync(alias, 'utf8'), 'old'); assert.equal(statSync(destination).mode & 0o777, 0o600);
    rmSync(alias); cleanTemporary(); rmSync(destination);
    assert.equal(run(binary, grants), '1\n', 'absent destination');
    for (const mask of ['077', '777']) {
      const masked = invoke('/bin/sh', ['-c', 'umask "$1"; shift; exec "$@"', 'publication-mask', mask, binary, ...grants]);
      assert.equal(masked.status, 0, masked.stderr.toString());
      assert.equal(masked.stdout.toString(), '1\n');
      assert.equal(masked.stderr.length, 0);
      assert.equal(statSync(destination).mode & 0o7777, 0o600);
      assert.deepEqual(readFileSync(destination), Buffer.from(Array.from({ length: 256 }, (_, i) => i)));
      cleanTemporary();
    }
    denied(binary, [], 'filesystem capability requires grants');
    denied(binary, [...grants, ...grants], 'duplicate output grant');
    denied(binary, ['--output', '../escape', destination], 'unsafe source path');
    denied(binary, ['--output', 'state/data'], 'invalid native grant arguments');
    for (const path of ['', '.', '..', scratch + '/', join(scratch, 'missing', 'file')])
      denied(binary, ['--output', 'state/data', path], path.includes('missing') ? 'output directory unavailable' : 'invalid output locator');
    mkdirSync(join(scratch, 'directory'));
    symlinkSync(destination, join(scratch, 'symlink'));
    run('/usr/bin/mkfifo', [join(scratch, 'fifo')]);
    for (const name of ['directory', 'symlink', 'fifo']) denied(binary, ['--output', 'state/data', join(scratch, name)], 'output requires regular file or absent destination');
    for (const name of ['directory', 'symlink', 'fifo']) rmSync(join(scratch, name), { recursive: true });
    const excessive = Array.from({ length: 65 }, (_, i) => ['--output', `state/${i}`, destination]).flat();
    denied(binary, excessive, 'output grant limit exceeded');
    assert.equal(run(binary, ['--asset', 'state/data', destination]), '-1\n');
    assert.equal(run(binary, ['--output', 'other', destination]), '-1\n'); cleanTemporary();
    binary = build(readOnly, sanitized);
    denied(binary, [...grants, '--asset', 'state/data', destination], 'file publication not declared');
    denied(binary, executableGrants, 'file publication not declared');
    binary = build(simple, sanitized);
    denied(binary, executableGrants, 'executable publication not declared');
    binary = build(executable, sanitized);
    writeFileSync(destination, 'old'); chmodSync(destination, 0o644);
    assert.equal(run(binary, grants), '-1\n');
    assert.equal(readFileSync(destination, 'utf8'), 'old');
    assert.equal(statSync(destination).mode & 0o7777, 0o644);
    assert.equal(run(binary, ['--asset', 'state/data', destination]), '-1\n');
    denied(binary, [...grants, ...executableGrants], 'duplicate output grant');
    denied(binary, ['--output-executable', '../escape', destination], 'unsafe source path');
    denied(binary, ['--output-executable', 'state/data'], 'invalid native grant arguments');
    for (const mask of ['077', '777']) {
      const result = invoke('/bin/sh', ['-c', 'umask "$1"; shift; exec "$@"', 'executable-mask', mask, binary, ...executableGrants]);
      assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
      assert.equal(result.stdout.toString(), '1\n');
      assert.equal(statSync(destination).mode & 0o7777, 0o755);
      assert.equal(readFileSync(destination, 'utf8'), '#!/bin/sh\nexit 0\n');
      assert.equal(run(destination, []), ''); cleanTemporary();
    }
    for (const [boundary, expectedStatus, expectedMode] of [
      ['fchmod(pub_fd,0755)', '-1\n', 0o644],
      ['fsync(pub_fd)', '-1\n', 0o644],
      ['renameat(output->fd,pub_name,output->fd,output->name)', '-1\n', 0o644],
      ['fsync(output->fd)', '0\n', 0o755],
    ]) {
      binary = build(replaceOnce(executable, boundary, '(errno=EIO,-1)'), sanitized);
      writeFileSync(destination, 'old'); chmodSync(destination, 0o644);
      assert.equal(run(binary, executableGrants), expectedStatus);
      assert.equal(statSync(destination).mode & 0o7777, expectedMode);
      assert.equal(readFileSync(destination, 'utf8'), expectedStatus === '-1\n' ? 'old' : '#!/bin/sh\nexit 0\n');
      cleanTemporary(); faultCases++;
    }
    binary = build(mixed, sanitized);
    writeFileSync(destination, 'old'); chmodSync(destination, 0o644);
    assert.equal(run(binary, executableGrants), '-1\n', 'executable grant must not authorize ordinary publication');
    assert.equal(readFileSync(destination, 'utf8'), 'old'); assert.equal(statSync(destination).mode & 0o7777, 0o644);
    binary = build(emptyExecutable, sanitized);
    assert.equal(run(binary, executableGrants), '1\n');
    assert.equal(statSync(destination).size, 0); assert.equal(statSync(destination).mode & 0o7777, 0o755);
    binary = build(octetExecutable, sanitized);
    assert.equal(run(binary, executableGrants), '1\n');
    assert.deepEqual(readFileSync(destination), Buffer.from(Array.from({ length: 256 }, (_, i) => i)));
    assert.equal(statSync(destination).mode & 0o7777, 0o755); cleanTemporary();
    binary = build(empty, sanitized); assert.equal(run(binary, grants), '1\n'); assert.equal(statSync(destination).size, 0);
    writeFileSync(destination, 'old'); binary = build(snapshot, sanitized);
    assert.equal(run(binary, [...grants, '--asset', 'state/data', destination]), '1\n111\n111\n');
    assert.equal(readFileSync(destination, 'utf8'), 'new');
    binary = build(maximum, sanitized); assert.equal(run(binary, grants), '1\n');
    const bytes = readFileSync(destination); assert.equal(bytes.length, 8388608); assert.ok(bytes.every(byte => byte === 255)); cleanTemporary();
    let stableDescriptors = replaceOnce(repeated, 'static V file_publish_bytes(V key,V body,int executable){', 'static int test_descriptors(void){int count=0;for(int fd=0;fd<1024;++fd)if(fcntl(fd,F_GETFD)>=0)++count;return count;}\nstatic V file_publish_bytes(V key,V body,int executable){int baseline=test_descriptors();');
    stableDescriptors = replaceOnce(stableDescriptors, 'return val(1,fsync(output->fd)?0:1);', 'if(test_descriptors()!=baseline)die("publication descriptor leak");return val(1,fsync(output->fd)?0:1);');
    binary = build(stableDescriptors, sanitized); assert.equal(run(binary, grants), 'published\n'); assert.deepEqual(readFileSync(destination), Buffer.from([255])); cleanTemporary();
    for (const [boundary, replacement, output, expected] of [
      ['getentropy(random,sizeof(random))', '(errno=EIO,-1)', '-1\n', 'old'],
      ['fchmod(pub_fd,0600)', '(errno=EPERM,-1)', '-1\n', 'old'],
      ['write(pub_fd,body.bytes+offset,body.length-offset)', '(errno=ENOSPC,-1)', '-1\n', 'old'],
      ['fsync(pub_fd)', '(errno=EIO,-1)', '-1\n', 'old'],
      ['renameat(output->fd,pub_name,output->fd,output->name)', '(errno=EIO,-1)', '-1\n', 'old'],
      ['fsync(output->fd)', '(errno=EIO,-1)', '0\n', 'new'],
      ['write(pub_fd,body.bytes+offset,body.length-offset)', 'test_write(pub_fd,body.bytes+offset,body.length-offset)', '1\n', 'new'],
    ]) {
      let injected = replaceOnce(simple, boundary, replacement);
      if (replacement.startsWith('test_write')) injected = replaceOnce(injected, 'static V file_publish_bytes(V key,V body,int executable)', 'static ssize_t test_write(int fd,const void *p,size_t n){static int first=1;if(first){first=0;errno=EINTR;return -1;}return write(fd,p,n>1?1:n);}\nstatic V file_publish_bytes(V key,V body,int executable)');
      binary = build(injected, sanitized); writeFileSync(destination, 'old'); chmodSync(destination, 0o644);
      assert.equal(run(binary, grants), output); assert.equal(readFileSync(destination, 'utf8'), expected);
      assert.equal(statSync(destination).mode & 0o7777, expected === 'old' ? 0o644 : 0o600);
      cleanTemporary(); faultCases++;
    }
    // Force a fatal budget error after creating the temporary; atexit must clean it.
    const fatal = replaceOnce(simple, 'pub_slot=index;', 'pub_slot=index;steps=instruction_limit;tick();');
    binary = build(fatal, sanitized); writeFileSync(destination, 'old'); denied(binary, grants, 'instruction budget exceeded');
    assert.equal(readFileSync(destination, 'utf8'), 'old'); cleanTemporary(); faultCases++;
    const collisionName = '.oox-publish-' + '0'.repeat(32);
    writeFileSync(join(scratch, collisionName), 'collision sentinel');
    const collisions = replaceOnce(simple, 'getentropy(random,sizeof(random))', '(memset(random,0,sizeof(random)),0)');
    binary = build(collisions, sanitized); assert.equal(run(binary, grants), '-1\n');
    assert.equal(readFileSync(destination, 'utf8'), 'old');
    assert.equal(readFileSync(join(scratch, collisionName), 'utf8'), 'collision sentinel');
    rmSync(join(scratch, collisionName)); cleanTemporary(); faultCases++;
    // Inject the close after fsync, leaving the separate pub_abort cleanup path intact.
    const syncedClose = 'if(fsync(pub_fd)){pub_abort();return val(1,-1);}int fd=pub_fd;if(close(fd))';
    let closeFailure = replaceOnce(simple, syncedClose, syncedClose.replace('close(fd)', 'test_close(fd)'));
    closeFailure = replaceOnce(closeFailure, 'static V file_publish_bytes(V key,V body,int executable)', 'static int test_close(int fd){(void)close(fd);errno=EIO;return -1;}\nstatic V file_publish_bytes(V key,V body,int executable)');
    binary = build(closeFailure, sanitized); denied(binary, grants, 'publication descriptor cleanup failed');
    assert.equal(readFileSync(destination, 'utf8'), 'old'); cleanTemporary(); faultCases++;
    // Pin the directory descriptor before an external locator replacement.
    mkdirSync(join(scratch, 'parent')); writeFileSync(join(scratch, 'parent', 'state'), 'old');
    const pinned = replaceOnce(simple, 'static V file_publish_bytes(V key,V body,int executable){', 'static V file_publish_bytes(V key,V body,int executable){if(rename("parent","moved")||mkdir("parent",0700))die("test directory swap");');
    binary = build(pinned, sanitized); assert.equal(run(binary, ['--output', 'state/data', 'parent/state']), '1\n');
    assert.equal(readFileSync(join(scratch, 'moved', 'state'), 'utf8'), 'new'); assert.equal(existsSync(join(scratch, 'parent', 'state')), false);
    assert.deepEqual(readdirSync(join(scratch, 'moved')), ['state']);
    rmSync(join(scratch, 'parent'), { recursive: true }); rmSync(join(scratch, 'moved'), { recursive: true }); faultCases++;
  }
  const application = join(scratch, 'application.oox'); writeFileSync(application, fixtureSource);
  assert.equal(run(join(image, manifest.commandEntrypoint), ['run', application, '--resource-profile', 'compiler', '--', ...grants]), '1\n');
  writeFileSync(application, 'fn main() { println(File.publishExecutableBytes("state/data", Bytes.fromUtf8("native executable"))); }');
  assert.equal(run(join(image, manifest.commandEntrypoint), ['run', application, '--resource-profile', 'compiler', '--', ...executableGrants]), '1\n');
  assert.equal(statSync(destination).mode & 0o7777, 0o755);
  for (const expression of ['publishBytes', 'publishExecutableBytes'].flatMap(name => [`File.${name}("state/data")`, `File.${name}("state/data", "text")`, `File.${name}(1, Bytes.empty())`])) {
    writeFileSync(application, `fn main() { ${expression}; }`);
    const result = invoke(join(image, manifest.commandEntrypoint), ['compile', application, '--resource-profile', 'compiler']);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
    assert.match(result.stderr.toString(), /File|Bytes|String/);
  }
  for (const name of ['publishBytes', 'publishExecutableBytes']) {
    const ir = `oox-bytecode 1\nmodule invalid\nentry main\nfn main\ncall File.${name} 2\npop\nend\n`;
    writeFileSync(join(scratch, 'invalid.ooxbc'), ir);
    const missingCapability = invoke(join(image, manifest.commandEntrypoint), ['lower', join(scratch, 'invalid.ooxbc'), '--resource-profile', 'compiler']);
    assert.equal(missingCapability.status, 1); assert.equal(missingCapability.stdout.length, 0);
    assert.match(missingCapability.stderr.toString(), /requires capability filesystem/);
  }
  console.log(JSON.stringify({ normalAndSanitized: true, runtimeRejections, compilerRejections: 8, faultCases, exactEightMiB: true,
    snapshotsRemainImmutable: true, readGrantsNeverWrite: true, directoryPinned: true, descriptorsStableAcross256Writes: true, installedRunVerified: true,
    restrictiveUmasksVerified: true, explicitOwnerOnlyMode: true,
    separateExecutableAuthority: true, executableModeBeforeRename: true, hostChmodRequired: false,
    physicalCrashDurabilityVerified: false, productionHostMigrated: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
