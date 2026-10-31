import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const script = join(dirname(fileURLToPath(import.meta.url)), 'native-bootstrap-verify.mjs');

for (const options of [['--from-image'], ['--unknown', 'value'], ['--from-image', 'a', '--from-image', 'b'], ['--from-image', '/nonexistent/oxide-seed-image'],
  ['--build-optimization', 'O0'], ['--build-optimization', 'O3'], ['--build-optimization', 'O1 -Dunsafe'],
  ['--build-optimization', 'O2', '--build-optimization', 'O2']]) {
  test(`native bootstrap rejects invalid starting-image options ${options.join(' ')}`, () => {
    const result = spawnSync(process.execPath, [script, ...options], { encoding: 'utf8', timeout: 10000 });
    assert.ifError(result.error); assert.equal(result.signal, null); assert.equal(result.status, 1); assert.equal(result.stdout, '');
  });
}

// Deliberately invalid native seeds isolate the verifier's rejection paths.
const fixtureProgram = {"version":1,"stages":[{"stage":"compile:compiler/ooxc.oox","generation":"seed","profile":"compiler","binary":"seed-compiler","configs":{"compiler.input":"compiler/ooxc.oox","compiler.mode":"bytecode"},"sources":[{"name":"compiler/ooxc.oox","origin":"source","key":"compiler/ooxc.oox"}],"output":"compilerArtifact","build":""},{"stage":"compile:runtime/native-driver.oox","generation":"seed","profile":"compiler","binary":"seed-compiler","configs":{"compiler.input":"runtime/native-driver.oox","compiler.mode":"bytecode"},"sources":[{"name":"runtime/native-driver.oox","origin":"source","key":"runtime/native-driver.oox"},{"name":"runtime/native-c.oox","origin":"source","key":"runtime/native-c.oox"},{"name":"runtime/json-string-codec.oox","origin":"source","key":"runtime/json-string-codec.oox"}],"output":"driverArtifact","build":""},{"stage":"lower:compiler.ooxbc","generation":"seed","profile":"compiler","binary":"seed-driver","configs":{"native.input":"compiler.ooxbc"},"sources":[{"name":"compiler.ooxbc","origin":"output","key":"compilerArtifact"}],"output":"regeneratedCompilerC","build":"regenerated-compiler"}]};
function nativeSeed(program = fixtureProgram, rejectChild = false, rejectRunner = false, duplicateReceipt = false) {
  let receipt = JSON.stringify(program.stages.map(() => ({ elapsedNanoseconds: 1, userMicroseconds: 0, systemMicroseconds: 0, peakResidentBytes: 1, exitCode: 0, signal: 0, timedOut: false })));
  if (duplicateReceipt) receipt = receipt.replace('"exitCode":0', duplicateReceipt === 'escaped'
    ? '"ex\\u0069tCode":1,"exitCode":0' : '"exitCode":1,"exitCode":0');
  const processTool = `#include <stdio.h>
#include <string.h>
int main(int argc,char **argv){
 const char *output="",*key="";
 for(int i=1;i+2<argc;i++){
  if(!strcmp(argv[i],"--output")&&!strncmp(argv[i+1],"stage/",6)){
   key=argv[i+1]+6;output=argv[i+2];
   FILE *file=fopen(output,"wb");if(!file)return 1;
   fputs(!strcmp(key,"driverArtifact")?"driver\\n":"compiler\\n",file);fclose(file);
  }
 }
 ${rejectRunner ? 'fputs("native-error: execution deadline exceeded", stderr); return 1;' : ''}
 puts(${JSON.stringify(receipt)});return 0;
}
`;
  const stageTool = `#include <stdio.h>
#include <string.h>
#include <stdlib.h>
int main(int argc, char **argv) {
  const char *operation = "", *index = "", *actual = "", *reference = "", *childReport = "";
  for (int i = 1; i + 2 < argc; ++i) {
    if (!strcmp(argv[i], "--config")) {
      if (!strcmp(argv[i+1], "operation")) operation = argv[i+2];
      if (!strcmp(argv[i+1], "stage.index")) index = argv[i+2];
    }
    if (!strcmp(argv[i], "--source")) {
      if (!strcmp(argv[i+1], "child.report")) childReport = argv[i+2];
      if (!strcmp(argv[i+1], "actual")) actual = argv[i+2];
      if (!strcmp(argv[i+1], !strcmp(index,"0") ? "build/bytecode/ooxc.oox.ooxbc" :
          !strcmp(index,"1") ? "build/bytecode/runtime__native-driver.oox.ooxbc" : "build/native-compiler.c")) reference = argv[i+2];
    }
  }
  if (!strcmp(operation, "emit-bootstrap-program")) { puts(${JSON.stringify(JSON.stringify(program))}); return 0; }
  if (!strcmp(operation, "inspect-bootstrap-completion")) { fputs("incomplete bootstrap program", stderr); return 1; }
  if (!strcmp(operation, "plan-bootstrap-stage")) { puts("native bootstrap stage planned"); return 0; }
  if (!strcmp(operation, "inspect-bootstrap-child")) {
    ${rejectChild ? 'fputs("bootstrap child rejected", stderr); return 1;' : ''}
    FILE *report = fopen(childReport, "rb");
    char line[4096];
    if (!report || !fgets(line, sizeof(line), report)) return 1;
    fclose(report);
    fputs(line + 16, stdout); return 0;
  }
  FILE *a = fopen(actual, "rb"), *r = fopen(reference, "rb");
  if (!a || !r) return 1;
  int x, y, equal = 1;
  while ((y = fgetc(r)) != EOF) { x = fgetc(a); if (x != y) equal = 0; }
  if (atoi(index) < 2 && fgetc(a) != '\\n') equal = 0;
  if (fgetc(a) != EOF) equal = 0;
  fclose(a); fclose(r);
  if (!equal) { fprintf(stderr, "bootstrap stage output differs: %s", index); return 1; }
  puts("native bootstrap stage accepted"); return 0;
}
`;
  const seed = `#include <stdio.h>
#include <string.h>
int main(int argc, char **argv) {
  int driver = 0;
  for (int i = 1; i < argc; ++i) {
    if (!strcmp(argv[i], "native-bootstrap-process-driver.oox")) { puts("process-tool"); return 0; }
    if (!strcmp(argv[i], "process-driver.ooxbc")) { fputs(${JSON.stringify(processTool)}, stdout); return 0; }
    if (!strcmp(argv[i], "native-image-tool-driver.oox")) { puts("stage-tool"); return 0; }
    if (!strcmp(argv[i], "stage-tool.ooxbc")) { fputs(${JSON.stringify(stageTool)}, stdout); return 0; }
    if (!strcmp(argv[i], "runtime/native-driver.oox")) driver = 1;
  }
  puts(driver ? "driver" : "compiler");
  return 0;
}
`;
  return seed;
}

