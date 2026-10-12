import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-bootstrap-evidence-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
for (const path of imageSources) assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL('../' + path, import.meta.url)));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-bootstrap-evidence-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const env = { PATH: '/usr/bin:/bin', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
const original = JSON.parse(readFileSync(join(image, 'share/bootstrap-verification.json')));
let cases = 0;
function run(command, args) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout.toString();
}
try {
  const application = join(scratch, 'application.oox');
  writeFileSync(application, `import "runtime/native-bootstrap-evidence.oox";
    fn main() { let verifier = NativeImageVerification;
      let evidence = NativeBootstrapEvidence;
      if String.equals([evidence verify: "{" platform: Config.get("platform") architecture: Config.get("architecture")], "invalid bootstrap evidence JSON") {} else { Runtime.fail("evidence recovery precondition"); }
      println([verifier verify: File.read("manifest.json") expected: Config.get("expected") platform: Config.get("platform") architecture: Config.get("architecture")]); }`);
  const sources = ['native-bootstrap-evidence', 'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec']
    .flatMap(name => ['--source', `runtime/${name}.oox`, fileURLToPath(new URL(`../runtime/${name}.oox`, import.meta.url))]);
  const c = run(join(image, manifest.commandEntrypoint), ['compile', application, '--resource-profile', 'compiler', ...sources]);
  const cPath = join(scratch, 'verifier.c'); writeFileSync(cPath, c);
  const reportPath = join(scratch, 'report.json'), manifestPath = join(scratch, 'manifest.json');
  for (const sanitized of [false, true]) {
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), cPath, '-o', binary,
      ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
    function check(text, diagnostic, raw = false, changedArtifact = null, platform = process.platform) {
      writeFileSync(reportPath, text);
      const value = structuredClone(manifest);
      value.platform = platform;
      const row = value.files.find(row => row.path === 'share/bootstrap-verification.json');
      row.bytes = Buffer.byteLength(text); row.sha256 = hash(Buffer.from(text));
      const assets = value.files.flatMap(record => {
        if (record.path === row.path) return [raw ? '--asset' : '--source', row.path, reportPath];
        if (changedArtifact && record.path === 'share/compiler.ooxbc') {
          const path = join(scratch, 'changed.ooxbc'); writeFileSync(path, changedArtifact);
          record.bytes = changedArtifact.length; record.sha256 = hash(changedArtifact);
          return ['--asset', record.path, path];
        }
        return ['--asset', record.path, join(image, record.path)];
      });
      const encoded = JSON.stringify(value); writeFileSync(manifestPath, encoded);
      assert.equal(run(binary, ['--resource-profile', 'compiler', '--source', 'manifest.json', manifestPath, ...assets,
        '--config', 'expected', hash(Buffer.from(encoded)), '--config', 'platform', platform,
        '--config', 'architecture', process.arch]), diagnostic + '\n'); cases++;
    }
    function mutation(edit, diagnostic) { const report = structuredClone(original); edit(report); check(JSON.stringify(report), diagnostic); }
    check(JSON.stringify(original), '');
    check(JSON.stringify(original), 'bootstrap evidence text snapshot not granted', true);
    check('{', 'invalid bootstrap evidence JSON');
    check('{}', 'invalid bootstrap evidence schema');
    check(JSON.stringify(original).replace('"platform":', '"platform":"ignored","platform":'), 'invalid bootstrap evidence schema');
    for (const flag of ['exactNativeRegeneration', 'exactNativeEntryRegeneration', 'exactNativeEntrySourceExecution', 'exactNestedImportExecution'])
      mutation(report => { report[flag] = false; }, 'unverified bootstrap evidence claim');
    mutation(report => { report.rustLauncherInvoked = true; }, 'invalid bootstrap evidence Rust boundary');
    mutation(report => { report.physicalResourceAcceptance = true; }, 'invalid bootstrap evidence resource claim');
    mutation(report => { report.environment = 'inherited'; }, 'invalid bootstrap evidence boundary');
    mutation(report => { report.platform = 'other'; }, 'bootstrap evidence platform mismatch');
    mutation(report => { report.architecture = 'other'; }, 'bootstrap evidence architecture mismatch');
    mutation(report => { report.nativeBuildFlags.push('-Dunsafe'); }, 'invalid bootstrap evidence build flags');
    // Synthetic evidence checks policy on both platforms, not cross-platform execution.
    for (const platform of ['darwin', 'linux']) {
      const report = structuredClone(original);
      report.platform = platform;
      report.nativeBuildFlags = ['-std=c11', '-O2', ...(platform === 'linux' ? ['-B/usr/bin/'] : [])];
      check(JSON.stringify(report), '', false, null, platform);
      report.nativeBuildFlags = ['-std=c11', '-O1', ...(platform === 'linux' ? ['-B/usr/bin/'] : [])];
      check(JSON.stringify(report), platform === 'linux' ? '' : 'invalid bootstrap evidence build flags', false, null, platform);
      report.nativeBuildFlags = ['-std=c11', '-O2', ...(platform === 'darwin' ? ['-B/usr/bin/'] : [])];
      check(JSON.stringify(report), 'invalid bootstrap evidence build flags', false, null, platform);
    }
    mutation(report => { report.entryCSha256 = 'A'.repeat(64); }, 'invalid bootstrap evidence digest');
    mutation(report => { report.compilerArtifactBytes = -1; }, 'invalid bootstrap evidence artifact size');
    mutation(report => { report.resources.pop(); }, 'invalid bootstrap stage inventory');
    mutation(report => { report.resources.push(report.resources[0]); }, 'invalid bootstrap stage inventory');
    mutation(report => { report.resources[0].stage = 'fake'; }, 'bootstrap stage order mismatch');
    mutation(report => { report.resources[4].generation = 'seed'; }, 'bootstrap stage generation mismatch');
    mutation(report => { report.resources[10].resourceProfile = 'compiler'; }, 'bootstrap stage profile mismatch');
    for (const [key, value] of [['exitCode', 1], ['signal', 9], ['timedOut', true]])
      mutation(report => { report.resources[0][key] = value; }, 'bootstrap stage failed');
    mutation(report => { report.resources[0].userMicroseconds = -1; }, 'invalid bootstrap stage measurement');
    check(JSON.stringify(original).replace(/"userMicroseconds":\d+/, '"userMicroseconds":-9223372036854775808'), 'invalid bootstrap stage measurement');
    mutation(report => { report.resources[0].elapsedNanoseconds = '1'; }, 'invalid bootstrap stage measurement');
    mutation(report => { report.resources[2].outputBytes = 0; }, 'invalid bootstrap stage measurement');
    check(JSON.stringify(original).replace(/"userMicroseconds":\d+/, '"userMicroseconds":9223372036854775808'), 'invalid bootstrap stage measurement');
    check(JSON.stringify(original).replace(/"userMicroseconds":\d+/, '"userMicroseconds":1e2'), 'invalid bootstrap stage measurement');
    mutation(report => { delete report.resources[0].signal; }, 'invalid bootstrap stage schema');
    check(JSON.stringify(original).replace('"signal":0', '"signal":0,"si\\u0067nal":0'), 'invalid bootstrap stage schema');
    mutation(report => { report.resources[0].outputBytes++; }, 'bootstrap stage output size mismatch');
    mutation(report => { report.entryArtifactBytes++; for (const row of report.resources) if (row.stage === 'compile:oox-native.oox') row.outputBytes++; }, 'bootstrap evidence artifact size mismatch');
    for (const field of ['entryCSha256', 'entryArtifactSha256', 'entrySourceSha256', 'compilerSourceSha256', 'backendSourceSha256', 'codecSourceSha256'])
      mutation(report => { report[field] = '0'.repeat(64); }, 'bootstrap evidence payload mismatch');
    const artifact = Buffer.from(readFileSync(join(image, 'share/compiler.ooxbc'))); artifact[0] = 88;
    const invalidHeader = structuredClone(original); invalidHeader.entryArtifactSha256 = hash(artifact);
    check(JSON.stringify(invalidHeader), 'invalid bootstrap artifact header', false, artifact);
    check(JSON.stringify(original), '');
  }
  console.log(JSON.stringify({ normalAndSanitized: true, cases, actualImageVerified: true, twentyOrderedStages: true,
    sixPayloadRelationships: true, reuseAfterRejection: true, signaturesVerified: false, physicalResourcesAccepted: false,
    executablePermissionsVerified: false, defaultRustHostReplaced: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
