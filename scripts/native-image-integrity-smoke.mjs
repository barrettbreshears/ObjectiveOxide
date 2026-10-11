import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-image-integrity-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-image-integrity-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
let cases = 0;
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout.toString();
}
try {
  const application = join(scratch, 'application.oox');
  const driver = readFileSync(new URL('../runtime/native-image-integrity-driver.oox', import.meta.url), 'utf8');
  assert.equal(driver.split('let verifier = NativeImageIntegrity;').length, 2);
  writeFileSync(application, driver
    .replace('import "native-image-integrity.oox";', 'import "runtime/native-image-integrity.oox";')
    .replace('let verifier = NativeImageIntegrity;', `let verifier = NativeImageIntegrity;
      let rejected = [verifier verify: "{" expected: Bytes.sha256(Bytes.fromUtf8("{")) platform: Config.get("platform") architecture: Config.get("architecture")];
      if String.equals(rejected, "invalid image manifest JSON") {} else { Runtime.fail("image verifier failed recovery precondition"); }`));
  const sources = ['native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec']
    .flatMap(name => ['--source', `runtime/${name}.oox`, fileURLToPath(new URL(`../runtime/${name}.oox`, import.meta.url))]);
  const c = run(join(image, manifest.commandEntrypoint), ['compile', application, '--resource-profile', 'compiler', ...sources]);
  const cPath = join(scratch, 'verifier.c'); writeFileSync(cPath, c);
  const manifestPath = join(scratch, 'manifest.json');
  const payload = Buffer.from(Array.from({ length: 256 }, (_, i) => i));
  const payloadPath = join(scratch, 'payload.bin'); writeFileSync(payloadPath, payload);
  const original = { ...manifest, files: manifest.files.map(record => ({ path: record.path, bytes: payload.length, sha256: hash(payload) })) };
  const grants = original.files.flatMap(record => ['--asset', record.path, payloadPath]);
  for (const sanitized of [false, true]) {
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), cPath, '-o', binary,
      ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
    function check(text, diagnostic, assets = grants, expected = hash(Buffer.from(text))) {
      writeFileSync(manifestPath, text);
      assert.equal(run(binary, ['--resource-profile', 'compiler', '--source', 'manifest.json', manifestPath,
        ...assets, '--config', 'manifest', 'manifest.json', '--config', 'expected', expected,
        '--config', 'platform', process.platform, '--config', 'architecture', process.arch]), diagnostic + '\n'); cases++;
    }
    function mutation(edit, diagnostic, assets) {
      const value = structuredClone(original); edit(value); check(JSON.stringify(value), diagnostic, assets);
    }
    check(JSON.stringify(original), '');
    check(readFileSync(join(image, 'manifest.json'), 'utf8'), '', manifest.files.flatMap(record => ['--asset', record.path, join(image, record.path)]));
    check(JSON.stringify(original), 'image manifest digest mismatch', grants, '0'.repeat(64));
    check(JSON.stringify(original), 'invalid image manifest digest', grants, 'bad');
    check(' '.repeat(16385), 'image manifest character limit exceeded');
    check('{', 'invalid image manifest JSON');
    check('[]', 'invalid image manifest schema');
    mutation(value => { value.formatVersion = 2; }, 'unsupported image manifest format');
    mutation(value => { value.kind = 'other'; }, 'invalid image manifest kind');
    mutation(value => { value.platform = 'other'; }, 'image platform mismatch');
    mutation(value => { value.architecture = 'other'; }, 'image architecture mismatch');
    mutation(value => { value.entrypoint = '../outside'; }, 'invalid image entrypoint');
    mutation(value => { value.commandEntrypoint = 'other'; }, 'invalid image command entrypoint');
    mutation(value => { value.installedRustCommandReplaced = true; }, 'invalid image Rust boundary claim');
    mutation(value => { value.modes.reverse(); }, 'invalid image modes');
    mutation(value => { value.commands.pop(); }, 'invalid image commands');
    mutation(value => { value.extra = 1; }, 'invalid image manifest schema');
    check(JSON.stringify(original).replace('"formatVersion":3', '"formatVersion":3,"formatVersion":3'), 'invalid image manifest schema');
    check(JSON.stringify(original).replace('"formatVersion":3', '"formatVersion\\nkind":3'), 'invalid image manifest schema');
    mutation(value => { value.files.pop(); }, 'invalid image file inventory');
    mutation(value => { value.files = {}; }, 'invalid image file inventory');
    mutation(value => { value.files[0] = 'not a record'; }, 'invalid image file record');
    mutation(value => { value.files[0].path = '../escape'; }, 'unsafe image path');
    mutation(value => { value.files[0].path = 'bin/unknown'; }, 'unexpected image path');
    mutation(value => { value.files[1].path = value.files[0].path; }, 'duplicate image path');
    mutation(value => { value.files[0].path = 1; }, 'invalid image path type');
    mutation(value => { value.files[0].sha256 = 1; }, 'invalid image digest type');
    mutation(value => { value.files[0].sha256 = 'A'.repeat(64); }, 'invalid image file digest');
    mutation(value => { value.files[0].sha256 = '0'.repeat(64); }, 'artifact digest mismatch');
    for (const bytes of [0, -1, 0.5, 8388609]) mutation(value => { value.files[0].bytes = bytes; }, 'invalid image file size');
    mutation(value => { value.files[0].bytes = '256'; }, 'invalid image size type');
    mutation(value => { value.files[0].bytes = 257; }, 'image file size mismatch');
    mutation(value => { value.files[0].extra = true; }, 'invalid image file record');
    check(JSON.stringify(original).replace('"bytes":256', '"bytes":256,"bytes":256'), 'invalid image file record');
    check(JSON.stringify(original).replace('"bytes":256', '"bytes":2.56e2'), 'invalid image file size');
    check(JSON.stringify(original), 'image snapshot not granted', grants.slice(3));
    mutation(value => { value.files.reverse(); }, '');
    check(JSON.stringify(original), '');
  }
  console.log(JSON.stringify({ normalAndSanitized: true, cases, actualImageVerified: true, pinnedManifestDigest: true,
    exactInventoryAndSizes: true, immutableExplicitSnapshots: true, reuseAfterRejection: true, executablePermissionsVerified: false,
    bootstrapEvidenceSemanticsVerified: false, signaturesVerified: false, defaultRustHostReplaced: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
