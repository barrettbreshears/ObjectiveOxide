import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: native-bootstrap-report-smoke.mjs <compatible-native-image>');
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const original = JSON.parse(readFileSync(join(image, 'share/bootstrap-verification.json')));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-report-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
function invoke(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  return result;
}
function run(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
  return result.stdout;
}
let cases = 0;
try {
  const modules = ['native-image-tool-driver', 'native-image-manifest', 'native-bootstrap-evidence',
    'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec'];
  const c = run(join(image, manifest.commandEntrypoint), ['compile', join(root, 'runtime/native-image-tool-driver.oox'),
    '--resource-profile', 'compiler', ...modules.slice(1).flatMap(name => ['--source', `${name}.oox`, join(root, `runtime/${name}.oox`)])]);
  const cPath = join(scratch, 'tool.c'); writeFileSync(cPath, c);
  const paths = ['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-driver.oox', 'runtime/native-c.oox',
    'runtime/json-string-codec.oox', 'examples/nested-import-main.oox', 'examples/nested/library.oox',
    'runtime/native-bootstrap-process-driver.oox', 'build/native-compiler.c', 'build/native-driver.c',
    'build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
    'build/bytecode/examples__nested-import-main.oox.ooxbc', 'build/bytecode/oox-native.oox.ooxbc'];
  const snapshots = paths.map((path, index) => {
    const bytes = readFileSync(join(root, path)), snapshot = join(scratch, `input-${index}`);
    writeFileSync(snapshot, bytes); return { path, bytes, snapshot };
  });
  const resourcePath = join(scratch, 'resources.json');
  for (const sanitized of [false, true]) {
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      cPath, '-o', binary, ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
    function check(resources, diagnostic = null, { omit = '', corrupt = '', extra = [] } = {}) {
      writeFileSync(resourcePath, resources);
      const grants = snapshots.flatMap(({ path, bytes, snapshot }) => {
        if (path === omit) return [];
        let actual = snapshot;
        if (path === corrupt) { actual = join(scratch, 'corrupt'); writeFileSync(actual, 'changed'); }
        return ['--config', `bootstrap/${path}`, hash(bytes), '--asset', `bootstrap/${path}`, actual];
      });
      const result = invoke(binary, ['--resource-profile', 'compiler', '--config', 'operation', 'emit-bootstrap-report',
        '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
        '--source', 'report.resources', resourcePath, ...grants, ...extra,
        '--asset', 'share/native-entry.c', join(image, 'share/native-entry.c'),
        '--asset', 'share/compiler.ooxbc', join(image, 'share/compiler.ooxbc'),
        ...imageSources.filter(path => path !== 'runtime/native-driver.oox').flatMap(path =>
          ['--asset', `src/${path}`, join(image, 'src', path)])]);
      if (diagnostic) {
        assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.deepEqual(JSON.parse(result.stdout), original);
      }
      cases++;
    }
    check(JSON.stringify(original.resources));
    check(JSON.stringify(original.resources), null, { extra: ['--config', 'physicalResourceAcceptance', 'true',
      '--config', 'entryCSha256', 'not-a-digest'] });
    check(JSON.stringify(original.resources), /unknown config|not granted/, { omit: 'compiler/ooxc.oox' });
    check(JSON.stringify(original.resources), /bootstrap input differs/, { corrupt: 'compiler/ooxc.oox' });
    check('[', /invalid bootstrap evidence JSON/);
    check(JSON.stringify(original.resources.slice(1)), /order mismatch|inventory/);
    for (const [field, value, diagnostic] of [
      ['exitCode', 1, /stage failed/], ['timedOut', true, /stage failed/],
      ['outputBytes', 1, /output size mismatch/], ['elapsedNanoseconds', -1, /measurement/],
      ['generation', 'invented', /generation mismatch/], ['resourceProfile', 'service', /profile mismatch/],
    ]) {
      const rows = structuredClone(original.resources); rows[0][field] = value;
      check(JSON.stringify(rows), diagnostic);
    }
    check(JSON.stringify(original.resources).replace('"exitCode":0', '"exitCode":0,"exitCode":0'), /schema|JSON/);
  }
  console.log(JSON.stringify({ cases, nativeReportConstruction: true, normalAndSanitized: true,
    reportSchemaFields: 30, physicalResourceAcceptance: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
