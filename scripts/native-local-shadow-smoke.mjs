import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';
import { buildCurrentCompiler } from './native-current-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-local-shadow-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-local-shadow-'));
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 170000, maxBuffer: 2 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
try {
  const current = buildCurrentCompiler({ image, manifest, root, scratch, run });
  const artifact = join(scratch, 'shadow.ooxbc'), c = join(scratch, 'shadow.c');
  const bytes = run(current.binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
    '--config', 'compiler.input', 'shadow.oox', '--source', 'shadow.oox', join(root, 'fixtures/compiler-local-shadow.oox')]);
  assert.ok(bytes.toString().startsWith('oox-bytecode 1\n'), bytes.toString());
  writeFileSync(artifact, bytes);
  writeFileSync(c, run(join(image, manifest.commandEntrypoint), ['lower', artifact, '--resource-profile', 'compiler']));
  const expected = '2\n1\n3\n1\n5\n4\n1\n6\n1\n3\n2\n';
  const results = [];
  for (const sanitized of [false, true]) {
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), c, '-o', binary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    const actual = run(binary, [], sanitized ? { ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' } : {}).toString();
    results.push({ sanitized, expected, actual, isolated: actual === expected });
  }
  console.log(JSON.stringify({ selfBytecodeReproduced: true, sourceSha256: current.sourceSha256,
    seedSourceSha256: current.seedSourceSha256, bytecodeSha256: current.bytecodeSha256,
    loweredCSha256: current.loweredCSha256,
    results, productionAccepted: false }));
  for (const result of results) assert.equal(result.actual, result.expected, 'native lexical shadowing must preserve outer bindings');
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
