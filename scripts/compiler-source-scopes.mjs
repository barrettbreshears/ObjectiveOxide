// Compare entry imports and explicitly linked sets independently, using the
// same source files for each policy. The linked reporter checks admission only.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
import { hashPackageBytes as sha, packageArtifactFromCli } from './native-pipeline-package-artifacts.mjs';
import { parseUniqueJson } from './unique-json.mjs';

const root = fileURLToPath(new URL('..', import.meta.url));
const members = ['main.oox', 'lib.oox'];
const caller = 'fn main() { println(helper()); }';
const helper = 'fn helper() -> Number { return 1; }';
// The rooted compiler matches Rust. The explicit set reporter keeps its linked diagnostic.
const missingHelper = 'unknown function `helper`';
const rootedMissing = { rust: missingHelper, native: missingHelper };
const linkedMissing = { rust: missingHelper, native: 'unknown linked function helper' };
const duplicate = { rust: 'duplicate top-level symbol `main`', native: 'duplicate declaration main' };
const shared = { rust: 'duplicate top-level symbol `shared`', native: 'duplicate declaration shared' };
const fixtures = [
  { id: 'S11', main: 'import "lib.oox"; fn main() {}', lib: 'fn hidden() {}',
    functions: ['hidden', 'main'], output: '' },
  { id: 'S15', main: caller, lib: helper, rootedError: rootedMissing },
  { id: 'S15-imported', main: 'import "lib.oox"; ' + caller, lib: helper,
    functions: ['helper', 'main'], output: '1\n' },
  { id: 'S15-unrelated', main: caller, lib: 'fn other() -> Number { return 1; }',
    rootedError: rootedMissing, linkedError: linkedMissing },
  { id: 'S19', main: 'import "lib.oox"; fn main() {}', lib: 'fn main() {}',
    functions: ['main'], output: '', linkedError: duplicate },
  // An empty output cannot tell us which main ran or whether the entire library was discarded.
  { id: 'S19-distinct', main: 'import "lib.oox"; fn main() { println("root"); println(helper()); }',
    lib: 'fn main() { println("library"); } fn helper() -> String { return "helper"; }',
    functions: ['helper', 'main'], output: 'root\nhelper\n', linkedError: duplicate },
  { id: 'S19-duplicate', main: 'import "lib.oox"; fn shared() {} fn main() {}', lib: 'fn shared() {}',
    rootedError: shared, linkedError: shared },
];

