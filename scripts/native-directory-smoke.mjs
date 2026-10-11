import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: native-directory-smoke.mjs <fresh-native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-directories-'));
const destination = join(scratch, 'tree-root');
const grants = ['--directory-new', 'tree', destination];
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
let sources = 0, cases = 0, faults = 0, compilerRejections = 0;
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString()); return result;
}
function successful(command, args) {
  const result = invoke(command, args); assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0); return result.stdout.toString();
}
function compile(source) {
  const path = join(scratch, `input-${sources++}.oox`); writeFileSync(path, source);
  return successful(join(image, 'bin/oox'), ['compile', path, '--resource-profile', 'compiler']);
}
function build(c, sanitized) {
  const source = join(scratch, 'case.c'), binary = join(scratch, 'case'); writeFileSync(source, c);
  successful('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), source, '-o', binary]);
  return binary;
}
function injected(c, from, to) { assert.equal(c.split(from).length, 2, 'unique directory fault boundary: ' + from); return c.replace(from, to); }
function denied(binary, args, diagnostic) {
  const result = invoke(binary, args); assert.equal(result.status, 1, result.stderr.toString());
  assert.match(result.stderr.toString(), diagnostic); assert.equal(result.stdout.length, 0); cases++;
}
function receipt(text, path, status = '1') {
  const lines = text.trim().split('\n'); assert.equal(lines[0], status);
  const actual = statSync(path, { bigint: true }); assert.equal(lines[1], `${actual.dev}:${actual.ino}`); cases++;
}
try {
  const rootSource = 'fn main() { let result = Directory.createNew("tree"); println(result); if Number.isPositive(Number.subtract(0, result)) {} else { println(Directory.identity("tree")); } }';
  const root = compile(rootSource);
  const tree = compile('fn main() { println(Directory.createNew("tree")); println(Directory.identity("tree")); println(Directory.createChild("tree", "bin")); println(Directory.createChild("tree", "src")); println(Directory.createChild("tree", "src/lib")); println(Directory.createChild("tree", "missing/leaf")); println(Directory.createChild("tree", "src")); println(Directory.createNew("tree")); }');
  const readOnly = compile('fn main() { println(File.exists("unused")); }');
  const childWithoutRoot = compile('fn main() { println(Directory.createChild("tree", "bin")); }');
  const churn = compile('fn main() { Directory.createNew("tree"); let i = 0; while Number.isPositive(Number.subtract(32, i)) { Directory.createChild("tree", String.concat("node", Number.toString(i))); i = Number.add(i, 1); } let body = Bytes.fromByte(255); i = 0; while Number.isPositive(Number.subtract(16, i)) { body = Bytes.concat(body, body); i = Number.add(i, 1); } i = 0; while Number.isPositive(Number.subtract(500, i)) { body = Bytes.concat(body, Bytes.fromByte(0)); i = Number.add(i, 1); } println(Directory.createChild("tree", "node31/leaf")); i = 32; while Number.isPositive(Number.subtract(64, i)) { Directory.createChild("tree", String.concat("node", Number.toString(i))); i = Number.add(i, 1); } println(Directory.createChild("tree", "overflow")); }');
  for (const sanitized of [false, true]) {
    let binary = build(tree, sanitized);
    for (const mask of ['077', '777']) {
      const result = invoke('/bin/sh', ['-c', 'umask "$1"; shift; exec "$@"', 'directory-mask', mask, binary, ...grants]);
      assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
      receipt(result.stdout.toString(), destination);
      assert.deepEqual(result.stdout.toString().trim().split('\n').slice(2), ['1', '1', '1', '-1', '-1', '-1']);
      for (const path of ['', 'bin', 'src', 'src/lib']) assert.equal(statSync(join(destination, path)).mode & 0o7777, 0o700);
      assert.deepEqual(readdirSync(destination).sort(), ['bin', 'src']); rmSync(destination, { recursive: true });
    }
    denied(binary, [], /filesystem capability requires grants/);
    denied(binary, [...grants, ...grants], /duplicate new directory grant/);
    denied(binary, ['--directory-new', '../escape', destination], /unsafe source path/);
    denied(binary, ['--directory-new', 'tree'], /invalid native grant arguments/);
    denied(binary, ['--directory-new', 'tree', join(scratch, 'missing', 'leaf')], /new directory parent unavailable/);
    denied(binary, Array.from({ length: 17 }, (_, i) => ['--directory-new', `tree${i}`, join(scratch, `root${i}`)]).flat(), /new directory grant limit exceeded/);
    for (const kind of ['directory', 'file', 'symlink']) {
      if (kind === 'directory') mkdirSync(destination); else if (kind === 'file') writeFileSync(destination, 'old'); else symlinkSync(scratch, destination);
      denied(binary, grants, /new directory destination exists/); rmSync(destination, { recursive: true });
    }
    binary = build(readOnly, sanitized);
    denied(binary, grants, /directory creation not declared/);
    binary = build(childWithoutRoot, sanitized); assert.equal(successful(binary, grants), '-1\n'); assert.equal(existsSync(destination), false); cases++;
    binary = build(churn, sanitized); assert.equal(successful(binary, grants), '1\n-1\n');
    assert.equal(existsSync(join(destination, 'node31/leaf')), true); assert.equal(existsSync(join(destination, 'overflow')), false);
    assert.equal(readdirSync(destination).length, 63); rmSync(destination, { recursive: true }); cases++;
    for (const [boundary, replacement, status] of [
      ['mkdirat(root->parent,root->name,0700)', '(errno=EIO,-1)', '-1'],
      ['openat(parent,name,O_RDONLY|O_DIRECTORY|O_NOFOLLOW|O_CLOEXEC)', '(errno=EIO,-1)', '0'],
      ['fchmod(fd,0700)', '(errno=EPERM,-1)', '0'],
      ['fsync(fd)||fsync(parent)', '(errno=EIO,-1)||fsync(parent)', '0'],
      ['fsync(parent)', '(errno=EIO,-1)', '0'],
    ]) {
      binary = build(injected(root, boundary, replacement), sanitized);
      const text = successful(binary, grants);
      if (status === '-1') { assert.equal(text, '-1\n'); assert.equal(existsSync(destination), false); }
      else { receipt(text, destination, status); rmSync(destination, { recursive: true }); }
      faults++;
    }
    const unavailableIdentity = injected(root, 'fstatat(parent,name,identity,AT_SYMLINK_NOFOLLOW)', '(errno=EIO,-1)');
    binary = build(unavailableIdentity, sanitized); denied(binary, grants, /new directory identity unavailable/);
    assert.equal(existsSync(destination), true, 'unidentified created root must not be guessed away'); rmSync(destination, { recursive: true }); faults++;
    mkdirSync(join(scratch, 'parent'));
    const pinned = injected(root, 'static V directory_create_new(V key){', 'static V directory_create_new(V key){if(rename("parent","moved")||mkdir("parent",0700))die("test directory swap");');
    binary = build(pinned, sanitized); receipt(successful(binary, ['--directory-new', 'tree', 'parent/owned']), join(scratch, 'moved/owned'));
    assert.equal(existsSync(join(scratch, 'parent/owned')), false);
    rmSync(join(scratch, 'parent'), { recursive: true }); rmSync(join(scratch, 'moved'), { recursive: true });
    const race = injected(root, 'static V directory_create_new(V key){', 'static V directory_create_new(V key){if(mkdir("tree-root",0700))die("test foreign directory");');
    binary = build(race, sanitized); assert.equal(successful(binary, grants), '-1\n'); assert.equal(existsSync(destination), true);
    rmSync(destination, { recursive: true }); cases++;
  }
  const application = join(scratch, 'installed.oox'); writeFileSync(application, rootSource);
  receipt(successful(join(image, 'bin/oox'), ['run', application, '--resource-profile', 'compiler', '--', ...grants]), destination);
  rmSync(destination, { recursive: true });
  for (const expression of ['Directory.createNew()', 'Directory.createNew(1)', 'Directory.createChild("tree")', 'Directory.createChild("tree", Bytes.empty())', 'Directory.identity(1)']) {
    writeFileSync(application, `fn main() { ${expression}; }`);
    const result = invoke(join(image, 'bin/oox'), ['compile', application, '--resource-profile', 'compiler']);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); compilerRejections++;
  }
  for (const target of ['Directory.createNew', 'Directory.createChild', 'Directory.identity']) {
    const ir = join(scratch, 'invalid.ooxbc'); writeFileSync(ir, `oox-bytecode 1\nentry main\nfn main\ncall ${target} ${target.endsWith('createChild') ? 2 : 1}\npop\nend\n`);
    const result = invoke(join(image, 'bin/oox'), ['lower', ir, '--resource-profile', 'compiler']);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /requires capability filesystem/); compilerRejections++;
  }
  console.log(JSON.stringify({ normalAndSanitized: true, cases, faults, compilerRejections, pinnedParents: true,
    identityReceipts: true, privateModesAcrossUmasks: true, retainedChildPathsAcrossCollection: true,
    boundedChildDescriptors: true, installedRun: true, wholeBundleActivation: false, physicalDurability: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
