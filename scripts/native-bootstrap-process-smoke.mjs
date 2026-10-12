import assert from 'node:assert/strict';
import { existsSync, lstatSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { systemCompiler, systemStrip } from './native-system-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-bootstrap-process-smoke.mjs <native-image>');
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-stage-'));
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const compiler = join(resolve(process.argv[2]), 'bin/oox');
const buildCompiler = systemCompiler();
const stripExecutable = systemStrip();
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args, cwd = scratch) {
  const result = spawnSync(command, args, { cwd, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null, result.stderr.toString()); return result;
}
function run(command, args, cwd) {
  const result = invoke(command, args, cwd); assert.equal(result.status, 0, result.stderr.toString()); return result.stdout;
}
let cases = 0, serial = 0;
try {
  const imports = ['native-bootstrap-evidence', 'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec'];
  const c = run(compiler, ['compile', join(root, 'runtime/native-bootstrap-process-driver.oox'), '--resource-profile', 'compiler',
    ...imports.flatMap(name => ['--source', `${name}.oox`, join(root, `runtime/${name}.oox`)])]);
  const programSource = join(scratch, 'program.oox'), programC = join(scratch, 'program.c'), programBinary = join(scratch, 'program');
  writeFileSync(programSource, 'import "native-bootstrap-evidence.oox";\nfn main() { let policy = NativeBootstrapEvidence; println([policy program]); }\n');
  writeFileSync(programC, run(compiler, ['compile', programSource, '--resource-profile', 'compiler',
    ...imports.flatMap(name => ['--source', `${name}.oox`, join(root, `runtime/${name}.oox`)])]));
  run('/usr/bin/cc', ['-std=c11', '-O2', programC, '-o', programBinary, ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
  const program = JSON.parse(run(programBinary, ['--resource-profile', 'compiler',
    '--config', 'unused', '', '--source', 'unused', programSource]));
  assert.equal(program.stages.length, 20);
  const fixtureC = join(scratch, 'fixture.c'), fixture = join(scratch, 'fixture');
  writeFileSync(fixtureC, `#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <signal.h>
#include <unistd.h>
int main(int argc,char **argv){
 FILE *marker=fopen("ran","w");if(!marker)return 2;fclose(marker);
 FILE *args=fopen("child-argv","w");if(!args)return 2;
 for(int i=1;i<argc;i++)fprintf(args,"%s\\n",argv[i]);fclose(args);
 char modeBuffer[128]={0};const char *mode=argc>1?argv[1]:"";
 for(int i=1;i+2<argc;i++)if(!strcmp(argv[i],"--source")){
  FILE *file=fopen(argv[i+2],"rb");if(!file)return 3;
  if(!fgets(modeBuffer,sizeof(modeBuffer),file)){fclose(file);return 4;}
  fclose(file);mode=modeBuffer;break;
 }
 if(!strcmp(mode,"output")||!strcmp(mode,"--resource-profile")){
  FILE *file=fopen("desired-stdout","rb");if(!file)return 3;
  int byte;while((byte=fgetc(file))!=EOF)putchar(byte);fclose(file);return 0;
 }
 if(!strcmp(mode,"argv")){for(int i=1;i<argc;i++)printf("%s\\n",argv[i]);return 0;}
 if(!strcmp(mode,"fail")){fputs("untrusted",stdout);return 7;}
 if(!strcmp(mode,"diagnostic")){fputs("warning",stderr);return 0;}
 if(!strcmp(mode,"signal")){raise(SIGTERM);return 1;}
 if(!strcmp(mode,"invalid")){putchar(255);return 0;}
 if(!strcmp(mode,"sleep")){sleep(5);return 0;}
 if(!strcmp(mode,"env")){puts(getenv("PATH")?"leaked":"empty");return 0;}
 if(!strcmp(mode,"nul")){fwrite("a\\0b\\n",1,4,stdout);return 0;}
 puts(mode);return 0;
}
`);
  run('/usr/bin/cc', ['-std=c11', '-O2', fixtureC, '-o', fixture]);
  for (const sanitized of [false, true]) {
    const source = join(scratch, 'executor.c'), binary = join(scratch, 'executor'); writeFileSync(source, c);
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      source, '-o', binary, ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
    const marker = join(scratch, 'ran');
    const stageReference = join(scratch, 'stage-reference');
    const buildActual = join(scratch, 'build-actual.c'), buildReference = join(scratch, 'build-reference.c');
    const buildSource = join(scratch, 'regenerated-compiler.c'), buildBinary = join(scratch, 'regenerated-compiler');
    const buildC = '#include <stdio.h>\nint main(void){puts("native build");return 0;}\n';
    function buildArgs(changes = {}, executable = buildCompiler, publish = true) {
      rmSync(marker, { force: true }); rmSync(buildSource, { force: true }); rmSync(buildBinary, { force: true });
      const configs = { 'stage.index': '2', 'stage.name': 'lower:compiler.ooxbc', 'stage.generation': 'seed',
        'stage.profile': 'compiler', operation: 'build', platform: process.platform, 'build.name': 'regenerated-compiler', ...changes };
      const optimization = configs['build.optimization'];
      delete configs['build.optimization'];
      const optimizationPath = join(scratch, 'build-optimization');
      if (optimization !== undefined) writeFileSync(optimizationPath, optimization);
      return ['--resource-profile', 'compiler', '--execute', 'stage.child', executable,
        '--process-directory', 'stage.work', scratch, '--source', 'actual', buildActual,
        '--source', 'build/native-compiler.c', buildReference,
        ...(optimization === undefined ? [] : ['--source', 'bootstrap/build-optimization', optimizationPath]),
        ...(publish ? ['--output', 'build.source', buildSource] : []),
        ...Object.entries(configs).flatMap(([key, value]) => ['--config', key, value])];
    }
    writeFileSync(buildActual, buildC); writeFileSync(buildReference, buildC);
    const buildReceipt = JSON.parse(run(binary, buildArgs()));
    assert.equal(buildReceipt.exitCode, 0); assert.ok(buildReceipt.peakResidentBytes > 0);
    assert.equal(run(buildBinary, []).toString(), 'native build\n'); cases++;
    for (const changes of [{ 'build.name': 'wrong' },
      { 'stage.index': '0', 'stage.name': 'compile:compiler/ooxc.oox' }, { operation: 'unknown' }]) {
      const result = invoke(binary, buildArgs(changes, fixture));
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.equal(existsSync(marker), false); assert.equal(existsSync(buildSource), false); cases++;
    }
    writeFileSync(buildActual, buildC + '/*changed*/');
    const mismatch = invoke(binary, buildArgs({}, fixture));
    assert.equal(mismatch.status, 1); assert.equal(mismatch.stdout.length, 0);
    assert.equal(existsSync(marker), false); assert.equal(existsSync(buildSource), false); cases++;
    writeFileSync(buildActual, buildC);
    const missingOutput = invoke(binary, buildArgs({}, fixture, false));
    assert.equal(missingOutput.status, 1); assert.equal(missingOutput.stdout.length, 0);
    assert.equal(existsSync(marker), false); cases++;
    writeFileSync(buildActual, 'invalid C'); writeFileSync(buildReference, 'invalid C');
    const failedBuild = invoke(binary, buildArgs());
    assert.equal(failedBuild.status, 1); assert.equal(failedBuild.stdout.length, 0);
    assert.equal(existsSync(buildBinary), false); cases++;
    writeFileSync(buildActual, buildC); writeFileSync(buildReference, buildC);
    const contaminatedBuild = invoke(binary, buildArgs({}, fixture));
    assert.equal(contaminatedBuild.status, 1); assert.equal(contaminatedBuild.stdout.length, 0);
    assert.equal(existsSync(marker), true); assert.equal(existsSync(buildBinary), false); cases++;
    for (const platform of ['darwin', 'linux']) {
      const result = invoke(binary, buildArgs({ platform }, fixture));
      assert.equal(result.status, 1);
      assert.deepEqual(readFileSync(join(scratch, 'child-argv'), 'utf8').trim().split('\n'),
        ['-std=c11', '-O2', ...(platform === 'linux' ? ['-B/usr/bin/'] : []),
          'regenerated-compiler.c', '-o', 'regenerated-compiler']); cases++;
    }
    const o1 = invoke(binary, buildArgs({ platform: 'linux', 'build.optimization': 'O1' }, fixture));
    assert.equal(o1.status, 1);
    assert.deepEqual(readFileSync(join(scratch, 'child-argv'), 'utf8').trim().split('\n'),
      ['-std=c11', '-O1', '-B/usr/bin/', 'regenerated-compiler.c', '-o', 'regenerated-compiler']); cases++;
    for (const changes of [{ platform: 'darwin', 'build.optimization': 'O1' },
      { platform: 'linux', 'build.optimization': 'O3' }, { platform: 'linux', 'build.optimization': 'O1 -Dunsafe' }]) {
      rmSync(marker, { force: true });
      const rejected = invoke(binary, buildArgs(changes, fixture));
      assert.equal(rejected.status, 1);
      assert.match(rejected.stderr.toString(), /invalid bootstrap build optimization/);
      assert.equal(existsSync(marker), false); cases++;
    }
    const unsupportedBuild = invoke(binary, buildArgs({ platform: 'unknown' }, fixture));
    assert.equal(unsupportedBuild.status, 1);
    assert.match(unsupportedBuild.stderr.toString(), /unsupported bootstrap tool platform/);
    assert.equal(existsSync(marker), false); cases++;
    function argumentsFor(mode, changes = {}) {
      rmSync(marker, { force: true });
      const input = join(scratch, 'stage input;not-a-shell'); writeFileSync(input, mode);
      const output = join(scratch, `stdout-${serial++}`);
      const configs = { 'stage.index': '0', 'stage.name': 'compile:compiler/ooxc.oox', 'stage.generation': 'seed',
        'stage.profile': 'compiler', operation: 'stage', 'binding.source/compiler/ooxc.oox': input, ...changes };
      return { output, args: ['--resource-profile', 'compiler', '--execute', 'stage.child', fixture,
        '--process-directory', 'stage.work', scratch, '--output', 'stage.stdout', output,
        '--source', 'build/bytecode/ooxc.oox.ooxbc', stageReference,
        ...Object.entries(configs).filter(([, value]) => value !== undefined).flatMap(([key, value]) => ['--config', key, value])] };
    }
    for (const [mode, expected] of [['literal;not a shell', Buffer.from('literal;not a shell\n')], ['env', Buffer.from('empty\n')], ['nul', Buffer.from('a\0b\n')]]) {
      writeFileSync(stageReference, expected.subarray(0, -1));
      const { args, output } = argumentsFor(mode); const receipt = JSON.parse(run(binary, args));
      assert.equal(Object.keys(receipt).length, 7); assert.equal(receipt.exitCode, 0); assert.equal(receipt.signal, 0); assert.equal(receipt.timedOut, false);
      assert.ok(receipt.peakResidentBytes > 0); assert.deepEqual(readFileSync(output), expected); cases++;
    }
    for (const mode of ['fail', 'diagnostic', 'signal', 'invalid']) {
      const { args, output } = argumentsFor(mode); const result = invoke(binary, args);
      if (mode === 'fail' || mode === 'signal') {
        const prefix = mode === 'fail' ? 'native-error: bootstrap probe status failed: '
          : 'native-error: bootstrap probe signal failed: ';
        const diagnostic = result.stderr.toString();
        assert.ok(diagnostic.startsWith(prefix), diagnostic);
        const receipt = JSON.parse(diagnostic.slice(prefix.length));
        assert.equal(Object.keys(receipt).length, 7);
        assert.equal(receipt.exitCode, mode === 'fail' ? 7 : 0);
        assert.equal(receipt.signal, mode === 'signal' ? 15 : 0);
        assert.equal(receipt.timedOut, false);
        assert.ok(receipt.elapsedNanoseconds > 0);
        assert.ok(receipt.peakResidentBytes > 0);
      }
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.equal(existsSync(output), false); cases++;
    }
    writeFileSync(stageReference, 'accepted');
    for (const missing of ['reference', 'publication']) {
      const { args, output } = argumentsFor('accepted');
      const flag = missing === 'reference' ? '--source' : '--output';
      const offset = args.indexOf(flag); args.splice(offset, 3);
      const result = invoke(binary, args);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.equal(existsSync(marker), true); assert.equal(existsSync(output), false); cases++;
    }
    for (const changes of [{ 'stage.index': '20' }, { 'stage.name': 'wrong' }, { 'stage.generation': 'regenerated' },
      { 'stage.profile': 'default' }, { 'binding.source/compiler/ooxc.oox': 'relative' }, { 'binding.source/compiler/ooxc.oox': undefined }]) {
      const { args, output } = argumentsFor('literal', changes); const result = invoke(binary, args);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.equal(existsSync(output), false); assert.equal(existsSync(marker), false); cases++;
    }
    const argvCase = argumentsFor('argv', { 'argument.count': '1', 'argument.0': '--help', 'compiler.mode': 'unsupported' });
    const argvExpected = ['--resource-profile', 'compiler', '--config', 'compiler.input',
      'compiler/ooxc.oox', '--config', 'compiler.mode', 'bytecode', '--source', 'compiler/ooxc.oox', join(scratch, 'stage input;not-a-shell'), ''].join('\n');
    writeFileSync(stageReference, argvExpected.slice(0, -1));
    run(binary, argvCase.args);
    assert.equal(readFileSync(argvCase.output).toString(), argvExpected); cases++;
    const references = ['build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
      'build/native-compiler.c', 'build/native-driver.c', 'build/bytecode/ooxc.oox.ooxbc',
      'build/bytecode/runtime__native-driver.oox.ooxbc', 'build/native-compiler.c', 'build/native-driver.c',
      'build/bytecode/examples__nested-import-main.oox.ooxbc', '', '', 'build/bytecode/oox-native.oox.ooxbc', '',
      'build/bytecode/oox-native.oox.ooxbc', 'capture/12', 'build/bytecode/oox-native.oox.ooxbc', 'capture/12', 'capture/9', '', ''];
    for (const [index, row] of program.stages.entries()) {
      const input = join(scratch, 'stage-input'); writeFileSync(input, 'output');
      const cPrefix = '#define _POSIX_C_SOURCE 200809L\n#define _DEFAULT_SOURCE 1\n';
      const expectedOutput = index === 9 || index === 12 ? cPrefix : index === 10 || index === 18 ? 'nested import\n' :
        index === 19 ? 'compiler-error\nunsupported native compiler mode\n' : 'admitted\n';
      writeFileSync(join(scratch, 'desired-stdout'), expectedOutput);
      writeFileSync(stageReference, row.stage.startsWith('compile:') ? expectedOutput.slice(0, -1) : expectedOutput);
      const output = join(scratch, `argv-${serial++}`);
      const args = ['--resource-profile', 'compiler', '--execute', 'stage.child', fixture,
        '--process-directory', 'stage.work', scratch, '--output', 'stage.stdout', output,
        ...Object.entries({ operation: 'stage', 'stage.index': String(index), 'stage.name': row.stage,
          'stage.generation': row.generation, 'stage.profile': row.profile }).flatMap(([key, value]) => ['--config', key, value]),
        ...row.sources.flatMap(({ origin, key }) => ['--config', `binding.${origin}/${key}`, input]),
        ...(references[index] ? ['--source', references[index], stageReference] : [])];
      run(binary, args);
      const expected = ['--resource-profile', row.profile,
        ...Object.entries(row.configs).flatMap(([key, value]) => ['--config', key, value]),
        ...row.sources.flatMap(({ name }) => ['--source', name, input]), ''].join('\n');
      assert.equal(readFileSync(join(scratch, 'child-argv')).toString(), expected, `native argv mismatch for stage ${index}`);
      assert.equal(readFileSync(output).toString(), expectedOutput); cases++;
      writeFileSync(join(scratch, 'desired-stdout'), 'rejected\n');
      const rejectedOutput = join(scratch, `rejected-${serial++}`);
      const rejectionArgs = args.map(value => value === output ? rejectedOutput : value);
      const rejection = invoke(binary, rejectionArgs);
      assert.equal(rejection.status, 1, `stage ${index} accepted wrong stdout`);
      assert.equal(rejection.stdout.length, 0); assert.equal(existsSync(rejectedOutput), false); cases++;
    }
    for (const rejectLater of [false, true]) {
      const input = join(scratch, 'loop-input'); writeFileSync(input, 'output');
      const first = join(scratch, `loop-first-${serial++}`), second = join(scratch, `loop-second-${serial++}`);
      const compilerReference = join(scratch, 'loop-compiler-reference'), driverReference = join(scratch, 'loop-driver-reference');
      writeFileSync(compilerReference, rejectLater ? 'admitted' : 'different'); writeFileSync(driverReference, 'different');
      writeFileSync(join(scratch, 'desired-stdout'), 'admitted\n');
      const result = invoke(binary, ['--resource-profile', 'compiler', '--config', 'operation', 'bootstrap',
        '--execute', 'seed-compiler', fixture, '--execute-directory', 'bootstrap.work', scratch,
        '--config', 'binding.source/compiler/ooxc.oox', input,
        '--config', 'binding.source/runtime/native-driver.oox', input,
        '--config', 'binding.source/runtime/native-c.oox', input,
        '--config', 'binding.source/runtime/json-string-codec.oox', input,
        '--source', 'build/bytecode/ooxc.oox.ooxbc', compilerReference,
        '--source', 'build/bytecode/runtime__native-driver.oox.ooxbc', driverReference,
        '--output', 'stage/compilerArtifact', first, '--output', 'stage/driverArtifact', second]);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), new RegExp(`bootstrap stage output differs: ${rejectLater ? 1 : 0}`));
      assert.equal(existsSync(first), rejectLater); assert.equal(existsSync(second), false); cases++;
    }
    const seedC = join(scratch, 'seed-source.c'), seedReference = join(scratch, 'seed-reference');
    const seedMarker = join(scratch, 'seed-ran');
    const seedText = '#include <stdio.h>\nint main(void){FILE *f=fopen("seed-ran","w");if(!f)return 2;fclose(f);puts("native seed");return 0;}\n';
    function seedArgs({ backend = true, publication = true, authority = true, cc = buildCompiler } = {}) {
      for (const name of ['seed-compiler', 'seed-driver', 'seed-compiler.c', 'seed-driver.c', 'seed-ran', 'ran', 'seed-stage-output']) {
        rmSync(join(scratch, name), { force: true });
      }
      writeFileSync(seedC, seedText); writeFileSync(seedReference, 'different');
      return ['--resource-profile', 'compiler', '--config', 'operation', 'bootstrap-seeds',
        '--config', 'platform', process.platform,
        '--execute', 'build.compiler', cc, authority ? '--execute-directory' : '--process-directory', 'bootstrap.work', scratch,
        '--config', 'binding.source/compiler/ooxc.oox', seedC,
        '--source', 'build/native-compiler.c', seedC,
        ...(backend ? ['--source', 'build/native-driver.c', seedC] : []),
        '--source', 'build/bytecode/ooxc.oox.ooxbc', seedReference,
        ...(publication ? ['--output', 'seed/seed-compiler', join(scratch, 'seed-compiler.c')] : []),
        '--output', 'seed/seed-driver', join(scratch, 'seed-driver.c'),
        '--output', 'stage/compilerArtifact', join(scratch, 'seed-stage-output')];
    }
    for (const [options, diagnostic, compilerRan] of [
      [{ backend: false }, /bootstrap backend seed not granted/, false],
      [{ publication: false }, /publication|output.*grant/, false],
      [{ cc: fixture }, /bootstrap seed build unexpected output/, false],
      [{ authority: false }, /lacks executable admission/, false],
      [{}, /bootstrap stage output differs: 0/, true],
    ]) {
      const result = invoke(binary, seedArgs(options));
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic);
      assert.equal(existsSync(seedMarker), compilerRan);
      assert.equal(existsSync(join(scratch, 'seed-stage-output')), false); cases++;
    }
    const invalidSeed = seedArgs(); writeFileSync(seedC, 'not valid C');
    const invalidResult = invoke(binary, invalidSeed);
    assert.equal(invalidResult.status, 1); assert.equal(invalidResult.stdout.length, 0);
    assert.match(invalidResult.stderr.toString(), /bootstrap child diagnostics/);
    assert.equal(existsSync(seedMarker), false); assert.equal(existsSync(join(scratch, 'seed-driver')), false); cases++;
    const missingSeed = seedArgs(); const seedOffset = missingSeed.indexOf('build/native-compiler.c') - 1; missingSeed.splice(seedOffset, 3);
    const missingResult = invoke(binary, missingSeed);
    assert.equal(missingResult.status, 1); assert.match(missingResult.stderr.toString(), /bootstrap compiler seed not granted/);
    assert.equal(existsSync(seedMarker), false); cases++;
    function toolArgs({ platform = process.platform, publication = true, authority = true, cc = buildCompiler } = {}) {
      for (const name of ['image-publisher', 'image-publisher.c', 'ran']) rmSync(join(scratch, name), { force: true });
      writeFileSync(seedC, seedText); writeFileSync(seedReference, seedText);
      return ['--resource-profile', 'compiler', '--config', 'operation', 'build-image-tool', '--config', 'platform', platform,
        '--source', 'tool/seed.c', seedReference, '--source', 'tool/again.c', seedC,
        ...(publication ? ['--output', 'tool/source', join(scratch, 'image-publisher.c')] : []),
        '--execute', 'build.compiler', cc, authority ? '--execute-directory' : '--process-directory', 'bootstrap.work', scratch];
    }
    assert.equal(run(binary, toolArgs()).toString(), 'native bootstrap image tool built\n');
    assert.equal(run(join(scratch, 'image-publisher'), []).toString(), 'native seed\n'); cases++;
    for (const platform of ['darwin', 'linux']) {
      const result = invoke(binary, toolArgs({ platform, cc: fixture }));
      assert.equal(result.status, 1);
      assert.equal(existsSync(marker), true, result.stderr.toString());
      assert.match(result.stderr.toString(), /bootstrap tool build unexpected output/);
      assert.deepEqual(readFileSync(join(scratch, 'child-argv'), 'utf8').trim().split('\n'),
        ['-std=c11', '-O2', ...(platform === 'linux' ? ['-B/usr/bin/'] : []),
          'image-publisher.c', '-o', 'image-publisher', ...(platform === 'linux' ? ['-lcrypto'] : [])]); cases++;
    }
    for (const [options, diagnostic] of [
      [{ platform: 'unknown' }, /unsupported bootstrap tool platform/],
      [{ publication: false }, /publication|output.*grant/],
      [{ authority: false }, /lacks executable admission/],
      [{ cc: fixture }, /bootstrap tool build unexpected output/],
    ]) {
      const result = invoke(binary, toolArgs(options));
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic); cases++;
    }
    const changedTool = toolArgs(); writeFileSync(seedC, seedText + '/* changed */');
    const changedResult = invoke(binary, changedTool);
    assert.equal(changedResult.status, 1); assert.match(changedResult.stderr.toString(), /bootstrap tool regeneration differs/);
    assert.equal(existsSync(join(scratch, 'image-publisher.c')), false); cases++;
    for (const [key, diagnostic] of [
      ['tool/seed.c', /bootstrap tool reference not granted/],
      ['tool/again.c', /bootstrap tool output not granted/],
    ]) {
      const missingTool = toolArgs(); missingTool.splice(missingTool.indexOf(key) - 1, 3);
      const result = invoke(binary, missingTool);
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic);
      assert.equal(existsSync(join(scratch, 'image-publisher.c')), false);
      assert.equal(existsSync(marker), false); cases++;
    }
    const invalidTool = toolArgs(); writeFileSync(seedC, 'invalid C'); writeFileSync(seedReference, 'invalid C');
    const invalidToolResult = invoke(binary, invalidTool);
    assert.equal(invalidToolResult.status, 1); assert.match(invalidToolResult.stderr.toString(), /bootstrap child diagnostics/);
    assert.equal(existsSync(join(scratch, 'image-publisher')), false); cases++;
    const stripEntry = join(scratch, 'entry-second-generation');
    function stripArgs({ strip = stripExecutable, authority = true } = {}) {
      rmSync(stripEntry, { force: true });
      run('/usr/bin/cc', ['-std=c11', '-O2', seedC, '-o', stripEntry]);
      writeFileSync(seedReference, 'native seed');
      return ['--resource-profile', 'compiler', '--config', 'operation', 'strip-image-entry',
        '--execute', 'build.strip', strip, authority ? '--execute-directory' : '--process-directory', 'bootstrap.work', scratch,
        ...['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-c.oox', 'runtime/json-string-codec.oox'].flatMap(key =>
          ['--config', `binding.source/${key}`, seedC]),
        '--source', 'build/bytecode/oox-native.oox.ooxbc', seedReference];
    }
    writeFileSync(seedC, seedText);
    assert.equal(run(binary, stripArgs()).toString(), 'native bootstrap image entry stripped\n');
    assert.equal(run(stripEntry, []).toString(), 'native seed\n'); cases++;
    const stripAlias = join(scratch, 'strip-alias');
    rmSync(stripAlias, { force: true }); symlinkSync(stripExecutable, stripAlias);
    const aliasArgs = stripArgs({ strip: stripAlias });
    const beforeStrip = readFileSync(stripEntry), beforeStripStat = lstatSync(stripEntry);
    const aliasResult = invoke(binary, aliasArgs);
    assert.equal(aliasResult.status, 1); assert.equal(aliasResult.stdout.length, 0);
    assert.match(aliasResult.stderr.toString(), /process grant open failed/);
    assert.deepEqual(readFileSync(stripEntry), beforeStrip);
    assert.equal(lstatSync(stripEntry).ino, beforeStripStat.ino); cases++;
    for (const [options, diagnostic] of [
      [{ authority: false }, /lacks executable admission/],
      [{ strip: fixture }, /bootstrap strip unexpected output/],
    ]) {
      const result = invoke(binary, stripArgs(options));
      assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
      assert.match(result.stderr.toString(), diagnostic); cases++;
    }
    const absentStrip = stripArgs(); rmSync(stripEntry);
    const absentStripResult = invoke(binary, absentStrip);
    assert.equal(absentStripResult.status, 1); assert.equal(absentStripResult.stdout.length, 0);
    assert.match(absentStripResult.stderr.toString(), /bootstrap child diagnostics/); cases++;
    const changedStrip = stripArgs(); writeFileSync(seedReference, 'different');
    const changedStripResult = invoke(binary, changedStrip);
    assert.equal(changedStripResult.status, 1); assert.equal(changedStripResult.stdout.length, 0);
    assert.match(changedStripResult.stderr.toString(), /bootstrap stage output differs: 15/); cases++;
    const missingStrip = stripArgs(); missingStrip.splice(missingStrip.indexOf('build/bytecode/oox-native.oox.ooxbc') - 1, 3);
    missingStrip.push('--source', 'unused', seedC);
    const missingStripResult = invoke(binary, missingStrip);
    assert.equal(missingStripResult.status, 1); assert.equal(missingStripResult.stdout.length, 0);
    assert.match(missingStripResult.stderr.toString(), /bootstrap stripped entry reference not granted/); cases++;
    const { args, output } = argumentsFor('sleep'); const child = spawn(binary, args, { cwd: scratch, env });
    let stdout = '', stderr = ''; child.stdout.on('data', data => { stdout += data; }); child.stderr.on('data', data => { stderr += data; });
    const completed = new Promise((resolve, reject) => { child.on('error', reject); child.on('close', code => resolve(code)); });
    const timer = setInterval(() => { if (existsSync(marker)) { clearInterval(timer); child.kill('SIGTERM'); } }, 10);
    const watchdog = setTimeout(() => child.kill('SIGKILL'), 5000);
    try { assert.equal(await completed, 1, stderr); } finally { clearInterval(timer); clearTimeout(watchdog); }
    assert.match(stderr, /bootstrap child cancelled/); assert.equal(stdout, ''); assert.equal(existsSync(output), false); cases++;
  }
  console.log(JSON.stringify({ cases, normalAndSanitized: true, nativeCompiler: true, rustHostExecution: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
