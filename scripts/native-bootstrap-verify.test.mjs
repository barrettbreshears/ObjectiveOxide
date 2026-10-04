import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const script = join(dirname(fileURLToPath(import.meta.url)), 'native-bootstrap-verify.mjs');

// Deliberately invalid native seeds isolate the verifier's rejection paths.
const seed = `#include <stdio.h>
#include <string.h>
int main(int argc, char **argv) {
  int driver = 0;
  for (int i = 1; i < argc; ++i)
    if (!strcmp(argv[i], "runtime/native-driver.oox")) driver = 1;
  puts(driver ? "driver" : "compiler");
  return 0;
}
`;

for (const [name, compilerArtifact, driverArtifact, diagnostic, omitEntry] of [
  ['stale compiler bytecode', 'stale-compiler', 'driver', 'compiler bytecode reproduction differs'],
  ['stale driver bytecode', 'compiler', 'stale-driver', 'driver bytecode reproduction differs'],
  ['changed regenerated C', 'compiler', 'driver', 'compiler C regeneration differs'],
  ['missing combined entry artifact', 'compiler', 'driver', 'oox-native.oox.ooxbc', true],
]) {
  test(`native bootstrap rejects ${name}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'oxide-bootstrap-rejection-'));
    try {
      mkdirSync(join(root, 'scripts'));
      mkdirSync(join(root, 'compiler'));
      mkdirSync(join(root, 'runtime'));
      mkdirSync(join(root, 'examples/nested'), { recursive: true });
      for (const source of ['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-driver.oox',
        'runtime/native-c.oox', 'runtime/json-string-codec.oox',
        'examples/nested-import-main.oox', 'examples/nested/library.oox']) {
        writeFileSync(join(root, source), 'fixture');
      }
      mkdirSync(join(root, 'build/bytecode'), { recursive: true });
      const verifier = join(root, 'scripts/native-bootstrap-verify.mjs');
      copyFileSync(script, verifier);
      copyFileSync(join(dirname(script), 'native-resource-report.mjs'), join(root, 'scripts/native-resource-report.mjs'));
      copyFileSync(join(dirname(script), 'native-compiler-image.mjs'), join(root, 'scripts/native-compiler-image.mjs'));
      copyFileSync(join(dirname(script), 'native-resource-probe.c'), join(root, 'scripts/native-resource-probe.c'));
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
      assert.equal(existsSync(image), false, 'failed bootstrap must not export an image');
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}
