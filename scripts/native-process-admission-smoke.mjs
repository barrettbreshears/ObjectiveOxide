import assert from 'node:assert/strict';
import { chmodSync, copyFileSync, mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-process-admission-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
const manifestSha256 = createHash('sha256').update(readFileSync(join(image, 'manifest.json'))).digest('hex');
const compiler = join(image, 'bin/oox');
const buildCompiler = systemCompiler();
const scratch = mkdtempSync(join(tmpdir(), 'oxide-admission-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString()); return result;
}
function run(command, args) {
  const result = invoke(command, args); assert.equal(result.status, 0, result.stderr.toString()); return result.stdout;
}
let cases = 0;
try {
  const childC = join(scratch, 'child.c'), child = join(scratch, 'child');
  writeFileSync(childC, '#include <stdio.h>\nint main(void){puts("admitted");return 0;}\n');
  run('/usr/bin/cc', ['-std=c11', '-O2', childC, '-o', child]);
  const mutator = join(scratch, 'mutator'), mutatorC = join(scratch, 'mutator.c');
  writeFileSync(mutatorC, `#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
int main(int argc,char **argv){
 if(argc!=4)return 1;
 if(!strcmp(argv[1],"rename"))return rename(argv[2],argv[3])?2:0;
 if(!strcmp(argv[1],"chmod"))return chmod(argv[2],0600)?3:0;
 if(remove(argv[2]))return 4;
 FILE *source=fopen(argv[3],"rb"),*target=fopen(argv[2],"wb");if(!source||!target)return 5;
 int byte;while((byte=fgetc(source))!=EOF)if(fputc(byte,target)==EOF)return 6;
 fclose(source);if(fclose(target)||chmod(argv[2],0700))return 7;return 0;
}\n`);
  run('/usr/bin/cc', ['-std=c11', '-O2', mutatorC, '-o', mutator]);
  mkdirSync(join(scratch, 'other'));
  symlinkSync(child, join(scratch, 'link'));
  symlinkSync(join(scratch, 'other'), join(scratch, 'directory-link'));
  copyFileSync(child, join(scratch, 'no-execute')); chmodSync(join(scratch, 'no-execute'), 0o600);
  copyFileSync(child, join(scratch, 'setuid')); chmodSync(join(scratch, 'setuid'), 0o4755);
  writeFileSync(join(scratch, 'empty'), ''); chmodSync(join(scratch, 'empty'), 0o700);
  writeFileSync(join(scratch, 'oversize'), Buffer.alloc(8388609)); chmodSync(join(scratch, 'oversize'), 0o700);
  const input = join(scratch, 'admission.oox');
  writeFileSync(input, `fn main() {
    if String.equals(Config.get("mode"), "build") {
      let arguments = Json.array(); [arguments appendString: "-std=c11"];
      ${process.platform === 'linux' ? '[arguments appendString: "-B/usr/bin/"];' : ''}
      [arguments appendString: "child.c"]; [arguments appendString: "-o"]; [arguments appendString: "new-child"];
      let build = Process.runText("cc", arguments, "work", 10000, 65536);
      if Number.isPositive([build number: "exitCode"]) { Runtime.fail("build failed"); }
    }
    let name = Config.get("name");
    if String.equals(Config.get("mode"), "nul") { name = String.fromCodepoint(0); }
    let count = Number.parseOr(Config.get("count"), 0); let index = 0;
    while Number.isPositive(Number.subtract(count, index)) {
      Process.admitExecutable(String.concat("dynamic-", Number.toString(index)), "work", name);
      index = Number.add(index, 1);
    }
    println(Process.admitExecutable(String.concat("gener", "ated"), "work", name));
    if String.equals(Config.get("mode"), "duplicate") { println(Process.admitExecutable("generated", "work", name)); }
    if String.equals(Config.get("mode"), "mutate") {
      let arguments = Json.array(); [arguments appendString: Config.get("mutation.mode")];
      [arguments appendString: Config.get("mutation.path")]; [arguments appendString: Config.get("mutation.target")];
      let mutation = Process.runText("mutator", arguments, "other", 10000, 65536);
      if Number.isPositive([mutation number: "exitCode"]) { Runtime.fail("mutation failed"); }
      let child = Process.runText("generated", Json.array(), "work", 10000, 65536);
      println([child string: "stdout"]);
    }
    if String.equals(Config.get("mode"), "run") {
      let child = Process.runText("generated", Json.array(), Config.get("directory"), 10000, 65536);
      println([child string: "stdout"]);
    }
    if String.equals(Config.get("mode"), "build") {
      let child = Process.runText("generated", Json.array(), "work", 10000, 65536);
      println([child string: "stdout"]);
    }
  }\n`);
  const c = run(compiler, ['compile', input, '--resource-profile', 'compiler']);
  for (const call of ['Process.admitExecutable("a", "b")', 'Process.admitExecutable("a", "b", 1)']) {
    const invalid = join(scratch, 'invalid.oox'); writeFileSync(invalid, `fn main() { ${call}; }\n`);
    const result = invoke(compiler, ['compile', invalid, '--resource-profile', 'compiler']);
    assert.notEqual(result.status, 0); assert.equal(result.stdout.length, 0); cases++;
  }
  for (const sanitized of [false, true]) {
    const path = join(scratch, 'admission.c'), binary = join(scratch, 'admission'); writeFileSync(path, c);
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary]);
    function args(name = 'child', mode = '', grant = '--execute-directory', directory = 'work', count = '0') {
      return ['--resource-profile', 'compiler', grant, 'work', scratch,
        '--process-directory', 'other', join(scratch, 'other'), '--execute', 'cc', buildCompiler,
        '--config', 'name', name, '--config', 'mode', mode, '--config', 'directory', directory, '--config', 'count', count];
    }
    assert.equal(run(binary, args()).toString(), 'true\n'); cases++;
    assert.equal(run(binary, args('child', '', '--execute-directory', 'work', '30')).toString(), 'true\n'); cases++;
    assert.notEqual(invoke(binary, args('child', '', '--execute-directory', 'work', '31')).status, 0); cases++;
    assert.equal(run(binary, args('child', 'run')).toString(), 'true\nadmitted\n\n'); cases++;
    rmSync(join(scratch, 'new-child'), { force: true });
    assert.equal(run(binary, args('new-child', 'build')).toString(), 'true\nadmitted\n\n'); cases++;
    for (const name of ['', '.', '..', '../child', 'other/child', 'missing', 'link', 'other', 'no-execute', 'setuid', 'empty', 'oversize', 'x'.repeat(256), 'caf\u00e9']) {
      const result = invoke(binary, args(name)); assert.notEqual(result.status, 0, name); assert.equal(result.stdout.length, 0, name); cases++;
    }
    for (const [name, mode, grant, directory] of [
      ['child', '', '--process-directory', 'work'], ['child', 'nul', '--execute-directory', 'work'],
      ['child', 'duplicate', '--execute-directory', 'work'], ['child', 'run', '--execute-directory', 'other'],
    ]) {
      const result = invoke(binary, args(name, mode, grant, directory)); assert.notEqual(result.status, 0); cases++;
    }
    const duplicate = invoke(binary, [...args(), '--execute', 'generated', child]);
    assert.notEqual(duplicate.status, 0); cases++;
    for (const directory of ['directory-link', 'missing-directory']) {
      const options = args();
      options[options.indexOf('--execute-directory') + 2] = join(scratch, directory);
      const result = invoke(binary, options);
      assert.notEqual(result.status, 0, directory);
      assert.equal(result.stdout.length, 0, directory);
      cases++;
    }
    for (const mode of ['chmod', 'replace', 'rename']) {
      const work = join(scratch, `mutation-work-${mode}`), moved = join(scratch, `mutation-moved-${mode}`);
      mkdirSync(work); copyFileSync(child, join(work, 'child'));
      const options = args('child', 'mutate'); options[options.indexOf('--execute-directory') + 2] = work;
      const result = invoke(binary, [...options, '--execute', 'mutator', mutator,
        '--config', 'mutation.mode', mode, '--config', 'mutation.path', mode === 'rename' ? work : join(work, 'child'),
        '--config', 'mutation.target', mode === 'rename' ? moved : child]);
      if (mode === 'rename') {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stdout.toString(), 'true\nadmitted\n\n');
      } else {
        assert.notEqual(result.status, 0); assert.match(result.stderr.toString(), /process executable identity changed/);
      }
      rmSync(work, { recursive: true, force: true }); rmSync(moved, { recursive: true, force: true }); cases++;
    }
  }
  console.log(JSON.stringify({ platform: process.platform, architecture: process.arch, manifestSha256,
    imageIntegrityVerified: true, checks: cases, optimizedAndSanitized: true,
    executeDirectorySymlinkAndMissingRejected: true,
    checkExecRaceProtection: false, productionAccepted: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
