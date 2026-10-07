import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-http-legacy-url-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-legacy-url-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
function decode(text) {
  const input = Buffer.from(text);
  const bytes = [];
  const hex = byte => byte >= 48 && byte <= 57 ? byte - 48 : byte >= 65 && byte <= 70 ? byte - 55 : byte >= 97 && byte <= 102 ? byte - 87 : -1;
  for (let index = 0; index < input.length; index++) {
    const byte = input[index];
    if (byte === 43) bytes.push(32);
    else if (byte === 37 && index + 2 < input.length && hex(input[index + 1]) >= 0 && hex(input[index + 2]) >= 0) {
      bytes.push(hex(input[index + 1]) * 16 + hex(input[index + 2]));
      index += 2;
    } else bytes.push(byte);
  }
  return new TextDecoder('utf-8', { ignoreBOM: true }).decode(Uint8Array.from(bytes));
}
const prefix = `import "http-legacy-url.oox";
fn body(records: &String) -> HttpBodyOctets {
    let result = HttpBodyOctets limit: 4096;
    let cursor = TokenCursor.new(records);
    let syntax = HttpBodyFraming body: 0 headers: 1 bytes: 1;
    while [syntax not: [cursor isEmpty]] { [result append: Number.parse([cursor next])]; }
    return result;
}
fn check(records: &String, expected: &String, key: &String, value: &String, count: Number) -> Bool {
    let input = body(records);
    let codec = HttpLegacyUrlCodec bytes: 4096;
    let decoded = [codec decode: input];
    let field = [codec field: input name: key];
    let again = [codec field: input name: key];
    if String.equals(decoded.value, expected) {
        if String.isEmpty(decoded.error) {
            if String.equals(field.value, value) {
                if String.isEmpty(field.error) {
                    if String.equals(Number.toString(field.count), Number.toString(count)) {
                        if String.equals(again.value, field.value) { return true; }
                    }
                }
            }
        }
    }
    return false;
}
fn checkRequest(records: &String, expected: &String, value: &String, count: Number) -> Bool {
    let input = body(records);
    let normalized = [input lossySnapshot];
    let text = [normalized utf8];
    let codec = HttpLegacyUrlCodec bytes: input.count;
    let field = [codec requestField: input name: "text"];
    if String.equals(text.value, expected) {
        if String.isEmpty(text.error) {
            if String.equals(field.value, value) {
                if String.isEmpty(field.error) {
                    if String.equals(Number.toString(field.count), Number.toString(count)) { return true; }
                }
            }
        }
    }
    return false;
}
`;
try {
  const grants = [];
  const sourceHashes = {};
  for (const name of ['http-legacy-url', 'http-form', 'http-url-encoding', 'http-request-framing', 'http-body-framing', 'http-host', 'http-media-type', 'http-header-fields']) {
    const content = readFileSync(new URL(`../runtime/${name}.oox`, import.meta.url));
    const path = join(scratch, `${name}.oox`);
    writeFileSync(path, content);
    sourceHashes[name] = hash(content);
    grants.push('--source', `${name}.oox`, path);
  }
  const texts = Array.from({ length: 256 }, (_, byte) => `text=%${byte.toString(16).padStart(2, '0')}`);
  texts.push(...['%E2%82', '%E2%82A', '%E0%80%80', '%ED%A0%80', '%F0%80%80%80', '%F4%90%80%80', '%F0%90%80A', '%F0%90%80', '%EF%BB%BF', '%F4%8F%BF%BF', '%C2%C2%A2', '%E2%28%A1', '%252F', 'a%00b', '%G0%0G%', '%2', '%€', '%aé', 'café+%E9%9B%AA'].map(value => `text=${value}`));
  texts.push('text=first&text=second', 'ignored&text=', 'text=a=b+c&bad=%FF', '&&text=x&&', 'text=%00%0A', 'other=value');
  const cases = texts.map(text => {
    const pair = text.split('&').find(pair => pair.includes('=') && decode(pair.slice(0, pair.indexOf('='))) === 'text');
    return { text, key: 'text', expected: decode(text), value: pair === undefined ? '' : decode(pair.slice(pair.indexOf('=') + 1)), count: pair === undefined ? 0 : 1 };
  });
  cases.push({ text: '=empty&=later', key: '', expected: '=empty&=later', value: 'empty', count: 1 });
  cases.push({ text: 'k%C3%A9=%E2%82&k%C3%A9=later', key: 'ké', expected: decode('k%C3%A9=%E2%82&k%C3%A9=later'), value: '\ufffd', count: 1 });
  const requestBytes = Array.from({ length: 256 }, (_, byte) => Buffer.concat([Buffer.from('text='), Buffer.from([byte]), Buffer.from('%A9')]));
  requestBytes.push(...[[226, 130], [226, 130, 65], [237, 160, 128], [244, 144, 128, 128], [240, 144, 128, 65], [195, 169], [239, 187, 191], [244, 143, 191, 191]].map(bytes => Buffer.concat([Buffer.from('text='), Buffer.from(bytes)])));
  for (const bytes of requestBytes) {
    const normalized = new TextDecoder('utf-8', { ignoreBOM: true }).decode(bytes);
    const pair = normalized.split('&').find(pair => pair.includes('=') && decode(pair.slice(0, pair.indexOf('='))) === 'text');
    cases.push({ request: true, text: bytes, expected: normalized, value: pair === undefined ? '' : decode(pair.slice(pair.indexOf('=') + 1)), count: pair === undefined ? 0 : 1 });
  }
  const artifacts = [];
  for (let offset = 0; offset < cases.length; offset += 32) {
    const batch = cases.slice(offset, offset + 32);
    const source = Buffer.from(prefix + `fn main() {\n${batch.map(c => `println(${c.request ? 'checkRequest' : 'check'}(${(c.request ? [Array.from(Buffer.from(c.text)).join('\n'), c.expected, c.value] : [Array.from(Buffer.from(c.text)).join('\n'), c.expected, c.key, c.value]).map(value => JSON.stringify(value)).join(', ')}, ${c.count}));`).join('\n')}\n}\n`);
    const input = join(scratch, 'legacy-url.oox');
    writeFileSync(input, source);
    const ir = run(join(image, manifest.commandEntrypoint), ['bytecode', input, '--resource-profile', 'compiler', ...grants]);
    const artifact = join(scratch, 'legacy-url.ooxbc');
    writeFileSync(artifact, ir);
    const c = run(join(image, manifest.commandEntrypoint), ['lower', artifact, '--resource-profile', 'compiler']);
    const cPath = join(scratch, 'legacy-url.c');
    writeFileSync(cPath, c);
    const expected = Buffer.from('true\n'.repeat(batch.length));
    const program = join(scratch, 'legacy-url');
    run('/usr/bin/cc', ['-std=c11', '-O2', cPath, '-o', program], process.env);
    assert.deepEqual(run(program, []), expected);
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', cPath, '-o', `${program}-sanitized`], process.env);
    assert.deepEqual(run(`${program}-sanitized`, [], { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }), expected);
    artifacts.push({ offset, cases: batch.length, corpusSha256: hash(source), irSha256: hash(ir), cSha256: hash(c) });
  }
  const driverSource = readFileSync(new URL('../runtime/http-legacy-url-driver.oox', import.meta.url));
  const driverPath = join(scratch, 'profile-driver.oox');
  writeFileSync(driverPath, driverSource);
  const driverBuild = join(scratch, 'profile-build');
  run(join(image, manifest.commandEntrypoint), ['build', driverPath, driverBuild, '--resource-profile', 'compiler', ...grants]);
  const harness = readFileSync(new URL('../harnesses/runtime-http-legacy-url.ooxh', import.meta.url), 'utf8');
  const driverExpected = Buffer.from(harness.split('\n').filter(line => line.startsWith('expect-output ')).map(line => JSON.parse(line.slice('expect-output '.length)) + '\n').join(''));
  assert.deepEqual(run(join(driverBuild, 'program'), []), driverExpected);
  console.log(JSON.stringify({ cases: cases.length, singleOctets: 256, requestNormalizationCases: requestBytes.length, rawBodySingleOctets: 256, sourceHashes, artifacts,
    nativeProfileHarnessVerified: true, driverSourceSha256: hash(driverSource), harnessSha256: hash(harness),
    repeatedQueriesVerified: true, addressAndUndefinedSanitizersVerified: true, rustLauncherInvoked: false }, null, 2));
} finally { rmSync(scratch, { recursive: true, force: true }); }
