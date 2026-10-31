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
import { checkedNativeSmokeResult } from './native-smoke-result.mjs';

assert.equal(process.argv.length, 3, 'usage: native-package-linked-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-package-linked-'));
const canonical = value => Array.isArray(value) ? value.map(canonical) : value && typeof value === 'object'
  ? Object.fromEntries(Object.keys(value).sort((a,b) => Buffer.compare(Buffer.from(a), Buffer.from(b))).map(key => [key,canonical(value[key])])) : value;
const hash = value => createHash('sha256').update(JSON.stringify(canonical(value))).digest('hex');
let cases = 0;
function run(command, args, env = {}) {
  const result = spawnSync(command, args, {cwd:scratch, env, timeout:170000, maxBuffer:2 * 1024 * 1024});
  return checkedNativeSmokeResult(command, args, result);
}
try {
  const current = buildCurrentCompiler({image, manifest, root, scratch, run});
  const paths = ['oox-package-imports.oox', 'compiler/ooxc.oox', 'compiler-message-returns.oox', ...['native-package-sources', 'native-package-manifest', 'source-path', 'json-syntax-parser', 'json-string-codec'].map(name => `runtime/${name}.oox`)];
  const artifact = join(scratch, 'program.ooxbc'), source = join(scratch, 'program.c');
  writeFileSync(artifact, run(current.binary, ['--config','compiler.mode','bytecode','--config','compiler.input','oox-package-linked.oox',
    '--source','oox-package-linked.oox',join(root,'oox-package-linked.oox'),
    '--resource-profile', 'compiler', ...paths.flatMap(path => ['--source', path, join(root, path)])]));
  writeFileSync(source, run(join(image, manifest.commandEntrypoint), ['lower', artifact, '--resource-profile', 'compiler']));
  const policyArtifact = join(scratch, 'policy.ooxbc'), policySource = join(scratch, 'policy.c');
  writeFileSync(policyArtifact, run(current.binary, ['--config','compiler.mode','bytecode','--config','compiler.input','compiler-linked-policy-driver.oox',
    '--source','compiler-linked-policy-driver.oox',join(root,'compiler-linked-policy-driver.oox'),
    '--resource-profile', 'compiler', '--source', 'compiler/ooxc.oox', join(root, 'compiler/ooxc.oox'), '--source','compiler-message-returns.oox',join(root,'compiler-message-returns.oox')]));
  writeFileSync(policySource, run(join(image, manifest.commandEntrypoint), ['lower', policyArtifact, '--resource-profile', 'compiler']));
  const input = join(scratch, 'manifest'), again = join(scratch, 'again');
  for (const sanitized of [false, true]) {
    const env = sanitized ? {ASAN_OPTIONS:'symbolize=0', UBSAN_OPTIONS:'halt_on_error=1'} : {};
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), source, '-o', binary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    const policyBinary = join(scratch, sanitized ? 'policy-sanitized' : 'policy-optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), policySource, '-o', policyBinary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    assert.equal(run(policyBinary, ['--resource-profile','compiler','--source','policy.input',
      join(root,'compiler-linked-policy-driver.oox')], env).toString(), 'compiler linked semantic policy checks passed\n'); cases++;
    function invoke(text, files = {}, next = null, operation = 'admit') {
      writeFileSync(input, text); if (next !== null) writeFileSync(again, next);
      const grants = Object.entries(files).flatMap(([logical, content], index) => {
        const path = join(scratch, `file-${index}`); writeFileSync(path, content); return ['--source',logical,path];
      });
      return run(binary, ['--resource-profile','compiler','--config','package.operation',operation,
        '--config','package.input','package.input','--source','package.input',input,
        ...(next === null ? [] : ['--source','package.again',again]), ...grants], env)
        .toString().trim().split('\n').map(line => JSON.parse(line));
    }
    function accepted(text, files) {
      const report = invoke(text, files)[0]; assert.equal(report.valid, true, report.error);
      assert.equal(report.inventorySha256, hash(report.inventory));
      assert.equal(report.packageTypecheckExecuted, false); assert.equal(report.defaultRustHostRemoved, false);
      assert.equal(report.linkedTypecheckExecuted, false);
      cases++; return report;
    }
    const text = 'typecheck_set "src/main.oox" "lib/helper.oox"';
    const files = {'src/main.oox':'import "../lib/helper.oox"; fn main() { println(helper("ok")); }',
      'lib/helper.oox':'fn helper(value: String) -> String { return value; }'};
    const first = accepted(text, files); assert.equal(first.linkedCompilerChecksExecuted, true);
    assert.equal(first.inventory.sets['linked/0'].order, 'lib/helper.oox\nsrc/main.oox');
    assert.equal(first.inventory.sets['linked/0'].sourceCount, 2);
    accepted('typecheck_set "caller.oox" "helper.oox"', {'caller.oox':'fn main() { println(helper("ok")); }','helper.oox':files['lib/helper.oox']});
    const empty = accepted('name "empty"', {}); assert.equal(empty.linkedCompilerChecksExecuted, false);
    accepted('typecheck_set "a.oox"\ntypecheck_set "b.oox"', {'a.oox':'fn same() {}','b.oox':'fn same() {}'});
    accepted('typecheck_set "a.oox" "b.oox"', {'a.oox':'protocol Named { msg name -> String; }',
      'b.oox':'class Person: Named { msg name -> String { return "ok"; } }'});
    accepted('typecheck_set "a.oox"', {'a.oox':'fn main() { let value = 1; if true { value = 2; println(value); } println(value); }'});
    accepted('typecheck_set "a.oox"', {'a.oox':'fn main() { let ready = false; while ready { let value = 1; println(value); ready = false; } }'});
    for (const [body, snapshots, diagnostic] of [
      [text, {...files, 'src/main.oox':'import "../lib/helper.oox"; fn main() { println(helper(1)); }'}, /argument.*String.*Number/],
      ['typecheck_set "a.oox" "b.oox"', {'a.oox':'fn same() {}','b.oox':'fn same() {}'}, /duplicate declaration same/],
      ['typecheck_set "a.oox" "b.oox"', {'a.oox':'fn main() {}','b.oox':'fn main() {}'}, /duplicate declaration main/],
      ['typecheck_set "a.oox"', {'a.oox':'fn use(value: Missing) {}'}, /unknown type Missing/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { if "no" {} }'}, /Bool/],
      ['typecheck_set "a.oox" "b.oox"', {'a.oox':'protocol Named { msg name -> String; }','b.oox':'class Person: Named {}'}, /name/],
      ['typecheck_set "a.oox"\ntypecheck_set "b.oox"', {'a.oox':'fn hidden() {}','b.oox':'fn main() { hidden(); }'}, /hidden/],
      ['source "a.oox"\ntypecheck_set "b.oox"', {'a.oox':'fn hidden() {}','b.oox':'fn main() { hidden(); }'}, /hidden/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { missing(); }'}, /missing/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { println(value); let value = 1; }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { let value = value; println(value); }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { if true { let value = 1; } println(value); }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { while false { let value = 1; } println(value); }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { if true { let value = 1; } else { let value = 2; } println(value); }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { if true { let value = 1; } else { println(value); } }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { value = 1; println(value); }'}, /assignment to undeclared linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { if true { let value = 1; } value = 2; }'}, /assignment to undeclared linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { if true { let ready = true; } if ready {} }'}, /unknown linked local ready/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { println(missing); }'}, /unknown linked local missing/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { [missing reset]; }'}, /unknown linked local missing/],
      ['typecheck_set "a.oox"', {'a.oox':'fn main() { println(missing.value); }'}, /unknown linked local missing/],
      ['typecheck_set "a.oox"', {'a.oox':'fn bad() -> Number { return missing; }'}, /unknown linked local missing/],
      ['typecheck_set "a.oox" "b.oox"', {'a.oox':'fn first() { let value = 1; }','b.oox':'fn second() { println(value); }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'class Example { msg first { let value = 1; } msg second { println(value); } }'}, /unknown linked local value/],
      ['typecheck_set "a.oox"', {'a.oox':'fn broken( {}'}, /unbalanced/],
      ['typecheck_set "a.oox"', {'a.oox':'import "a.oox";'}, /cycle/],
      ['typecheck_set "a.oox"', {}, /text snapshot not granted/],
    ]) {
      const report = invoke(body, snapshots)[0]; assert.equal(report.valid, false, `expected rejection: ${diagnostic}`); assert.match(report.error, diagnostic);
      assert.deepEqual(Object.keys(report).sort(), ['error','formatVersion','kind','valid']); cases++;
    }
    const recovered = invoke('typecheck_set "bad.oox"', {...files, 'bad.oox':'fn main() { missing(); }'}, text);
    assert.equal(recovered[0].valid, false); assert.deepEqual(recovered[1], first); cases++;
    const retained = invoke(text, {...files, 'bad.oox':'fn main() { missing(); }'}, 'typecheck_set "bad.oox"');
    assert.deepEqual(retained[0], first); assert.equal(retained[1].valid, false); cases++;
    const body = readFileSync(join(root, 'oox.pkg'), 'utf8');
    const plan = invoke(body, {}, null, 'plan')[0]; assert.equal(plan.valid, true, plan.error);
    const all = [...new Set([...plan.graph.sources, ...plan.graph.linkedSources])];
    const repository = accepted(body, Object.fromEntries(all.map(path => [path, readFileSync(join(root,path))])));
    assert.equal(repository.inventory.linkedSetCount, plan.graph.typecheckSets.length);
    assert.equal(repository.linkedCompilerChecksExecuted, true);
  }
  console.log(JSON.stringify({cases, nativeCompiler:true, stagedCompilation:true, normalAndSanitized:true,
    repositoryImportsValidated:true, repositoryLinkedSetsChecked:true, packageTypecheckExecuted:false,
    linkedTypecheckExecuted:false, semanticParityEstablished:false, defaultRustHostRemoved:false, productionAccepted:false}));
} finally {rmSync(scratch,{recursive:true,force:true});}
