import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

assert.equal(process.argv.length, 3, 'usage: native-compiler-build-smoke.mjs <trusted-native-image>');
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-compiler-build-'));
const image = resolve(process.argv[2]);
const buildCompiler = process.platform === 'linux' ? realpathSync('/usr/bin/cc') : '/usr/bin/cc';
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString());
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
let cases = 0;
try {
  const source = join(scratch, 'compiler.c');
  const artifact = join(scratch, 'compiler.ooxbc');
  writeFileSync(artifact, run(join(image, 'bin/oox'), ['bytecode', join(root, 'oox-native.oox'), '--resource-profile', 'compiler',
    ...['compiler/ooxc.oox', 'runtime/native-c.oox', 'runtime/json-string-codec.oox'].flatMap(path => ['--source', path, join(root, path)])]));
  writeFileSync(source, run(join(image, 'bin/oox'), ['lower', artifact, '--resource-profile', 'compiler']));
  const input = join(scratch, 'input.oox');
  const fixtureC = join(scratch, 'fixture.c'), fixture = join(scratch, 'fixture');
  writeFileSync(fixtureC, `#include <stdio.h>
#include <string.h>
#include <signal.h>
#include <stdlib.h>
int main(int argc,char **argv){
 if(getenv("PATH")||getenv("HOME")||getenv("OOX_TEST_SECRET"))return 96;
 FILE *f=fopen("cc-ran","w");if(!f)return 2;fclose(f);
 f=fopen("cc-argv","w");if(!f)return 2;
 for(int i=1;i<argc;i++)fprintf(f,"%s\\n",argv[i]);fclose(f);
 char mode[32]={0};f=fopen("cc-mode","r");
 if(f){
  if(!fgets(mode,sizeof(mode),f)&&!feof(f)){fclose(f);return 2;}
  fclose(f);
 }
 if(!strcmp(mode,"diagnostic")){fputs("warning",stderr);return 0;}
 if(!strcmp(mode,"output")){puts("unexpected");return 0;}
 if(!strcmp(mode,"signal")){raise(SIGTERM);return 1;}
 if(!strcmp(mode,"failure"))return 7;
 return 0;
}
`);
  run('/usr/bin/cc', ['-std=c11', '-O2', fixtureC, '-o', fixture]);
  const fixtureLink = join(scratch, 'compiler-link');
  symlinkSync(fixture, fixtureLink);
  for (const sanitized of [false, true]) {
    const compiler = join(scratch, 'compiler');
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      source, '-o', compiler]);
    function args({ platform = process.platform, output = true, authority = true, cc = buildCompiler, inputSource = 'fn main() { println("native compiler build"); }\n', mode = '', bytecode = null } = {}) {
      for (const name of ['program', 'program.c', 'cc-ran', 'cc-argv']) rmSync(join(scratch, name), { force: true });
      writeFileSync(input, bytecode ?? inputSource); writeFileSync(join(scratch, 'cc-mode'), mode);
      return ['--resource-profile', 'compiler', '--config', 'compiler.mode', bytecode === null ? 'build' : 'build-bytecode',
        '--config', bytecode === null ? 'compiler.input' : 'native.input', 'input.oox', '--source', 'input.oox', input,
        '--config', 'build.platform', platform, '--execute', 'build.compiler', cc,
        authority ? '--execute-directory' : '--process-directory', 'build.work', scratch,
        ...(output ? ['--output', 'build.source', join(scratch, 'program.c')] : [])];
    }
    assert.equal(run(compiler, args()).toString(), 'native compiler build complete\n');
    assert.equal(run(join(scratch, 'program'), []).toString(), 'native compiler build\n'); cases++;
    const destination = join(scratch, sanitized ? 'sanitized published build' : 'published build');
    const receiptPath = join(scratch, 'directory-receipt.json');
    const receipt = run(compiler, ['--config', 'compiler.mode', 'create-build-destination',
      '--directory-new', 'build.destination', destination]);
    assert.match(receipt.toString(), /^\d+:\d+\n$/);
    assert.equal(statSync(destination).mode & 0o777, 0o700); cases++;
    const existing = invoke(compiler, ['--config', 'compiler.mode', 'create-build-destination',
      '--directory-new', 'build.destination', destination]);
    assert.equal(existing.status, 1); assert.equal(existing.stdout.length, 0); cases++;
    function publish({ identity = receipt, output = true, executable = join(scratch, 'program') } = {}) {
      writeFileSync(receiptPath, identity);
      return invoke(compiler, ['--config', 'compiler.mode', 'publish-build-destination',
        '--source', 'build.receipt', receiptPath, '--directory-read', 'build.destination', destination,
        '--asset', 'build.executable', executable,
        ...(output ? ['--output-executable', 'build.program', join(destination, 'program')] : [])]);
    }
    const noncanonical = [Buffer.concat([receipt, Buffer.from('extra\n')]),
      Buffer.concat([receipt, receipt]), Buffer.concat([receipt, Buffer.from('\n')]),
      receipt.subarray(0, receipt.length - 1), Buffer.from(receipt.toString().replace('\n', '\r\n')),
      Buffer.concat([receipt, Buffer.from([0])]), Buffer.alloc(0)];
    for (const identity of noncanonical) {
      const result = publish({ identity });
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), /identity.*differ/);
      assert.equal(existsSync(join(destination, 'program')), false); cases++;
    }
    const empty = join(scratch, 'empty-executable'); writeFileSync(empty, '');
    for (const [options, diagnostic] of [
      [{ identity: '0:0\n' }, /identity.*differ/],
      [{ output: false }, /publication not acknowledged/],
      [{ executable: empty }, /snapshot is empty/],
    ]) {
      const result = publish(options);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic);
      assert.equal(existsSync(join(destination, 'program')), false); cases++;
    }
    chmodSync(destination, 0o755);
    const permissions = publish();
    assert.equal(permissions.status, 1); assert.equal(permissions.stdout.length, 0);
    assert.match(permissions.stderr.toString(), /permissions differ/); cases++;
    chmodSync(destination, 0o700);
    const published = publish();
    assert.equal(published.status, 0, published.stderr.toString());
    assert.equal(published.stderr.length, 0);
    assert.equal(published.stdout.toString(), 'native build publication complete\n');
    assert.equal(statSync(join(destination, 'program')).mode & 0o777, 0o755);
    assert.deepEqual(readFileSync(join(destination, 'program')), readFileSync(join(scratch, 'program')));
    assert.equal(run(join(destination, 'program'), []).toString(), 'native compiler build\n'); cases++;
    const committed = readFileSync(join(destination, 'program'));
    const inode = statSync(join(destination, 'program')).ino;
    const rejectedReplacement = publish({ identity: noncanonical[0], executable: empty });
    assert.equal(rejectedReplacement.status, 1); assert.equal(rejectedReplacement.stdout.length, 0);
    assert.match(rejectedReplacement.stderr.toString(), /identity.*differ/);
    assert.deepEqual(readFileSync(join(destination, 'program')), committed);
    assert.equal(statSync(join(destination, 'program')).ino, inode); cases++;
    const bytecode = run(compiler, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
      '--config', 'compiler.input', 'input.oox', '--source', 'input.oox', input]).toString();
    assert.equal(run(compiler, args({ bytecode })).toString(), 'native compiler build complete\n');
    assert.equal(run(join(scratch, 'program'), []).toString(), 'native compiler build\n'); cases++;
    assert.deepEqual(Buffer.concat([readFileSync(join(scratch, 'program.c')), Buffer.from('\n')]),
      run(compiler, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'lower',
        '--config', 'native.input', 'input.oox', '--source', 'input.oox', input]));
    for (const [options, diagnostic, compilerRan] of [
      [{ bytecode: 'invalid bytecode' }, /compiler-error|bytecode|unsupported/, false],
      [{ bytecode: '' }, /compiler-error|bytecode|unsupported/, false],
      [{ bytecode, output: false }, /publication|output.*grant/, false],
      [{ bytecode, cc: fixture, mode: 'failure' }, /native build compiler failed/, true],
    ]) {
      const result = invoke(compiler, args(options));
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic);
      assert.equal(existsSync(join(scratch, 'cc-ran')), compilerRan); cases++;
      if (!compilerRan) assert.equal(existsSync(join(scratch, 'program.c')), false);
    }
    for (const [options, diagnostic, compilerRan] of [
      [{ platform: 'unknown' }, /unsupported native build platform/, false],
      [{ cc: fixtureLink }, /process grant open failed/, false],
      [{ output: false }, /publication|output.*grant/, false],
      [{ authority: false }, /lacks executable admission/, false],
      [{ inputSource: 'not a program' }, /compiler-error/, false],
      [{ cc: fixture, mode: 'diagnostic' }, /native build diagnostics/, true],
      [{ cc: fixture, mode: 'output' }, /native build unexpected compiler output/, true],
      [{ cc: fixture, mode: 'failure' }, /native build compiler failed/, true],
      [{ cc: fixture, mode: 'signal' }, /native build compiler signalled/, true],
      [{ cc: fixture }, /executable.*(missing|open|admission)|No such file/, true],
    ]) {
      const result = invoke(compiler, args(options));
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic);
      assert.equal(existsSync(join(scratch, 'cc-ran')), compilerRan); cases++;
    }
    for (const platform of ['darwin', 'linux']) {
      for (const crypto of [false, true]) {
        const result = invoke(compiler, args({ platform, cc: fixture, mode: 'failure',
          inputSource: crypto ? 'fn main() { println(Bytes.sha256(Bytes.fromUtf8("x"))); }\n' : undefined }));
        assert.equal(result.status, 1); assert.match(result.stderr.toString(), /native build compiler failed/);
        assert.equal(readFileSync(join(scratch, 'cc-argv'), 'utf8'),
          `-std=c11\n-O2\n${platform === 'linux' ? '-B/usr/bin/\n' : ''}program.c\n-o\nprogram\n${platform === 'linux' && crypto ? '-lcrypto\n' : ''}`); cases++;
      }
    }
    const helperArgs = args({ inputSource: readFileSync(join(root, 'runtime/native-bootstrap-process-driver.oox'), 'utf8') });
    helperArgs.push(...['native-bootstrap-evidence', 'native-image-integrity', 'artifact-digest', 'source-path',
      'json-syntax-parser', 'json-string-codec'].flatMap(name => ['--source', `${name}.oox`, join(root, `runtime/${name}.oox`)]));
    assert.equal(run(compiler, helperArgs).toString(), 'native compiler build complete\n');
    const helper = invoke(join(scratch, 'program'), ['--source', 'unused', input,
      ...Object.entries({ operation: 'unknown', 'stage.index': '0', 'stage.name': 'compile:compiler/ooxc.oox',
        'stage.generation': 'seed', 'stage.profile': 'compiler' }).flatMap(([key, value]) => ['--config', key, value])]);
    assert.equal(helper.status, 1); assert.equal(helper.stdout.length, 0);
    assert.match(helper.stderr.toString(), /invalid bootstrap|invalid stage/); cases++;
  }
  console.log(JSON.stringify({ cases, normalAndSanitized: true, nativeCompiler: true,
    buildCompiler, canonicalCompilerGrant: process.platform === 'linux',
    installedLauncherCompilerPathAccepted: process.platform !== 'linux', rustHostExecution: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
