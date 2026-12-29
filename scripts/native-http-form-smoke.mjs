import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { fixtureString } from './oox-fixture-string.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-http-form-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-form-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
try {
  const grants = [];
  const sourceHashes = {};
  for (const name of ['http-form', 'http-url-encoding', 'http-request-framing', 'http-body-framing', 'http-host', 'http-media-type', 'http-header-fields']) {
    const content = readFileSync(new URL(`../runtime/${name}.oox`, import.meta.url));
    const path = join(scratch, `${name}.oox`);
    writeFileSync(path, content);
    sourceHashes[name] = hash(content);
    grants.push('--source', `${name}.oox`, path);
  }
  const cases = [];
  const add = (text, key, value, error = '', count = error ? 0 : 1) => cases.push({ text, key, value, error, count });
  for (let octet = 0; octet < 256; octet++) {
    const encoded = `%${octet.toString(16).padStart(2, '0')}`;
    const error = octet < 128 ? '' : octet >= 194 && octet <= 244 ? 'incomplete UTF-8 body' : 'invalid UTF-8 body';
    add(`text=${encoded}`, 'text', error ? '' : String.fromCodePoint(octet), error);
  }
  for (const value of ['\u00e9', '\u{1f600}', '\ufeff', '\u{10ffff}', 'a\n\r\t\u0000"&=+']) {
    const encoded = [...Buffer.from(value)].map(byte => `%${byte.toString(16).padStart(2, '0')}`).join('');
    add(`text=${encoded}`, 'text', value);
  }
  for (const encoded of ['%', '%0', '%GG', '%0g', '%g0']) add(`text=${encoded}`, 'text', '', 'invalid HTTP form escape');
  for (const encoded of ['%C0%AF', '%ED%A0%80', '%F4%90%80%80', '%E2%28%A1']) add(`text=${encoded}`, 'text', '', 'invalid UTF-8 body');
  add('&&text=a=b+c&&', 'text', 'a=b c');
  add('%0a=%00%0a', '\n', '\u0000\n');
  add('=empty-name', '', 'empty-name');
  add('text=', 'text', '');
  add('text=a&text=b', 'text', '', 'ambiguous HTTP form field', 2);
  add('ok=first&bad=%GG', 'ok', '', 'invalid HTTP form escape');
  add('absent', 'absent', '', 'invalid HTTP form pair');
  add('text=value', 'absent', '', '', 0);
  const prefix = readFileSync(new URL('../runtime/http-form-driver.oox', import.meta.url), 'utf8').split('fn main()')[0];
  const check = `fn check(text: &String, key: &String, value: &String, error: &String, count: Number) -> Bool {
    let parsed = form(text, "application/x-www-form-urlencoded", 8, 1024);
    let field = [parsed one: key];
    let again = [parsed one: key];
    if String.equals(field.error, error) {
        if String.equals(field.value, value) {
            if String.equals(Number.toString(field.count), Number.toString(count)) {
                if String.equals(again.value, field.value) { return true; }
            }
        }
    }
    return false;
}
`;
  const artifacts = [];
  for (let offset = 0; offset < cases.length; offset += 32) {
    const batch = cases.slice(offset, offset + 32);
    const source = Buffer.from(prefix + check + `fn main() {\n${batch.map(c => `    println(check(${[c.text, c.key, c.value, c.error].map(fixtureString).join(', ')}, ${c.count}));`).join('\n')}\n}\n`);
    const input = join(scratch, 'form-corpus.oox');
    writeFileSync(input, source);
    const ir = run(join(image, manifest.commandEntrypoint), ['bytecode', input, '--resource-profile', 'compiler', ...grants]);
    const artifact = join(scratch, 'form.ooxbc');
    writeFileSync(artifact, ir);
    const c = run(join(image, manifest.commandEntrypoint), ['lower', artifact, '--resource-profile', 'compiler']);
    const cPath = join(scratch, 'form.c');
    writeFileSync(cPath, c);
    const expected = Buffer.from('true\n'.repeat(batch.length));
    const program = join(scratch, 'form');
    run('/usr/bin/cc', ['-std=c11', '-O2', cPath, '-o', program], process.env);
    assert.deepEqual(run(program, []), expected);
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', cPath, '-o', `${program}-sanitized`], process.env);
    assert.deepEqual(run(`${program}-sanitized`, [], { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }), expected);
    artifacts.push({ offset, cases: batch.length, corpusSha256: hash(source), irSha256: hash(ir), cSha256: hash(c) });
  }
  const driverSource = readFileSync(new URL('../runtime/http-form-driver.oox', import.meta.url));
  const driverPath = join(scratch, 'profile-driver.oox');
  writeFileSync(driverPath, driverSource);
  const driverBuild = join(scratch, 'profile-build');
  run(join(image, manifest.commandEntrypoint), ['build', driverPath, driverBuild, '--resource-profile', 'compiler', ...grants]);
  const harness = readFileSync(new URL('../harnesses/runtime-http-form.ooxh', import.meta.url), 'utf8');
  const driverExpected = Buffer.from(harness.split('\n').filter(line => line.startsWith('expect-output ')).map(line => JSON.parse(line.slice('expect-output '.length)) + '\n').join(''));
  assert.deepEqual(run(join(driverBuild, 'program'), []), driverExpected);
  console.log(JSON.stringify({ platform: process.platform, architecture: process.arch, cases: cases.length,
    singleOctets: 256, sourceHashes, artifacts,
    nativeProfileHarnessVerified: true, driverSourceSha256: hash(driverSource), harnessSha256: hash(harness),
    repeatedQueriesVerified: true, addressAndUndefinedSanitizersVerified: true, rustLauncherInvoked: false }, null, 2));
} finally { rmSync(scratch, { recursive: true, force: true }); }
