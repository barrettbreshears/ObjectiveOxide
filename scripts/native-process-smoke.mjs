import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-process-smoke.mjs <native-image|--bootstrap>');
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const bootstrap = process.argv[2] === '--bootstrap';
if (!bootstrap) verifyCompilerImage(resolve(process.argv[2]));
const manifestSha256 = bootstrap ? null : createHash('sha256')
  .update(readFileSync(join(resolve(process.argv[2]), 'manifest.json'))).digest('hex');
const compiler = bootstrap ? join(root, 'bin/oox') : join(resolve(process.argv[2]), 'bin/oox');
const buildCompiler = systemCompiler();
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-process-'));
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args, cwd = scratch) {
  const result = spawnSync(command, args, { cwd, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString()); return result;
}
function run(command, args, cwd) {
  const result = invoke(command, args, cwd);
  assert.equal(result.status, 0, result.stderr.toString()); return result.stdout;
}
let compiled = 0, cases = 0;
function compile(source) {
  const input = join(scratch, `input-${compiled++}.oox`); writeFileSync(input, source);
  if (!bootstrap) return run(compiler, ['compile', input, '--resource-profile', 'compiler']);
  const artifact = join(scratch, 'input.ooxbc'); writeFileSync(artifact, run(compiler, ['bytecode', input], root));
  const harness = join(scratch, 'lower.ooxh'); writeFileSync(harness, `name "native process"\nset native.input "${artifact}"\n`);
  return run(compiler, ['vm-bootstrap', 'runtime/native-driver.oox', '--harness', harness], root);
}
const source = `fn main() {
  if String.equals(Config.get("mode"), "dormant") { println("dormant"); return; }
  let arguments = Json.array(); let count = Number.parse(Config.get("count")); let index = 0;
  while Number.isPositive(Number.subtract(count, index)) { [arguments appendString: Config.get("argument")]; index = Number.add(index, 1); }
  let result = Process.runText(Config.get("executable"), arguments, Config.get("directory"), Number.parse(Config.get("deadline")), Number.parse(Config.get("limit")));
  println([result encode]);
}`;
try {
  const fixture = join(scratch, 'fixture'), fixtureC = join(scratch, 'fixture.c');
  writeFileSync(fixtureC, `#include <signal.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
int main(int argc,char **argv){
 const char *mode=argc>1?argv[1]:"empty";
 if(!strcmp(mode,"env")){printf("%s",getenv("PATH")?"leaked":"empty");return 0;}
 if(!strcmp(mode,"fds")){printf("%s",fcntl(64,F_GETFD)<0?"closed":"leaked");return 0;}
 if(!strcmp(mode,"cwd")){char path[16384];if(!getcwd(path,sizeof(path)))return 2;puts(path);return 0;}
 if(!strcmp(mode,"invalid")){putchar(255);return 0;}
 if(!strcmp(mode,"nul")){fwrite("a\\0b",1,3,stdout);return 0;}
 if(!strcmp(mode,"flood")){for(int i=0;i<10000;i++){fputs("stdout",stdout);fputs("stderr",stderr);}return 0;}
 if(!strcmp(mode,"background")||!strcmp(mode,"tree")){
  int ready[2];if(pipe(ready))return 3;pid_t worker=fork();if(worker<0)return 4;
  if(!worker){close(ready[0]);signal(SIGTERM,SIG_IGN);write(ready[1],"r",1);close(ready[1]);sleep(5);puts("escaped");return 0;}
  close(ready[1]);char byte;if(read(ready[0],&byte,1)!=1)return 5;close(ready[0]);
 }
 if(!strcmp(mode,"tree")){FILE *ready=fopen("process-ready","w");if(!ready)return 8;fclose(ready);}
 if(!strcmp(mode,"sleep")||!strcmp(mode,"tree"))sleep(5);
 if(!strcmp(mode,"signal")){raise(SIGTERM);return 1;}
 fputs(mode,stdout);fputs("diagnostic",stderr);return !strcmp(mode,"fail")?7:0;
}
`);
  run('/usr/bin/cc', ['-std=c11', '-O2', fixtureC, '-o', fixture]);
  const wrapper = join(scratch, 'wrapper'), wrapperC = join(scratch, 'wrapper.c');
  writeFileSync(wrapperC, `#include <fcntl.h>
#include <sys/resource.h>
#include <unistd.h>
int main(int argc,char **argv){
 if(argc<2)return 2;int fd=open("/dev/null",O_RDONLY);if(fd<0||dup2(fd,64)<0)return 3;
 struct rlimit limit;if(getrlimit(RLIMIT_NOFILE,&limit))return 4;limit.rlim_cur=32;
 if(setrlimit(RLIMIT_NOFILE,&limit))return 5;execv(argv[1],argv+1);return 6;
}
`);
  run('/usr/bin/cc', ['-std=c11', '-O2', wrapperC, '-o', wrapper]);
  symlinkSync(fixture, join(scratch, 'symlink'));
  const c = compile(source), nonArray = compile(source.replace('Json.array()', 'Json.object()'));
  const nulArgument = compile(source.replace('appendString: Config.get("argument")', 'appendString: String.fromCodepoint(0)'));
  const service = compile(source.replace('let arguments =', 'let port = Tcp.port(); let arguments =').replace('println([result encode]);', 'println([result encode]); println(Tcp.accept());'));
  const compileChild = compile(`fn main() {
    let arguments = Json.array(); [arguments appendString: "-std=c11"];
    ${process.platform === 'linux' ? '[arguments appendString: "-B/usr/bin/"];' : ''}
    [arguments appendString: Config.get("input")]; [arguments appendString: "-o"]; [arguments appendString: Config.get("output")];
    let result = Process.runText("cc", arguments, "scratch", 10000, 65536); println([result encode]);
  }`);
  assert.ok(c.toString().includes('process_run_text'), c.toString());
  for (const sanitized of [false, true]) {
    const path = join(scratch, 'program.c'), binary = join(scratch, 'program'); writeFileSync(path, c);
    const flags = sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2'];
    run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', binary]);
    const grants = ['--execute', 'child', fixture, '--process-directory', 'scratch', scratch];
    const args = ({ argument = 'literal;not a shell', deadline = '1000', limit = '4096', count = '1', executable = 'child', directory = 'scratch' } = {}) =>
      [...grants, ...Object.entries({ mode: 'active', argument, deadline, limit, count, executable, directory }).flatMap(([key, value]) => ['--config', key, value])];
    assert.equal(run(binary, ['--config', 'mode', 'dormant']).toString(), 'dormant\n'); cases++;
    const absent = invoke(binary, args().slice(grants.length));
    assert.equal(absent.status, 1); assert.equal(absent.stdout.length, 0);
    assert.match(absent.stderr.toString(), /process key not granted/); cases++;
    for (const partial of [grants.slice(0, 3), grants.slice(3)]) {
      const result = invoke(binary, [...partial, '--config', 'mode', 'dormant']);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), /process capability requires executable and directory grants/); cases++;
    }
    function receipt(options) { const result = run(binary, args(options)); cases++; return JSON.parse(result); }
    const literal = receipt(); assert.equal(literal.stdout, 'literal;not a shell'); assert.equal(literal.stderr, 'diagnostic');
    assert.equal(literal.exitCode, 0); assert.equal(literal.signal, 0); assert.equal(literal.timedOut, false);
    assert.ok(literal.peakResidentBytes > 0); assert.ok(literal.elapsedNanoseconds > 0);
    assert.equal(receipt({ argument: 'env' }).stdout, 'empty');
    assert.equal(JSON.parse(run(wrapper, [binary, ...args({ argument: 'fds' })])).stdout, 'closed'); cases++;
    assert.equal(receipt({ argument: 'cwd' }).stdout, realpathSync(scratch) + '\n');
    assert.equal(receipt({ argument: 'nul' }).stdout, 'a\0b');
    assert.equal(receipt({ argument: 'fail' }).exitCode, 7);
    assert.ok(receipt({ argument: 'signal' }).signal > 0);
    const sleeping = receipt({ argument: 'tree', deadline: '100' });
    assert.equal(sleeping.timedOut, true); assert.equal(sleeping.signal, 9);
    const start = Date.now(); assert.equal(receipt({ argument: 'background' }).stdout, 'background'); assert.ok(Date.now() - start < 3000);
    for (const [options, diagnostic] of [
      [{ argument: 'flood', limit: '128' }, 'capture limit exceeded'], [{ argument: 'invalid' }, 'invalid UTF-8'],
      [{ count: '65' }, 'argument budget'],
      [{ argument: 'x'.repeat(4097) }, 'invalid process argument'],
      [{ deadline: '0' }, 'invalid process deadline'], [{ deadline: '190001' }, 'invalid process deadline'],
      [{ limit: '0' }, 'invalid process deadline'], [{ limit: '2097153' }, 'invalid process deadline'],
      [{ executable: 'missing' }, 'process key not granted'], [{ directory: 'missing' }, 'process key not granted'],
    ]) {
      const result = invoke(binary, args(options)); assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.ok(result.stderr.toString().includes(diagnostic), result.stderr.toString()); cases++;
    }
    for (const extra of [['--execute', 'child', fixture], ['--process-directory', 'scratch', scratch]]) {
      const result = invoke(binary, [...args(), ...extra]); assert.equal(result.status, 1); assert.match(result.stderr.toString(), /duplicate process grant/); cases++;
    }
    const linked = args(); linked[2] = join(scratch, 'symlink');
    assert.match(invoke(binary, linked).stderr.toString(), /process grant open failed/); cases++;
    const wrong = args(); wrong[2] = scratch;
    assert.match(invoke(binary, wrong).stderr.toString(), /invalid process grant kind/); cases++;
    const object = join(scratch, 'object'); writeFileSync(path, nonArray);
    run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', object]);
    assert.match(invoke(object, args({ count: '0' })).stderr.toString(), /process arguments require JSON array/); cases++;
    writeFileSync(path, nulArgument); run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', object]);
    assert.match(invoke(object, args()).stderr.toString(), /invalid process argument/); cases++;
    const readyPath = join(scratch, 'process-ready'); rmSync(readyPath, { force: true });
    const child = spawn(binary, args({ argument: 'tree', deadline: '2000' }), { cwd: scratch, env });
    let output = '', diagnostic = ''; child.stdout.on('data', data => { output += data; }); child.stderr.on('data', data => { diagnostic += data; });
    const completion = new Promise((resolve, reject) => { child.on('error', reject); child.on('close', code => resolve(code)); });
    const timer = setInterval(() => { if (existsSync(readyPath)) { clearInterval(timer); child.kill('SIGTERM'); } }, 10);
    try { assert.equal(await completion, 0, diagnostic); } finally { clearInterval(timer); }
    assert.equal(JSON.parse(output).cancelledSignal, 15); cases++;
    writeFileSync(path, service); run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', object]);
    rmSync(readyPath, { force: true });
    const server = spawn(object, [...args({ argument: 'tree', deadline: '2000' }), '--resource-profile', 'service', '--listen', '127.0.0.1:0', '100'], { cwd: scratch, env });
    let serverOutput = '', serverError = '';
    server.stdout.on('data', data => { serverOutput += data; }); server.stderr.on('data', data => { serverError += data; });
    const stopped = new Promise((resolve, reject) => { server.on('error', reject); server.on('close', code => resolve(code)); });
    const stopTimer = setInterval(() => { if (existsSync(readyPath)) { clearInterval(stopTimer); server.kill('SIGTERM'); } }, 10);
    const watchdog = setTimeout(() => server.kill('SIGKILL'), 5000);
    try { assert.equal(await stopped, 0, `service output=${serverOutput} stderr=${serverError} signal=${server.signalCode}`); } finally { clearInterval(stopTimer); clearTimeout(watchdog); }
    const records = serverOutput.trim().split('\n');
    assert.equal(JSON.parse(records[0]).cancelledSignal, 15); assert.equal(records[1], '-1'); cases++;
    writeFileSync(path, compileChild); run('/usr/bin/cc', ['-std=c11', ...flags, path, '-o', object]);
    const built = join(scratch, 'child-built');
    const compilation = JSON.parse(run(object, ['--execute', 'cc', buildCompiler, '--process-directory', 'scratch', scratch,
      '--config', 'input', fixtureC, '--config', 'output', built]));
    assert.equal(compilation.exitCode, 0, compilation.stderr); assert.equal(compilation.signal, 0); assert.equal(compilation.timedOut, false);
    assert.equal(run(built, ['compiled-child']).toString(), 'compiled-child'); cases++;
    assert.equal(existsSync(join(scratch, 'not a shell')), false);
  }
  console.log(JSON.stringify({ platform: process.platform, architecture: process.arch, manifestSha256,
    cases, normalAndSanitized: true, nativeCompiler: !bootstrap, rustHostExecution: bootstrap,
    imageIntegrityVerified: !bootstrap, checkExecRaceProtection: false, productionAccepted: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
