import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: native-directory-snapshot-smoke.mjs <fresh-native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-directory-snapshot-'));
const input = join(scratch, 'input');
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
let cases = 0, faults = 0, compilerRejections = 0;
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString()); return result;
}
function successful(command, args) {
  const result = invoke(command, args); assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0); return result.stdout.toString();
}
function compile(source) {
  const path = join(scratch, 'source.oox'); writeFileSync(path, source);
  return successful(join(image, 'bin/oox'), ['compile', path, '--resource-profile', 'compiler']);
}
function build(c, sanitized) {
  const path = join(scratch, 'case.c'), binary = join(scratch, 'case'); writeFileSync(path, c);
  successful('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary]);
  return binary;
}
function inject(c, from, to) { assert.equal(c.split(from).length, 2); return c.replace(from, to); }
function denied(binary, grants, pattern) {
  const result = invoke(binary, grants); assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
  assert.match(result.stderr.toString(), pattern); cases++;
}
try {
  mkdirSync(input, { mode: 0o700 });
  const file = join(scratch, 'file'); writeFileSync(file, 'abc');
  const source = 'fn snapshotMode(path: &String) -> Bool { return true; } fn main() { println(Number.add(Directory.snapshotMode("image"), 0)); }';
  const basic = compile(source);
  const identity = compile('fn snapshotIdentity(path: &String) -> Bool { return true; } fn main() { println(String.concat(Directory.snapshotIdentity("image"), "")); }');
  const undeclared = compile('fn main() { println(Bytes.length(File.readBytes("image"))); }');
  assert.ok(!undeclared.includes('static Grant read_dirs[32];'));
  const outputOnly = compile('fn main() { if false { File.publishBytes("out", Bytes.empty()); } println(Directory.snapshotMode("image")); }');
  const newOnly = compile('fn main() { if false { Directory.createNew("new"); } println(Directory.snapshotMode("image")); }');
  const fileRead = compile('fn main() { if false { Directory.snapshotMode("image"); } println(Bytes.length(File.readBytes("image"))); }');
  const publish = compile('fn main() { if false { Directory.snapshotMode("image"); } println(File.publishBytes("image", Bytes.empty())); }');
  const create = compile('fn main() { if false { Directory.snapshotMode("image"); } println(Directory.createNew("image")); }');
  const churn = compile('fn main() { let b = Bytes.fromByte(0); let i = 0; while Number.isPositive(Number.subtract(16, i)) { b = Bytes.concat(b, b); i = Number.add(i, 1); } i = 0; while Number.isPositive(Number.subtract(500, i)) { b = Bytes.concat(b, Bytes.fromByte(1)); i = Number.add(i, 1); } println(Directory.snapshotMode("image")); }');
  for (const sanitized of [false, true]) {
    denied(build(undeclared, sanitized), ['--directory-read', 'image', input], /directory snapshots not declared/);
    let binary = build(basic, sanitized);
    for (const mode of [0o600, 0o700, 0o755, 0o1700]) {
      chmodSync(input, mode);
      assert.equal(successful(binary, ['--directory-read', 'image', input]), `${mode}\n`);
      assert.equal(statSync(input).mode & 0o7777, mode); cases++;
    }
    chmodSync(input, 0o700);
    denied(binary, [], /filesystem capability requires grants/);
    denied(binary, ['--directory-read', 'other', input], /directory snapshot not granted/);
    denied(binary, ['--directory-read', '../image', input], /unsafe source path/);
    denied(binary, ['--directory-read', 'image', file], /directory snapshot open failed/);
    denied(binary, ['--directory-read', 'image', input, '--directory-read', 'image', input], /duplicate directory snapshot grant/);
    denied(binary, ['--source', 'image', file], /directory snapshot not granted/);
    const alias = join(scratch, 'alias'); symlinkSync(input, alias);
    denied(binary, ['--directory-read', 'image', alias], /directory snapshot open failed/);
    denied(binary, ['--directory-read', 'image', alias + '/'], /invalid directory snapshot locator/); rmSync(alias);
    const grants = Array.from({ length: 32 }, (_, i) => ['--directory-read', i ? `dir${i}` : 'image', input]).flat();
    assert.equal(successful(binary, grants), '448\n'); cases++;
    denied(binary, [...grants, '--directory-read', 'extra', input], /directory snapshot grant limit exceeded/);
    binary = build(outputOnly, sanitized); denied(binary, ['--output', 'image', join(scratch, 'unused')], /directory snapshot not granted/);
    binary = build(newOnly, sanitized); denied(binary, ['--directory-new', 'image', join(scratch, 'uncreated')], /directory snapshot not granted/);
    binary = build(fileRead, sanitized); denied(binary, ['--directory-read', 'image', input], /source file not granted/);
    binary = build(create, sanitized);
    assert.equal(successful(binary, ['--directory-read', 'image', input]), '-1\n'); cases++;
    binary = build(publish, sanitized);
    assert.equal(successful(binary, ['--directory-read', 'image', input]), '-1\n'); cases++;
    binary = build(churn, sanitized); assert.equal(successful(binary, ['--directory-read', 'image', input]), '448\n'); cases++;
    const original = statSync(input, { bigint: true });
    const expectedIdentity = `${original.dev}:${original.ino}\n`;
    binary = build(identity, sanitized);
    assert.equal(successful(binary, ['--directory-read', 'image', input]), expectedIdentity); cases++;
    denied(binary, ['--source', 'image', file], /directory snapshot not granted/);
    denied(binary, ['--directory-read', 'other', input], /directory snapshot not granted/);
    const identityChurn = inject(churn, 'directory_mode(args[0])', 'directory_read_identity(args[0])');
    binary = build(identityChurn, sanitized);
    assert.equal(successful(binary, ['--directory-read', 'image', input]), expectedIdentity); cases++;
    binary = build(inject(identity, 'static V directory_read_identity(V key){', 'static V directory_read_identity(V key){if(rename("input","prior")||mkdir("input",0700))die("test identity replacement");'), sanitized);
    assert.equal(successful(binary, ['--directory-read', 'image', input]), expectedIdentity);
    assert.notEqual(statSync(input, { bigint: true }).ino, original.ino);
    rmSync(join(scratch, 'prior'), { recursive: true }); faults++;
    for (const mutation of [
      'if(chmod("input",0755))die("test chmod");',
      'if(rename("input","prior")||mkdir("input",0755))die("test replacement");',
    ]) {
      chmodSync(input, 0o700);
      binary = build(inject(basic, 'static V directory_mode(V key){', 'static V directory_mode(V key){' + mutation), sanitized);
      assert.equal(successful(binary, ['--directory-read', 'image', input]), '448\n');
      assert.equal(statSync(input).mode & 0o7777, 0o755);
      rmSync(join(scratch, 'prior'), { recursive: true, force: true }); faults++;
    }
    for (const [from, to, diagnostic] of [
      ['fstat(fd,&st)||!S_ISDIR(st.st_mode)', '(errno=EIO,-1)||!S_ISDIR(st.st_mode)', /directory snapshot requires directory/],
      ['if(close(fd))die("directory snapshot cleanup failed");', 'if((close(fd),errno=EIO,-1))die("directory snapshot cleanup failed");', /directory snapshot cleanup failed/],
    ]) {
      binary = build(inject(basic, from, to), sanitized);
      denied(binary, ['--directory-read', 'image', input], diagnostic); faults++;
    }
    for (const failure of ['-1', '42']) {
      binary = build(inject(identity, 'snprintf(read_ids[read_dir_count],42,"%ju:%ju",(uintmax_t)st.st_dev,(uintmax_t)st.st_ino)', failure), sanitized);
      denied(binary, ['--directory-read', 'image', input], /directory snapshot identity failed/); faults++;
    }
    chmodSync(input, 0o700);
    const bounded = inject(basic, 'static void read_directory(V key,char *path){', 'static void read_directory(V key,char *path){struct rlimit small={16,16};if(setrlimit(RLIMIT_NOFILE,&small))die("test descriptor limit");');
    binary = build(inject(bounded, '#include <stdint.h>', '#include <stdint.h>\n#include <sys/resource.h>'), sanitized);
    assert.equal(successful(binary, grants), '448\n'); cases++;
  }
  const path = join(scratch, 'source.oox'); writeFileSync(path, source);
  assert.equal(successful(join(image, 'bin/oox'), ['run', path, '--', '--directory-read', 'image', input]), '448\n'); cases++;
  for (const expression of ['Directory.snapshotMode()', 'Directory.snapshotMode(1)', 'Directory.snapshotMode(Bytes.empty())', 'Directory.snapshotMode("image", "other")', 'Directory.snapshotIdentity()', 'Directory.snapshotIdentity(1)', 'Directory.snapshotIdentity(Bytes.empty())', 'Directory.snapshotIdentity("image", "other")', 'Number.add(Directory.snapshotIdentity("image"), 1)']) {
    writeFileSync(path, `fn main() { ${expression}; }`);
    const result = invoke(join(image, 'bin/oox'), ['compile', path]);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); compilerRejections++;
  }
  const ir = join(scratch, 'missing-capability.ooxbc');
  writeFileSync(ir, 'oox-bytecode 1\nentry main\nfn main\ncall Directory.snapshotMode 1\npop\nend\n');
  const result = invoke(join(image, 'bin/oox'), ['lower', ir]);
  assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /requires capability filesystem/); compilerRejections++;
  writeFileSync(ir, 'oox-bytecode 1\nentry main\nfn main\ncall Directory.snapshotIdentity 1\npop\nend\n');
  const missingIdentityCapability = invoke(join(image, 'bin/oox'), ['lower', ir]);
  assert.equal(missingIdentityCapability.status, 1); assert.equal(missingIdentityCapability.stdout.length, 0);
  assert.match(missingIdentityCapability.stderr.toString(), /requires capability filesystem/); compilerRejections++;
  console.log(JSON.stringify({ cases, faults, compilerRejections, normalAndSanitized: true, immutableMetadata: true,
    grantLimit: 32, descriptorLimit: 16, retainedReadDescriptors: false, ambientFallback: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
