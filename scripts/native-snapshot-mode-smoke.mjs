import assert from 'node:assert/strict';
import { chmodSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: native-snapshot-mode-smoke.mjs <fresh-native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)), 'stale image: ' + path);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-snapshot-mode-'));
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
  const source = 'fn snapshotMode(path: &String) -> Bool { return true; } fn main() { println(File.snapshotMode("input")); println(Bytes.length(File.readBytes("input"))); }';
  const basic = compile(source);
  const outputOnly = compile('fn main() { if false { File.publishBytes("out", Bytes.empty()); } println(File.snapshotMode("input")); }');
  const churn = compile('fn main() { let b = Bytes.fromByte(0); let i = 0; while Number.isPositive(Number.subtract(16, i)) { b = Bytes.concat(b, b); i = Number.add(i, 1); } i = 0; while Number.isPositive(Number.subtract(500, i)) { b = Bytes.concat(b, Bytes.fromByte(1)); i = Number.add(i, 1); } println(File.snapshotMode("input")); println(Bytes.length(File.readBytes("input"))); }');
  for (const sanitized of [false, true]) {
    let binary = build(basic, sanitized);
    for (const mode of [0o600, 0o644, 0o700, 0o755, 0o4755, 0o1600]) for (const grant of ['--source', '--asset']) {
      writeFileSync(input, 'abc'); chmodSync(input, mode);
      assert.equal(successful(binary, [grant, 'input', input]), `${mode}\n3\n`);
      assert.equal(statSync(input).mode & 0o7777, mode); cases++;
    }
    denied(binary, [], /filesystem capability requires grants/);
    denied(binary, ['--asset', 'other', input], /source file not granted/);
    denied(binary, ['--asset', '../input', input], /unsafe source path/);
    denied(binary, ['--asset', 'input', scratch], /source grant requires regular file/);
    const alias = join(scratch, 'alias'); symlinkSync(input, alias);
    denied(binary, ['--asset', 'input', alias], /source grant open failed/); rmSync(alias);
    binary = build(outputOnly, sanitized);
    denied(binary, ['--output', 'out', join(scratch, 'unused')], /source file not granted/);
    for (const mutation of [
      'if(chmod("input",0600))die("test chmod");',
      'if(rename("input","prior"))die("test rename");int replacement=open("input",O_WRONLY|O_CREAT|O_EXCL,0600);if(replacement<0||write(replacement,"new!",4)!=4||close(replacement))die("test replacement");',
    ]) {
      writeFileSync(input, 'abc'); chmodSync(input, 0o755);
      binary = build(inject(basic, 'static V file_snapshot_mode(V path){', 'static V file_snapshot_mode(V path){' + mutation), sanitized);
      assert.equal(successful(binary, ['--asset', 'input', input]), '493\n3\n');
      assert.equal(statSync(input).mode & 0o7777, 0o600);
      rmSync(join(scratch, 'prior'), { force: true }); faults++;
    }
    writeFileSync(input, 'abc'); chmodSync(input, 0o644);
    binary = build(churn, sanitized); assert.equal(successful(binary, ['--asset', 'input', input]), '420\n3\n'); cases++;
    binary = build(inject(basic, 'fstat(fd,&st)', '(errno=EIO,-1)'), sanitized);
    denied(binary, ['--asset', 'input', input], /source grant requires regular file/); faults++;
    for (const error of ['EIO', 'EINTR']) for (const grant of ['--source', '--asset']) {
      writeFileSync(input, 'abc'); chmodSync(input, 0o644);
      const closing = 'if(close(fd)){free(p);die("source grant cleanup failed");}if(offset!=n)';
      const failure = `if((close(fd),errno=${error},-1)){free(p);die("source grant cleanup failed");}if(offset!=n)`;
      binary = build(inject(basic, closing, failure), sanitized);
      denied(binary, [grant, 'input', input], /source grant cleanup failed/); faults++;
      assert.equal(readFileSync(input, 'utf8'), 'abc');
      assert.equal(statSync(input).mode & 0o7777, 0o644);
    }
    const closing = 'if(close(fd)){free(p);die("source grant cleanup failed");}if(offset!=n)';
    const helper = 'static int snapshot_close_fault(int fd){static unsigned calls;if(++calls==1)return close(fd);if(calls>2)die("snapshot close retried");close(fd);errno=EINTR;return -1;}\n';
    const partial = inject(inject(basic, 'static V source_snapshot(char *locator,int text){', helper + 'static V source_snapshot(char *locator,int text){'),
      closing, 'if(snapshot_close_fault(fd)){free(p);die("source grant cleanup failed");}if(offset!=n)');
    binary = build(partial, sanitized);
    denied(binary, ['--asset', 'prior', input, '--source', 'input', input], /source grant cleanup failed/); faults++;
  }
  const path = join(scratch, 'source.oox'); writeFileSync(path, source);
  assert.equal(successful(join(image, 'bin/oox'), ['run', path, '--', '--asset', 'input', input]), '420\n3\n'); cases++;
  for (const expression of ['File.snapshotMode()', 'File.snapshotMode(1)', 'File.snapshotMode(Bytes.empty())', 'File.snapshotMode("input", "other")']) {
    writeFileSync(path, `fn main() { ${expression}; }`);
    const result = invoke(join(image, 'bin/oox'), ['compile', path]);
    assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); compilerRejections++;
  }
  const ir = join(scratch, 'missing-capability.ooxbc');
  writeFileSync(ir, 'oox-bytecode 1\nentry main\nfn main\ncall File.snapshotMode 1\npop\nend\n');
  const result = invoke(join(image, 'bin/oox'), ['lower', ir]);
  assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /requires capability filesystem/); compilerRejections++;
  console.log(JSON.stringify({ normalAndSanitized: true, cases, faults, compilerRejections, descriptorMetadata: true,
    immutableAcrossChmodAndReplacement: true, survivesCollection: true, readGrantOnly: true, closeFailureRejectsAdmission: true, ambientFallback: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
