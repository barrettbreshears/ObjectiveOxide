import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';
import { buildCurrentCompiler } from './native-current-compiler.mjs';

assert.ok(process.argv.length === 3 || (process.argv.length === 4 && ['--fixtures-only', '--diagnose-repository'].includes(process.argv[3])),
  'usage: native-package-imports-smoke.mjs <trusted-native-image> [--fixtures-only|--diagnose-repository]');
const fixturesOnly = process.argv[3] === '--fixtures-only';
const diagnoseRepository = process.argv[3] === '--diagnose-repository';
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-package-imports-'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const canonical = value => Array.isArray(value) ? value.map(canonical) : value && typeof value === 'object'
  ? Object.fromEntries(Object.keys(value).sort((a,b) => Buffer.compare(Buffer.from(a), Buffer.from(b))).map(k => [k,canonical(value[k])])) : value;
let cases = 0;
const diagnostics = [];
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 170000, maxBuffer: 2 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString()); return result.stdout;
}
try {
  const current = buildCurrentCompiler({image,manifest,root,scratch,run});
  const paths = ['compiler/ooxc.oox', ...['native-package-sources', 'native-package-manifest', 'source-path', 'json-syntax-parser', 'json-string-codec'].map(name => `runtime/${name}.oox`)];
  const source = join(scratch, 'program.c');
  const artifact = join(scratch, 'program.ooxbc');
  // Match the launcher's staged build contract; combined compile has a separate budget.
  writeFileSync(artifact, run(current.binary, ['--config','compiler.mode','bytecode','--config','compiler.input','oox-package-imports.oox',
    '--source','oox-package-imports.oox',join(root,'oox-package-imports.oox'),
    '--resource-profile', 'compiler', ...paths.flatMap(path => ['--source', path, join(root, path)])]));
  writeFileSync(source, run(join(image, manifest.commandEntrypoint), ['lower', artifact,
    '--resource-profile', 'compiler']));
  const policyArtifact = join(scratch, 'policy.ooxbc'), policySource = join(scratch, 'policy.c');
  writeFileSync(policyArtifact, run(current.binary, ['--config','compiler.mode','bytecode','--config','compiler.input','compiler-import-lexer-driver.oox',
    '--source','compiler-import-lexer-driver.oox',join(root,'compiler-import-lexer-driver.oox'),
    '--resource-profile', 'compiler', '--source', 'compiler/ooxc.oox', join(root, 'compiler/ooxc.oox')]));
  writeFileSync(policySource, run(join(image, manifest.commandEntrypoint), ['lower', policyArtifact,
    '--resource-profile', 'compiler']));
  const input = join(scratch, 'manifest'), again = join(scratch, 'again');
  for (const sanitized of [false, true]) {
    const env = sanitized ? { ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' } : {};
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), source, '-o', binary, ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    const policyBinary = join(scratch, sanitized ? 'policy-sanitized' : 'policy-optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), policySource, '-o', policyBinary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    assert.equal(run(policyBinary, ['--resource-profile', 'compiler', '--source', 'policy.input',
      join(root, 'compiler-import-lexer-driver.oox')], env).toString(),
      'compiler import lexer projection checks passed\n'); cases++;
    function invoke(text, files = {}, next = null, operation = 'admit') {
      const grants = Object.entries(files).flatMap(([logical, bytes], index) => {
        const path = join(scratch, `file-${index}`); writeFileSync(path, bytes); return ['--source', logical, path];
      });
      return invokeGranted(text, grants, next, operation);
    }
    function invokeGranted(text, grants, next = null, operation = 'admit') {
      writeFileSync(input, text); if (next !== null) writeFileSync(again, next);
      return run(binary, ['--resource-profile', 'compiler', '--config', 'package.operation', operation,
        '--config', 'package.input', 'package.input', '--source', 'package.input', input,
        ...(next === null ? [] : ['--source', 'package.again', again]), ...grants], env)
        .toString().trim().split('\n').map(line => JSON.parse(line));
    }
    function accepted(text, files) { return checkAccepted(invoke(text, files)[0]); }
    function checkAccepted(r) {
      assert.equal(r.valid, true, r.error);
      assert.equal(r.inventorySha256, hash(Buffer.from(JSON.stringify(canonical(r.inventory))))); cases++; return r;
    }
    // S11 keeps both siblings on disk and granted while only the manifest changes.
    const entry = join(scratch, 'main.oox'), sibling = join(scratch, 'lib.oox');
    writeFileSync(entry, 'import "lib.oox"; fn main() {}');
    writeFileSync(sibling, 'fn hidden() {}');
    const siblings = ['--source', 'main.oox', entry, '--source', 'lib.oox', sibling];
    const app = 'application "main.oox"';
    const [excluded, included] = invokeGranted(app, siblings, app + '\nlibrary "lib.oox"');
    assert.deepEqual(excluded, { kind: 'native-package-import-admission', formatVersion: 1,
      valid: false, error: 'import outside link scope: lib.oox' }); cases++;
    const allowed = checkAccepted(included).inventory;
    assert.deepEqual(allowed.imports, { 'main.oox': 'lib.oox', 'lib.oox': '' });
    assert.equal(allowed.scopeOrder.package, 'lib.oox\nmain.oox');

    // S22 counts logical source keys across scopes. Normalized spellings share a
    // key, but two distinct grants of the same physical file occupy two slots.
    writeFileSync(entry, 'import "./lib.oox"; import "sub/../lib.oox"; import "lib.oox"; import "alias.oox"; fn main() {}');
    const padding = Array.from({ length: 252 }, (_, i) => `s${i}.oox`);
    const empty = join(scratch, 'empty.oox');
    writeFileSync(empty, '');
    const grants = [...siblings, '--source', 'alias.oox', sibling, ...padding.flatMap(path => ['--source', path, empty])];
    const libraries = ['lib.oox', 'alias.oox', ...padding];
    const full = [app, ...libraries.map(path => `library "${path}"`), 'typecheck_set "main.oox" "lib.oox" "alias.oox"'].join('\n');
    const inventory = checkAccepted(invokeGranted(full, grants)[0]).inventory;
    assert.equal(inventory.imports['main.oox'], 'lib.oox\nalias.oox');
    assert.deepEqual(inventory.scopeRoots.package.split('\n'), ['main.oox', ...libraries]);
    assert.deepEqual(inventory.scopeOrder.package.split('\n'), ['lib.oox', 'alias.oox', 'main.oox', ...padding]);
    assert.equal(inventory.scopeOrder['linked/0'], 'lib.oox\nalias.oox\nmain.oox');
    // The 256th logical source must fail before snapshot lookup. The manifest
    // itself takes the remaining native grant slot.
    const overflow = invokeGranted(full + '\nlibrary "extra.oox"', grants)[0];
    assert.deepEqual(overflow, { kind: 'native-package-import-admission', formatVersion: 1,
      valid: false, error: 'package source count budget exceeded' }); cases++;

    const text = 'application "src/main.oox"\nlibrary "lib/core.oox"\n';
    const files = { 'src/main.oox': 'import "../lib/./core.oox";\nimport "../lib/core.oox";\nfn main() {}', 'lib/core.oox': '// import "ignored.oox";\nfn helper() {}' };
    const first = accepted(text, files);
    assert.equal(first.inventory.imports['src/main.oox'], 'lib/core.oox');
    assert.equal(first.inventory.scopeOrder.package, 'lib/core.oox\nsrc/main.oox');
    const linked = accepted('source "a.oox"\ntypecheck_set "linked/a.oox" "linked/b.oox"',
      { 'a.oox': 'fn main() {}', 'linked/a.oox': 'import "b.oox"; fn one() {}', 'linked/b.oox': 'fn two() {}' });
    assert.equal(linked.inventory.scopeOrder['linked/0'], 'linked/b.oox\nlinked/a.oox');
    accepted('source "a.oox"', { 'a.oox': 'fn main() { println("import is data"); }' });
    accepted('source "a.oox"', { 'a.oox': 'importer importX import_ import123 veryLongIdentifier123; "import data";' });
    const diamond = accepted('source "a.oox"\nsource "b.oox"\nsource "c.oox"\nsource "d.oox"',
      { 'a.oox': 'import "b.oox"; import "c.oox";', 'b.oox': 'import "d.oox";', 'c.oox': 'import "d.oox";', 'd.oox': '' });
    assert.equal(diamond.inventory.scopeOrder.package, 'd.oox\nb.oox\nc.oox\na.oox');
    for (const [body, granted, diagnostic] of [
      ['source "a.oox"', { 'a.oox': 'import "extra.oox";', 'extra.oox': '' }, /outside link scope/],
      ['source "a.oox"\ntypecheck_set "b.oox"', { 'a.oox': 'import "b.oox";', 'b.oox': '' }, /outside link scope/],
      ['source "a.oox"\ntypecheck_set "b.oox"', { 'a.oox': '', 'b.oox': 'import "a.oox";' }, /outside link scope/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox";' }, /import cycle/],
      ['source "a.oox"\nsource "b.oox"', { 'a.oox': 'import "b.oox";', 'b.oox': 'import "a.oox";' }, /import cycle/],
      ['source "a.oox"', { 'a.oox': 'import "../escape.oox";' }, /escapes package root/],
      ['source "a.oox"', { 'a.oox': 'import "/a.oox";' }, /absolute import path/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox/";' }, /must name a source/],
      ['source "a.oox"', { 'a.oox': 'import "x:\\path.oox";' }, /unsafe import path/],
      ['source "a.oox"', { 'a.oox': 'import "bad\\npath.oox";' }, /unsafe import path/],
      ['source "a.oox"', { 'a.oox': 'import a;' }, /requires a string/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox"' }, /requires a semicolon/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox" identifier;' }, /requires a semicolon/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox" 123;' }, /requires a semicolon/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox" true;' }, /requires a semicolon/],
      ['source "a.oox"', { 'a.oox': 'import "a.oox" "extra";' }, /requires a semicolon/],
      ['source "a.oox"', { 'a.oox': 'import 123;' }, /requires a string/],
      ['source "a.oox"', { 'a.oox': 'fn main() { import "a.oox"; }' }, /must be top-level/],
      ['source "a.oox"', { 'a.oox': 'fn main() { println("unterminated); }' }, /unterminated source string/],
      ['source "a.oox"', { 'a.oox': '@' }, /invalid source character/],
      ['source "a.oox"', { 'a.oox': 'fn main() {' }, /unbalanced source delimiters/],
      ['source "a.oox"', { 'a.oox': '([)]' }, /unbalanced source delimiters/],
      ['source "a.oox"', { 'a.oox': '}' }, /unbalanced source delimiters/],
    ]) {
      const r = invoke(body, granted)[0]; assert.equal(r.valid, false); assert.match(r.error, diagnostic);
      assert.deepEqual(Object.keys(r).sort(), ['error','formatVersion','kind','valid']); cases++;
    }
    for (const count of [64, 65]) {
      const nodes = Object.fromEntries(Array.from({length:count}, (_, i) => [`s${i}.oox`, i + 1 < count ? `import "s${i+1}.oox";` : '']));
      const body = Object.keys(nodes).map(path => `source "${path}"`).join('\n');
      const r = invoke(body, nodes)[0]; assert.equal(r.valid, count === 64, r.error);
      if (count === 65) assert.match(r.error, /depth budget exceeded/); cases++;
    }
    const recovery = invoke('source "a.oox"', { ...files, 'a.oox': 'import "a.oox";' }, text);
    assert.equal(recovery[0].valid, false); assert.deepEqual(recovery[1], first); cases++;
    const retained = invoke(text, { ...files, 'a.oox': 'import "a.oox";' }, 'source "a.oox"');
    assert.deepEqual(retained[0], first); assert.equal(retained[1].valid, false); cases++;
    if (!fixturesOnly) {
      const body = readFileSync(join(root, 'oox.pkg'), 'utf8');
      const plan = invoke(body, {}, null, 'plan')[0]; assert.equal(plan.valid, true, plan.error);
      const all = [...new Set([...plan.graph.sources, ...plan.graph.linkedSources])];
      const snapshots = Object.fromEntries(all.map(path => [path, readFileSync(join(root, path))]));
      if (diagnoseRepository) {
        // This is a cost probe, not acceptance: retain the normal smoke's scale gate.
        const probe = paths => {
          try {
            const result = invoke(paths.map(path => `source ${JSON.stringify(path)}`).join('\n'),
              Object.fromEntries(paths.map(path => [path, snapshots[path]])))[0];
            // Prefixes intentionally omit dependencies; scope rejection follows scanning.
            if (!result.valid) assert.match(result.error, /import outside link scope/);
            return true;
          } catch (error) {
            if (!String(error.message).includes('native-error: instruction budget exceeded')) throw error;
            return false;
          }
        };
        let low = 0, high = all.length;
        assert.equal(probe(all), false, 'repository cost failure no longer reproduces; run acceptance');
        while (high - low > 1) {
          const middle = Math.floor((low + high) / 2);
          if (probe(all.slice(0, middle))) low = middle; else high = middle;
        }
        const path = all[high - 1];
        diagnostics.push({ sanitized, scannedPrefixWithinBudget:low, budgetFailedPrefix:high, boundarySource:path,
          boundarySourceBytes:snapshots[path].length, boundarySourceAloneWithinBudget:probe([path]) });
      } else {
        accepted(body, snapshots);
      }
    }
  }
  console.log(JSON.stringify({ cases, normalAndSanitized:true, nativeCompiler:true, stagedCompilation:true, importsValidated:true,
    repositoryImportsValidated:!fixturesOnly && !diagnoseRepository, diagnostics,
    linkedTypecheckExecuted:false, defaultRustHostRemoved:false, productionAccepted:false }));
} finally { rmSync(scratch, {recursive:true,force:true}); }