for (const [name, compilerArtifact, driverArtifact, diagnostic, omitEntry, truncated, rejectChild, rejectRunner, duplicateReceipt] of [
  ['shadowed resource receipt', 'compiler', 'driver', 'duplicate JSON object key', false, false, false, false, true],
  ['escaped shadowed resource receipt', 'compiler', 'driver', 'duplicate JSON object key', false, false, false, false, 'escaped'],
  ['stale compiler bytecode', 'stale-compiler', 'driver', 'bootstrap stage output differs: 0'],
  ['stale driver bytecode', 'compiler', 'stale-driver', 'bootstrap stage output differs: 1'],
  ['changed regenerated C', 'compiler', 'driver', 'bootstrap stage output differs: 2'],
  ['missing combined entry artifact', 'compiler', 'driver', 'oox-native.oox.ooxbc', true],
  ['truncated emitted program', 'compiler', 'driver', 'incomplete bootstrap program', false, true],
  ['rejected child receipt', 'compiler', 'driver', 'bootstrap child rejected', false, false, true],
  ['executor deadline with partial files', 'compiler', 'driver', 'native-error: execution deadline exceeded', false, false, false, true],
]) {
  test(`native bootstrap rejects ${name}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'oxide-bootstrap-rejection-'));
    try {
      mkdirSync(join(root, 'scripts'));
      mkdirSync(join(root, 'compiler'));
      mkdirSync(join(root, 'runtime'));
      mkdirSync(join(root, 'examples/nested'), { recursive: true });
      for (const source of ['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-driver.oox',
        'runtime/native-c.oox', 'runtime/json-string-codec.oox', 'runtime/native-bootstrap-process-driver.oox',
        ...['native-image-tool-driver', 'native-image-manifest', 'native-bootstrap-evidence',
          'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser'].map(name => `runtime/${name}.oox`),
        'examples/nested-import-main.oox', 'examples/nested/library.oox']) {
        writeFileSync(join(root, source), 'fixture');
      }
      mkdirSync(join(root, 'build/bytecode'), { recursive: true });
      const verifier = join(root, 'scripts/native-bootstrap-verify.mjs');
      copyFileSync(script, verifier);
      copyFileSync(join(dirname(script), 'native-bootstrap-program.mjs'), join(root, 'scripts/native-bootstrap-program.mjs'));
      copyFileSync(join(dirname(script), 'native-bootstrap-progress.mjs'), join(root, 'scripts/native-bootstrap-progress.mjs'));
      copyFileSync(join(dirname(script), 'native-bootstrap-tool-build.mjs'), join(root, 'scripts/native-bootstrap-tool-build.mjs'));
      copyFileSync(join(dirname(script), 'native-system-compiler.mjs'), join(root, 'scripts/native-system-compiler.mjs'));
      copyFileSync(join(dirname(script), 'native-compiler-image.mjs'), join(root, 'scripts/native-compiler-image.mjs'));
      copyFileSync(join(dirname(script), 'checked-file-read.mjs'), join(root, 'scripts/checked-file-read.mjs'));
      copyFileSync(join(dirname(script), 'unique-json.mjs'), join(root, 'scripts/unique-json.mjs'));
      copyFileSync(join(dirname(script), 'native-resource-probe.c'), join(root, 'scripts/native-resource-probe.c'));
      const seed = nativeSeed(truncated ? { version: 1, stages: fixtureProgram.stages.slice(0, 1) } : fixtureProgram, rejectChild, rejectRunner, duplicateReceipt);
      writeFileSync(join(root, 'build/native-compiler.c'), seed);
      writeFileSync(join(root, 'build/native-driver.c'), seed);
      writeFileSync(join(root, 'build/bytecode/ooxc.oox.ooxbc'), compilerArtifact);
      writeFileSync(join(root, 'build/bytecode/runtime__native-driver.oox.ooxbc'), driverArtifact);
      writeFileSync(join(root, 'build/bytecode/examples__nested-import-main.oox.ooxbc'), 'nested');
      if (!omitEntry) writeFileSync(join(root, 'build/bytecode/oox-native.oox.ooxbc'), 'entry');
      const image = join(root, 'image');
      const result = spawnSync(process.execPath, [verifier, '--export', image], {
        encoding: 'utf8', timeout: 60000, maxBuffer: 1024 * 1024,
      });
      assert.ifError(result.error);
      assert.equal(result.signal, null);
      assert.equal(result.status, 1);
      assert.equal(result.stdout, '', 'failed verification must not emit a success report');
      assert.ok(result.stderr.includes(diagnostic), result.stderr);
      if (rejectRunner) {
        assert.ok(result.stderr.includes('bootstrap partial progress (not acceptance):'));
        assert.ok(result.stderr.includes('"stageAcceptanceEstablished":false'));
        assert.ok(result.stderr.includes('"outputPublished":true'));
      }
      assert.equal(existsSync(image), false, 'failed bootstrap must not export an image');
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}
