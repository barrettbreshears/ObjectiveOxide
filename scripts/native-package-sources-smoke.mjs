import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-package-sources-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-package-sources-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const canonical = value => Array.isArray(value) ? value.map(canonical) : value && typeof value === 'object'
  ? Object.fromEntries(Object.keys(value).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))).map(key => [key, canonical(value[key])])) : value;
let cases = 0;
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 170000, maxBuffer: 2 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString()); return result.stdout;
}
try {
  const imports = ['native-package-sources', 'native-package-manifest', 'source-path', 'json-syntax-parser', 'json-string-codec']
    .flatMap(name => ['--source', `${name}.oox`, join(root, `runtime/${name}.oox`)]);
  const c = run(join(image, manifest.commandEntrypoint), ['compile', join(root, 'runtime/native-package-sources-driver.oox'),
    '--resource-profile', 'compiler', ...imports]);
  const source = join(scratch, 'program.c'); writeFileSync(source, c);
  const input = join(scratch, 'manifest'), again = join(scratch, 'again');
  for (const sanitized of [false, true]) {
    const env = sanitized ? { ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' } : {};
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), source, '-o', binary, ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    function invoke(text, files = {}, { raw = [], next = null, operation = 'admit' } = {}) {
      writeFileSync(input, text); if (next !== null) writeFileSync(again, next);
      const grants = Object.entries(files).flatMap(([logical, bytes], index) => {
        const path = join(scratch, `file-${index}`); writeFileSync(path, bytes);
        return [raw.includes(logical) ? '--asset' : '--source', logical, path];
      });
      return run(binary, ['--resource-profile', 'compiler', '--config', 'package.operation', operation,
        '--config', 'package.input', 'package.input', '--source', 'package.input', input,
        ...(next === null ? [] : ['--source', 'package.again', again]), ...grants], env).toString().trim().split('\n').map(line => JSON.parse(line));
    }
    function accepted(text, files, expectedPaths = Object.keys(files)) {
      const result = invoke(text, files)[0]; assert.equal(result.valid, true, result.error);
      const inventory = result.inventory;
      assert.equal(inventory.manifestSha256, hash(Buffer.from(text)));
      assert.deepEqual(inventory.paths, expectedPaths);
      assert.equal(inventory.sourceCount, expectedPaths.length);
      assert.equal(inventory.totalBytes, expectedPaths.reduce((sum, path) => sum + Buffer.byteLength(files[path]), 0));
      assert.deepEqual(inventory.sourceBytes, Object.fromEntries(expectedPaths.map(path => [path, Buffer.byteLength(files[path])])));
      assert.deepEqual(inventory.sourceSha256, Object.fromEntries(expectedPaths.map(path => [path, hash(Buffer.from(files[path]))])));
      assert.equal(result.inventorySha256, hash(Buffer.from(JSON.stringify(canonical(inventory))))); cases++; return result;
    }
    const text = 'main "src/main.oox"\napplication "src/main.oox"\nlibrary "lib/core.oox"\ntypecheck_set "lib/core.oox" "linked/extra.oox"\n';
    const files = { 'src/main.oox': 'fn main() { println("site"); }\r\n', 'lib/core.oox': '', 'linked/extra.oox': '// \u03b1\n' };
    const first = accepted(text, files);
    accepted('name "empty"\n', {});
    accepted('source "src/\ue000.oox"\nsource "src/\ud800\udc00.oox"\n', { 'src/\ue000.oox': '', 'src/\ud800\udc00.oox': ' ' });
    const repositoryText = readFileSync(join(root, 'oox.pkg'), 'utf8');
    const declaration = invoke(repositoryText, {}, { operation: 'plan' })[0];
    assert.equal(declaration.valid, true, declaration.error);
    const paths = [...new Set([...declaration.graph.sources, ...declaration.graph.linkedSources])];
    const repositoryFiles = Object.fromEntries(paths.map(path => [path, readFileSync(join(root, path))]));
    accepted(repositoryText, repositoryFiles, paths);
    for (const [body, granted, options, diagnostic] of [
      ['source "missing.oox"', {}, {}, /text snapshot not granted/],
      ['source "src/main.oox"', { 'src/main.oox': 'valid' }, { raw: ['src/main.oox'] }, /text snapshot not granted/],
      ['main "missing.oox"', {}, {}, /main is not a declared source/],
      ['source "../a.oox"', {}, {}, /unsafe source path/],
      ['source "a.oox"\nsource "a.oox"', {}, {}, /duplicate declaration/],
      ['typecheck_set "linked.oox"', {}, {}, /text snapshot not granted/],
      ['source "big.oox"', { 'big.oox': 'x'.repeat(1048577) }, {}, /source byte budget exceeded/],
      [Array.from({ length: 256 }, (_, i) => `source "s${i}.oox"`).join('\n'), {}, {}, /source count budget exceeded/],
      [Array.from({ length: 5 }, (_, i) => `source "b${i}.oox"`).join('\n'),
        Object.fromEntries(Array.from({ length: 5 }, (_, i) => [`b${i}.oox`, 'x'.repeat(1048576)])), {}, /aggregate source byte budget exceeded/],
    ]) {
      const rejected = invoke(body, granted, options)[0]; assert.equal(rejected.valid, false);
      assert.match(rejected.error, diagnostic);
      assert.deepEqual(Object.keys(rejected).sort(), ['error', 'formatVersion', 'kind', 'valid']); cases++;
    }
    accepted('source "max.oox"', { 'max.oox': 'x'.repeat(1048576) });
    const four = Object.fromEntries(Array.from({ length: 4 }, (_, i) => [`b${i}.oox`, 'x'.repeat(1048576)]));
    accepted(Object.keys(four).map(path => `source "${path}"`).join('\n'), four);
    const maximum = Object.fromEntries(Array.from({ length: 255 }, (_, i) => [`s${i}.oox`, '']));
    accepted(Object.keys(maximum).map(path => `source "${path}"`).join('\n'), maximum);
    const changed = accepted(text, { ...files, 'lib/core.oox': 'changed' });
    assert.notEqual(changed.inventorySha256, first.inventorySha256);
    const changedManifest = accepted(text + '# exact bytes bound\n', files);
    assert.notEqual(changedManifest.inventorySha256, first.inventorySha256);
    const recovery = invoke('source "missing.oox"', files, { next: text });
    assert.equal(recovery[0].valid, false); assert.deepEqual(recovery[1], first); cases++;
    const retained = invoke(text, files, { next: 'source "missing.oox"' });
    assert.deepEqual(retained[0], first); assert.equal(retained[1].valid, false); cases++;
  }
  console.log(JSON.stringify({ cases, normalAndSanitized: true, nativeCompiler: true,
    sourceSnapshotsBound: true, importsValidated: false, linkedTypecheckExecuted: false,
    defaultRustHostRemoved: false, productionAccepted: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
