import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
import { hashPackageBytes } from './native-pipeline-package-artifacts.mjs';
import { applicationFixtures, checkApplicationEvidence, checkCompilerProbe,
  verifyApplicationOutput } from './native-application-fixtures.mjs';
import { providerFixtures } from './native-provider-fixtures.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const manifest = read('oox.pkg');
const entries = [...manifest.matchAll(/^(?:application|example) "([^"]+)"$/gm)].map(m => m[1]).sort();

test('each declared application has one worklist row and a distinct task ID', () => {
  const doc = read('docs/native-applications.md');
  const rows = [...doc.matchAll(/^\| (A\d+) \| `([^`]+)` \|/gm)];
  assert.deepEqual(rows.map(m => m[2]), entries);
  assert.equal(new Set(rows.map(m => m[1])).size, rows.length);
  assert.ok(doc.includes(hashPackageBytes(manifest)), 'regenerate the worklist on manifest changes');
});

test('the application audit rejects a partial sweep before loading a local compiler', () => {
  const dir = mkdtempSync(join(tmpdir(), 'oox-partial-sweep-'));
  try {
    const inventory = { attempts: {}, attemptedEntryCount: 0 };
    const receipt = '0'.repeat(64);
    const file = join(dir, 'partial.json');
    writeFileSync(file, JSON.stringify({
      kind: 'native-local-entry-sweep', receiptSha256: receipt,
      inputSha256: { 'oox.pkg': hashPackageBytes(manifest) },
      repositorySweep: { inventory, inventorySha256: entryInventoryDigest(inventory) },
    }));
    const script = fileURLToPath(new URL('./native-application-audit.mjs', import.meta.url));
    const result = spawnSync(process.execPath, [script, '--local-build', dir, receipt, file, dir],
      { encoding: 'utf8' });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /sweep must cover the full application set/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('every package entry has exactly one executable fixture', () => {
  assert.deepEqual([...applicationFixtures.keys(), ...providerFixtures.keys()].sort(), entries);
  for (const verify of [...applicationFixtures.values(), ...providerFixtures.values()]) {
    assert.equal(typeof verify, 'function');
  }
});

test('ordinary fixture checks reject authority drift and every incorrect byte', () => {
  const verify = applicationFixtures.get('examples/hello.oox');
  assert.throws(() => verify({ artifact: Buffer.from('oox-bytecode 1\ncapability filesystem\n') }),
    /unexpected grants/);
  const stdout = Buffer.from('a\n\nb\n');
  const run = { signal: null, status: 0, stdout, stderr: Buffer.alloc(0) };
  const result = verifyApplicationOutput(run, 'a\n\nb\n', 'lines');
  assert.equal(result.outputSha256, hashPackageBytes(stdout));
  for (const mutation of [{ status: 1 }, { signal: 'SIGKILL' }, { stderr: Buffer.from('error') },
    { stdout: Buffer.from('a\nb\n') }, { stdout: Buffer.from('a\n\nb') }]) {
    assert.throws(() => verifyApplicationOutput({ ...run, ...mutation }, stdout, 'lines'));
  }
});

test('full compiler probes separate exact resource refusals from parity', () => {
  const refusal = { status: 1, signal: null, stdout: Buffer.alloc(0),
    stderr: Buffer.from('native-error: instruction budget exceeded\n') };
  const check = r => checkCompilerProbe(r, 'ok\n', 'compiler', 'instruction');
  assert.equal(check(refusal).kind, 'resource-refusal');
  for (const change of [{ signal: 'SIGTERM' }, { status: 0 }, { status: 2 }, { stdout: Buffer.from('ok\n') },
    { stderr: Buffer.from('native-error: buffer entry budget exceeded\n') }, { stderr: Buffer.alloc(0) }]) {
    assert.throws(() => check({ ...refusal, ...change }));
  }
  const ok = { status: 0, signal: null, stdout: Buffer.from('ok\n'), stderr: Buffer.alloc(0) };
  assert.equal(check(ok).kind, 'fixture');
  assert.throws(() => check({ ...ok, stdout: Buffer.from('incorrect\n') }));
});

test('refusals cannot replace positive matches and all three full compiler probes are required', () => {
  const output = { kind: 'fixture', fixtureLabel: 'example', outputSha256: hashPackageBytes('ok\n') };
  const diagnostic = 'native-error: instruction budget exceeded';
  const refusal = { kind: 'resource-refusal', diagnostic, diagnosticSha256: hashPackageBytes(diagnostic + '\n') };
  assert.throws(() => checkApplicationEvidence('examples/hello.oox', refusal, false), /positive fixture/);
  assert.throws(() => checkApplicationEvidence('examples/server.oox', output, true), /provider denial/);
  for (const name of ['child', 'lexer', 'self']) {
    const entry = 'runtime/compiler-' + name + '-driver.oox';
    const compiled = { ...output, moduleSha256: hashPackageBytes('compiler'), cSha256: hashPackageBytes('source'),
      instructionLimit: name === 'lexer' ? 1000000 : 50000000,
      refusedWrongArtifact: true, refusedExhaustedBudget: true };
    const check = (fullCompiler, compiledChild = compiled) =>
      checkApplicationEvidence(entry, { ...output, fullCompiler, compiledChild }, false);
    assert.throws(() => check(undefined), /missing full compiler probe/);
    assert.throws(() => check({ ...output, outputSha256: hashPackageBytes('wrong') }), /output differs/);
    assert.doesNotThrow(() => check(output));
    if (name === 'self') {
      assert.doesNotThrow(() => check(refusal));
    } else {
      assert.throws(() => check(refusal), /must execute/);
    }
    if (name !== 'child') {
      assert.throws(() => check(output, null), /missing compiled child/);
      for (const change of [{ outputSha256: hashPackageBytes('wrong') }, { instructionLimit: 80000000 },
        { refusedWrongArtifact: false }, { refusedExhaustedBudget: false }, { moduleSha256: '' }, { cSha256: '' }]) {
        assert.throws(() => check(output, { ...compiled, ...change }));
      }
    }
  }
});

test('the bounded child programs compute results from their grant contents', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'oox-child-input-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  mkdirSync(join(cwd, 'src'));
  const engine = fileURLToPath(new URL('../bootstrap/engine/target/release/objective-oxide', import.meta.url));
  function run(program, input) {
    const source = read('scripts/fixtures/native-child-' + program + '.oox');
    const mode = program === 'lexer' ? 'lex-value' : 'bytecode-value';
    writeFileSync(join(cwd, 'src/main.oox'), input);
    // The driver normally reads a returned value. Print it for this test.
    writeFileSync(join(cwd, 'probe.oox'), source.replace('fn main()', 'fn emit()')
      + '\nfn main() { Config.set("compiler.input", "src/main.oox"); Config.set("compiler.mode", "'
      + mode + '"); println(emit()); }\n');
    const result = spawnSync(engine, ['run', 'probe.oox'], { cwd, env: {}, timeout: 30000 });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stderr.length, 0);
    return result.stdout.toString();
  }
  writeFileSync(join(cwd, 'src/item.oox'), 'class Banner { msg greeting -> String { return self.text; } } '
    + 'fn message() -> String { let banner = Banner text: "Variable payload"; return [banner greeting]; }');
  assert.equal(run('import', 'import "item.oox"; fn main() { println(message()); }'),
    'oox-bytecode 1\nmodule src/main.oox\nconstant string "Variable payload"\nentry main\nfn main\nload_const 0\ncall println 1\npop\nend\n');
  assert.equal(run('lexer', 'alpha 001 "Hi" '.repeat(11)), 'ident alpha\nnumber 001\nstring Hi\n'.repeat(11));
  assert.equal(run('lexer', 'alpha 5 "a" beta 4 "b" '), 'different record\n');
  const assembled = run('assembler', '"first"\n=x\n"second"\n=x\n$x\n^\n');
  assert.ok(assembled.includes('constant string "first"\nconstant string "second"\n'));
  assert.ok(assembled.endsWith('load_const 0\nstore_local x\nload_const 1\nstore_local x\nload_local x\nreturn_value\nend\n'));
});