function invoke(cwd, command, args, refusal) {
  const result = spawnSync(command, args, { cwd, env: {}, timeout: 170000, maxBuffer: 8388609 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, refusal ? 1 : 0, [command, ...args].join(' ') + '\n' + result.stderr);
  assert.equal(result.stderr.toString(), refusal ? refusal + '\n' : '');
  if (refusal) assert.equal(result.stdout.length, 0, 'refusal produced output');
  return result;
}

function rooted({ cwd, reference, launcher }, { id, rootedError, output, functions }) {
  // Rust typechecks each entry with both files available, following imports from that entry.
  writeFileSync(join(cwd, 'oox.pkg'), 'application "main.oox"\nlibrary "lib.oox"\n', { flag: 'wx' });
  const checked = invoke(cwd, reference, ['typecheck'], rootedError?.rust);
  const emitted = invoke(cwd, launcher, ['bytecode', 'main.oox'], rootedError && 'compiler-error\n' + rootedError.native);
  if (rootedError) return rootedError;

  assert.ok(checked.stdout.toString().startsWith('typecheck main.oox: type-ok functions=' + functions.length +
    ' classes=0 protocols=0\n'), id + ' reference entry scope');
  const artifact = packageArtifactFromCli(emitted);
  const text = new TextDecoder('utf-8', { fatal: true }).decode(artifact);
  const records = text.split('\n').filter(line => /^(module|entry|fn|import|capability)\b/.test(line));
  assert.deepEqual(records, ['module main.oox', 'import lib.oox', 'entry main', ...functions.map(name => 'fn ' + name)], id);
  if (id === 'S19-distinct') assert.doesNotMatch(text, /^constant string "library"$/m);
  const expected = Buffer.from(output);
  for (const [command, mode] of [[reference, 'run'], [reference, 'vm'], [launcher, 'run']]) {
    assert.deepEqual(invoke(cwd, command, [mode, 'main.oox']).stdout, expected, id + ' ' + command + ' ' + mode);
  }
  return { functions, bytecodeSha256: sha(artifact), outputHex: expected.toString('hex') };
}

// The reporter exits successfully even on refusal. Require the exact failure
// or a checked set with the expected dependency order and a bound inventory.
export function checkLinkedScopeReport(bytes, order, refusal) {
  const report = parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  const header = { kind: 'native-package-linked-admission', formatVersion: 1 };
  if (refusal) {
    assert.deepEqual(report, { ...header, valid: false, error: refusal });
    return { native: report.error };
  }
  const { inventory } = report;
  assert.equal(report.valid, true, report.error);
  assert.match(inventory.importInventorySha256, /^[a-f0-9]{64}$/);
  const { tokenBytes } = inventory.sets['linked/0'];
  assert.ok(Number.isSafeInteger(tokenBytes) && tokenBytes > 0 && tokenBytes <= 4194304);
  assert.deepEqual(inventory, { kind: 'native-package-linked-inventory', formatVersion: 1,
    importInventorySha256: inventory.importInventorySha256, linkedSetCount: 1,
    sets: { 'linked/0': { order: order.join('\n'), sourceCount: order.length, tokenBytes } } });
  assert.deepEqual(report, { ...header, valid: true, error: '', linkedCompilerChecksExecuted: true,
    linkedTypecheckExecuted: false, packageTypecheckExecuted: false, defaultRustHostRemoved: false,
    inventory, inventorySha256: entryInventoryDigest(inventory) });
  return { order, inventorySha256: report.inventorySha256, linkedCompilerChecksExecuted: true, linkedTypecheckExecuted: false };
}

function linked({ cwd, reference, reporter }, paths, order, refusal) {
  // Import resolution happens before the linked checker. It names the file
  // in the reference error and has no set prefix in the native report.
  const rust = refusal?.importer ? refusal.importer + ': ' + refusal.rust : refusal?.rust;
  const native = refusal && (refusal.importer ? refusal.native : 'linked/0: ' + refusal.native);
  const checked = invoke(cwd, reference, ['typecheck-set', ...paths], refusal?.importer ? cwd + '/' + rust : rust);
  if (!refusal) assert.equal(checked.stdout.toString(), 'typecheck set: type-ok functions=2 classes=0 protocols=0\n');
  const manifest = join(cwd, 'linked.pkg');
  writeFileSync(manifest, 'typecheck_set ' + paths.map(path => JSON.stringify(path)).join(' ') + '\n');
  // Even for the one-member control, grant both files. The manifest determines membership.
  const result = invoke(cwd, reporter, ['--resource-profile', 'compiler', '--config', 'package.operation', 'admit',
    '--config', 'package.input', 'package.input', '--source', 'package.input', manifest,
    ...members.flatMap(path => ['--source', path, join(cwd, path)])]);
  return { paths, rust: rust ?? null, ...checkLinkedScopeReport(result.stdout, order, native) };
}

export function runSourceScopeContracts({ scratch, launcher, reference }) {
  const destination = join(scratch, 'linked');
  const build = invoke(root, launcher, ['build', 'oox-package-linked.oox', destination]);
  assert.equal(build.stdout.length, 0);
  const reporter = join(destination, 'program');
  return fixtures.map(fixture => {
    const { id, main, lib, linkedError } = fixture;
    const cwd = join(scratch, id);
    mkdirSync(cwd);
    const inputs = { 'main.oox': main, 'lib.oox': lib };
    for (const [path, source] of Object.entries(inputs)) writeFileSync(join(cwd, path), source, { flag: 'wx' });
    const context = { cwd, reference, launcher, reporter };
    const entry = rooted(context, fixture);
    const reversed = [...members].reverse();
    const explicit = [members, reversed].map(paths =>
      linked(context, paths, id === 'S11' || id === 'S15-imported' ? reversed : paths, linkedError));
    if (id === 'S15') explicit.push(linked(context, ['main.oox'], ['main.oox'], linkedMissing));
    if (id === 'S11') {
      explicit.push(linked(context, ['main.oox'], ['main.oox'], {
        importer: 'main.oox', rust: 'import `lib.oox` is not declared in this package boundary',
        native: 'import outside link scope: lib.oox',
      }));
    }
    return { id, inputsSha256: { 'main.oox': sha(main), 'lib.oox': sha(lib) }, rooted: entry, explicit };
  });
}
