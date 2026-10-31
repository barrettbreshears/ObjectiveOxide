import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';
import { buildCurrentCompiler } from './native-current-compiler.mjs';
import { checkedNativeSmokeResult } from './native-smoke-result.mjs';
import { entryInventoryDigest, verifyEntryResults } from './native-package-entry-results.mjs';
import { classifyEntryAttempt } from './native-package-entry-attempt.mjs';
import { instrumentNativeFrames, readNativeFrameProfile } from './native-frame-profile.mjs';
import { compareSweeps, readSweep } from './native-package-sweep-progress.mjs';

const sweep = process.argv[3] === '--repository-sweep';
const diagnosticEntry = process.argv[3] === '--diagnose-entry' ? process.argv[4] : null;
const baselinePath = sweep && process.argv[4] === '--baseline' ? process.argv[5] : null;
assert.ok(process.argv.length === 3 || (process.argv.length === 4 && sweep) || (process.argv.length === 5 && diagnosticEntry)
  || (process.argv.length === 6 && sweep && baselinePath),
  'usage: native-package-entries-smoke.mjs <trusted-native-image> [--repository-sweep [--baseline <smoke.json>] | --diagnose-entry <entry>]');
const baselineSweep = baselinePath ? readSweep(resolve(baselinePath)) : null;
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-package-entries-'));
const canonical = value => Array.isArray(value) ? value.map(canonical) : value && typeof value === 'object'
  ? Object.fromEntries(Object.keys(value).sort((a,b) => Buffer.compare(Buffer.from(a), Buffer.from(b))).map(key => [key,canonical(value[key])])) : value;
const hash = value => createHash('sha256').update(JSON.stringify(canonical(value))).digest('hex');
let cases = 0, compilerCheckCases = 0, repositoryEntries = 0;
let evidenceBindingCases = 0;
let tokenMergeCases = 0;
let repositorySweep = null;
let nativeFrameProfile = null;
const repositoryCheckedEntries = ['examples/hello.oox','fixtures/compiler-local-shadow.oox','examples/compile-shape.oox'];
function run(command, args, env = {}) {
  const result = spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:2*1024*1024});
  return checkedNativeSmokeResult(command, args, result);
}
try {
  const current = buildCurrentCompiler({ image, manifest, root, scratch, run });
  const paths = ['oox-package-imports.oox','compiler/ooxc.oox',
    ...['native-package-sources','native-package-manifest','source-path','json-syntax-parser','json-string-codec'].map(name => `runtime/${name}.oox`)];
  const artifact = join(scratch,'entries.ooxbc'), c = join(scratch,'entries.c');
  writeFileSync(artifact,run(current.binary,['--resource-profile','compiler','--config','compiler.mode','bytecode',
    '--config','compiler.input','oox-package-entries.oox','--source','oox-package-entries.oox',join(root,'oox-package-entries.oox'),
    ...paths.flatMap(path => ['--source',path,join(root,path)])]));
  assert.ok(readFileSync(artifact,'utf8').startsWith('oox-bytecode 1\n'));
  writeFileSync(c,run(join(image,manifest.commandEntrypoint),['lower',artifact,'--resource-profile','compiler']));
  const checkArtifact = join(scratch,'entry-check.ooxbc'), checkC = join(scratch,'entry-check.c');
  writeFileSync(checkArtifact,run(current.binary,['--resource-profile','compiler','--config','compiler.mode','bytecode',
    '--config','compiler.input','oox-package-entry-check.oox','--source','oox-package-entry-check.oox',join(root,'oox-package-entry-check.oox'),
    '--source','compiler/ooxc.oox',join(root,'compiler/ooxc.oox'),'--source','compiler-message-returns.oox',join(root,'compiler-message-returns.oox')]));
  assert.ok(readFileSync(checkArtifact,'utf8').startsWith('oox-bytecode 1\n'),readFileSync(checkArtifact,'utf8').slice(0,512));
  writeFileSync(checkC,run(join(image,manifest.commandEntrypoint),['lower',checkArtifact,'--resource-profile','compiler']));
  for (const sanitized of [false,true]) {
    const env = sanitized ? {ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'} : {};
    const binary = join(scratch,sanitized?'sanitized':'optimized');
    run(systemCompiler(),['-std=c11',...(sanitized?['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all']:['-O2']),
      ...(process.platform==='linux'?['-B/usr/bin/']:[]),c,'-o',binary,...(process.platform==='linux'?['-lcrypto']:[])]);
    const checkBinary = join(scratch,sanitized?'check-sanitized':'check-optimized');
    run(systemCompiler(),['-std=c11',...(sanitized?['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all']:['-O2']),
      ...(process.platform==='linux'?['-B/usr/bin/']:[]),checkC,'-o',checkBinary,...(process.platform==='linux'?['-lcrypto']:[])]);
    function invokeCheck(entry, order, files, next = null, capture = false, executable = checkBinary) {
      const input = join(scratch,'order'), again = join(scratch,'order-again');
      writeFileSync(input,order); if (next !== null) writeFileSync(again,next);
      const grants = Object.entries(files).flatMap(([logical,bytes], index) => {
        const path = join(scratch,`check-source-${index}`); writeFileSync(path,bytes); return ['--source',logical,path];
      });
      const args = ['--resource-profile','compiler','--config','package.entry',entry,'--source','package.order',input,
        ...(next===null?[]:['--source','package.again',again]),...grants];
      if (capture) {
        const result = spawnSync(executable,args,{cwd:scratch,env,timeout:20000,maxBuffer:2*1024*1024});
        return capture === 'profile' ? result : classifyEntryAttempt(entry,result);
      }
      return run(executable,args,env)
        .toString().trim().split('\n').map(line => JSON.parse(line));
    }
    function checkManifest(body, files) {
      const graph = invoke(body,files)[0]; assert.equal(graph.valid,true,graph.error);
      return Object.entries(graph.inventory.entries).map(([path,entry]) => invokeCheck(path,entry.order,files)[0]);
    }
    for (const count of [0,1,16383,16384,16385,32768,65535,65536,65537]) {
      const order = join(scratch,'merge-count'); writeFileSync(order,String(count));
      const report = JSON.parse(run(checkBinary,['--resource-profile','compiler','--config','package.entry','merge-policy',
        '--source','package.merge-policy',order],env));
      assert.equal(report.kind,'native-entry-token-buffer-policy');
      assert.equal(report.tokenCount,count); assert.equal(report.entryCompilerChecksExecuted,false);
      assert.equal(report.tokens,Array.from({length:count},(_,i)=>`token ${i}`).join('\n')); tokenMergeCases++;
    }
    function invoke(text, files = {}, next = null, operation = 'admit') {
      const input = join(scratch,'manifest'), again = join(scratch,'again');
      writeFileSync(input,text); if (next !== null) writeFileSync(again,next);
      const grants = Object.entries(files).flatMap(([logical,bytes], index) => {
        const path = join(scratch,`source-${index}`); writeFileSync(path,bytes); return ['--source',logical,path];
      });
      return run(binary,['--resource-profile','compiler','--config','package.operation',operation,'--config','package.input','package.input',
        '--source','package.input',input,...(next===null?[]:['--source','package.again',again]),...grants],env)
        .toString().trim().split('\n').map(line => JSON.parse(line));
    }
    function verify(report, plan) {
      assert.equal(report.valid,true,report.error);
      assert.equal(report.inventorySha256,hash(report.inventory));
      assert.equal(report.entryGraphsResolved,plan.graph.entrySources.length>0);
      for (const flag of ['entryCompilerChecksExecuted','entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved']) assert.equal(report[flag],false);
      const inventory = report.inventory;
      assert.match(inventory.importInventorySha256,/^[0-9a-f]{64}$/);
      assert.equal(inventory.entryCount,plan.graph.entrySources.length);
      assert.deepEqual(Object.keys(inventory.entries).sort(),[...plan.graph.entrySources].sort());
      for (const entry of plan.graph.entrySources) {
        const order = [], seen = new Set();
        function visit(path) {
          if (seen.has(path)) return;
          seen.add(path);
          assert.ok(plan.graph.sources.includes(path),'entry graph cannot use linked-only sources');
          for (const dependency of inventory.imports[path].split('\n').filter(Boolean)) visit(dependency);
          order.push(path);
        }
        visit(entry);
        assert.equal(inventory.entries[entry].role,plan.graph.sourceRoles[entry]);
        assert.equal(inventory.entries[entry].order,order.join('\n'));
        assert.equal(inventory.entries[entry].sourceCount,order.length);
      }
    }
    function accepted(text,files) {
      const plan = invoke(text,{},null,'plan')[0]; assert.equal(plan.valid,true);
      const report = invoke(text,files)[0]; verify(report,plan); cases++; return report;
    }
    const text = 'application "a.oox"\nexample "b.oox"\nlibrary "shared.oox"\nlibrary "unused.oox"';
    const files = {'a.oox':'import "shared.oox"; fn main() {}','b.oox':'fn main() {}','shared.oox':'fn helper() {}','unused.oox':'fn other() {}'};
    const first = accepted(text,files);
    assert.equal(first.inventory.entries['a.oox'].order,'shared.oox\na.oox');
    assert.equal(first.inventory.entries['b.oox'].order,'b.oox');
    accepted('name "empty"',{});
    const core = accepted('compiler "compiler/tool.oox"\nlibrary "lib/core.oox"\napplication "app.oox"\nexample "demo.oox"\ntypecheck_set "linked.oox"',
      {'compiler/tool.oox':'fn main() {}','lib/core.oox':'','app.oox':'import "lib/core.oox";','demo.oox':'import "compiler/tool.oox";','linked.oox':'fn main() {}'});
    assert.equal(core.inventory.entryCount,2);
    accepted('application "root.oox"\nlibrary "b.oox"\nlibrary "c.oox"\nlibrary "d.oox"',
      {'root.oox':'import "b.oox"; import "c.oox"; import "b.oox";','b.oox':'import "d.oox";','c.oox':'import "d.oox";','d.oox':''});
    accepted('source "examples/a.oox"\nlibrary "core.oox"',{'examples/a.oox':'import "../core.oox"; fn main() { missing(); }','core.oox':''});
    for (const [body,snapshots,diagnostic] of [
      ['application "a.oox"',{},/not granted/],
      ['application "a.oox"\ntypecheck_set "b.oox"',{'a.oox':'import "b.oox";','b.oox':''},/outside link scope/],
      ['application "a.oox"',{'a.oox':'import "a.oox";'},/import cycle/],
      ['application "a.oox"\nlibrary "bad.oox"',{'a.oox':'','bad.oox':'import "missing.oox";'},/outside link scope/],
    ]) {
      const rejected = invoke(body,snapshots)[0]; assert.equal(rejected.valid,false); assert.match(rejected.error,diagnostic);
      assert.deepEqual(Object.keys(rejected).sort(),['error','formatVersion','kind','valid']); cases++;
    }
    const pair = invoke(text,files,'name "empty"');
    assert.equal(pair[0].inventorySha256,first.inventorySha256); assert.equal(pair[1].valid,true); assert.equal(pair[1].inventory.entryCount,0); cases++;
    const recovered = invoke('application "missing.oox"',files,text);
    assert.equal(recovered[0].valid,false); assert.equal(recovered[1].inventorySha256,first.inventorySha256); cases++;
    function checked(body, snapshots) {
      const graph = invoke(body,snapshots)[0]; assert.equal(graph.valid,true,graph.error);
      const entryChecks = [];
      let first = null;
      for (const [path,entry] of Object.entries(graph.inventory.entries)) {
        const report = invokeCheck(path,entry.order,snapshots)[0];
        assert.equal(report.valid,true,report.error); assert.equal(report.kind,'native-package-entry-check');
        assert.equal(report.inventorySha256,hash(report.inventory));
        assert.equal(report.entryCompilerChecksExecuted,true); assert.equal(report.entryGraphAdmissionVerified,false);
        for (const flag of ['entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved']) assert.equal(report[flag],false);
        assert.equal(report.inventory.entry,path); assert.equal(report.inventory.order,entry.order);
        assert.equal(report.inventory.sourceCount,entry.sourceCount); assert.ok(report.inventory.tokenBytes>0);
        for (const member of entry.order.split('\n')) {
          assert.equal(report.inventory.sourceSha256[member],createHash('sha256').update(snapshots[member]).digest('hex'));
        }
        first ??= report;
        entryChecks.push(report);
      }
      const bound = verifyEntryResults({manifestBytes:Buffer.from(body),
        snapshots:new Map(Object.entries(snapshots).map(([p,b]) => [p,Buffer.from(b)])),
        plan:invoke(body,{},null,'plan')[0],sourceAdmission:invoke(body,snapshots,null,'sources')[0],
        importAdmission:invoke(body,snapshots,null,'imports')[0],graphAdmission:graph,entryChecks});
      assert.equal(bound.completeEntryCoverage,true); assert.equal(bound.authenticatedProvenance,false);
      evidenceBindingCases++;
      compilerCheckCases++; return first;
    }
    const checkText = 'application "a.oox"\nexample "b.oox"\nlibrary "lib.oox"\nlibrary "unused.oox"';
    const checkFiles = {'a.oox':'import "lib.oox"; fn main() { println(helper("a")); }',
      'b.oox':'fn helper() {} fn main() { helper(); }',
      'lib.oox':'fn helper(value: String) -> String { return value; } fn main() { missing(); }',
      'unused.oox':'fn helper() {} fn main() { missing(); }'};
    const checkFirst = checked(checkText,checkFiles);
    for (const type of ['SourceCursor','TokenBuffer','Function','Response','TokenCursor','Request']) {
      checked('application "a.oox"',{'a.oox':`fn identity(value: ${type}) -> ${type} { return value; } fn main() {}`});
      checked('application "a.oox"',{'a.oox':`class Example { msg use value: &${type} {} } fn main() {}`});
      for (const [source,diagnostic] of [
        [`fn consume(value: ${type}) {} fn main() { consume(1); }`,new RegExp(`expects ${type} but got Number`)],
        [`fn consume(value: ${type}Extra) {} fn main() {}`,new RegExp(`unknown type ${type}Extra`)],
      ]) {
        const rejected = invokeCheck('a.oox','a.oox',{'a.oox':source})[0];
        assert.equal(rejected.valid,false); assert.match(rejected.error,diagnostic); compilerCheckCases++;
      }
    }
    checked('application "root.oox"\nlibrary "left.oox"\nlibrary "right.oox"\nlibrary "leaf.oox"',{
      'root.oox':'import "left.oox"; import "right.oox"; import "left.oox"; fn main() { leaf(); }',
      'left.oox':'import "leaf.oox"; fn main() {}','right.oox':'import "leaf.oox"; fn main() {}',
      'leaf.oox':'fn leaf() {} fn main() {}'});
    checked('application "a.oox"',{'a.oox':'fn main() { let value = 1; if true { let value = value; println(value); } println(value); }'});
    for (const source of [
      'fn consume(value: Object) {} fn main() { consume(1); consume("text"); consume(true); }',
      'fn answer() -> Object { return 1; } fn main() {}',
      'fn answer() -> Number { return 1; } fn wrap() -> Object { return answer(); } fn main() {}',
      'class Example { var value: Object; init { self.value = 1; } } fn main() {}',
    ]) checked('application "a.oox"',{'a.oox':source});
    for (const [source,diagnostic] of [
      ['fn broad() -> Object { return 1; } fn wrong() -> String { return broad(); } fn main() {}',/declares String/],
      ['fn broad() -> Object { return 1; } fn consume(value: String) {} fn main() { consume(broad()); }',/expects String but got Object/],
      ['fn missing() -> Object {} fn main() {}',/has no return/],
      ['fn bad(value: ObjectExtra) {} fn main() {}',/unknown type ObjectExtra/],
    ]) {
      const rejected = invokeCheck('a.oox','a.oox',{'a.oox':source})[0];
      assert.equal(rejected.valid,false); assert.match(rejected.error,diagnostic); compilerCheckCases++;
    }
    for (const [body,snapshots,diagnostic] of [
      ['application "a.oox"',{'a.oox':'fn main() { missing(); }'},/unknown linked function missing/],
      ['application "a.oox"',{'a.oox':'fn main() { println(value); let value = 1; }'},/unknown linked local value/],
      ['application "a.oox"',{'a.oox':'fn main() { if true { let value = 1; } println(value); }'},/unknown linked local value/],
      ['application "a.oox"',{'a.oox':'fn main() { value = 1; }'},/assignment to undeclared linked local value/],
      ['application "a.oox"',{'a.oox':'fn main() { if "no" {} }'},/Bool/],
      [checkText,{...checkFiles,'a.oox':'import "lib.oox"; fn main() { helper(1); }'},/argument.*String.*Number/],
      [checkText,{...checkFiles,'lib.oox':'fn helper(value: String) -> String { missing(); return value; } fn main() {}'},/unknown linked function missing/],
      [checkText,{...checkFiles,'a.oox':'import "lib.oox"; fn helper() {} fn main() {}'},/duplicate declaration helper/],
      ['application "a.oox"\nlibrary "lib.oox"',{'a.oox':'import "lib.oox"; fn main() {}','lib.oox':'class Example { msg main { missing(); } } fn main() {}'},/unknown linked function missing/],
      ['application "a.oox"',{'a.oox':'fn main() {} fn main() {}'},/duplicate declaration main/],
      ['application "a.oox"\nlibrary "lib.oox"',{'a.oox':'import "lib.oox";','lib.oox':'fn main() {}'},/missing entry main/],
      ['application "a.oox"',{'a.oox':'class Example { msg main {} }'},/missing entry main/],
    ]) {
      const rejected = checkManifest(body,snapshots)[0];
      assert.equal(rejected.valid,false); assert.equal(rejected.kind,'native-package-entry-check');
      assert.match(rejected.error,diagnostic);
      assert.deepEqual(Object.keys(rejected).sort(),['error','formatVersion','kind','valid']); compilerCheckCases++;
    }
    for (const [entry,order,snapshots,diagnostic] of [
      ['a.oox','a.oox',{},/not granted/],
      ['a.oox','a.oox\na.oox',{'a.oox':'fn main() {}'},/duplicate entry source/],
      ['a.oox','',{},/entry root must end/],
      ['a.oox','a.oox\nb.oox',{'a.oox':'fn main() {}','b.oox':'fn main() {}'},/entry root must end/],
      ['','',{},/missing entry root/],
    ]) {
      const rejected = invokeCheck(entry,order,snapshots)[0]; assert.equal(rejected.valid,false);
      assert.match(rejected.error,diagnostic); assert.deepEqual(Object.keys(rejected).sort(),['error','formatVersion','kind','valid']); compilerCheckCases++;
    }
    const checkedPair = invokeCheck('a.oox','lib.oox\na.oox',checkFiles,'a.oox');
    for (const [target,args] of [
      ['Session.issue','"subject"'], ['Session.subject','"session"'],
      ['Session.csrf','"session"'], ['Session.role','"session"'],
      ['Session.issueRole','"subject", "role"'], ['Session.validateCsrf','"session", "token"'],
      ['Session.hasRole','"session", "role"'], ['Audit.record','"actor", "action", "target"'],
      ['Payment.verifyWebhook','"body", "signature"'], ['Payment.verifyWebhookAt','"body", "signature", 1'],
      ['Payment.checkoutRedirect','"url"'], ['Payment.createCheckout','"order", 1, "success", "cancel"'],
    ]) {
      const rejected = invokeCheck('a.oox','a.oox',{'a.oox':`fn main() { ${target}(${args}); }`})[0];
      assert.equal(rejected.valid,false);
      assert.equal(rejected.error,`unsupported bootstrap bytecode static call emission: ${target}`);
      assert.deepEqual(Object.keys(rejected).sort(),['error','formatVersion','kind','valid']); compilerCheckCases++;
    }
    assert.equal(checkedPair[0].inventorySha256,checkFirst.inventorySha256);
    assert.equal(checkedPair[1].valid,false); compilerCheckCases++;
    const checkRecovery = invokeCheck('a.oox','bad.oox\na.oox',{'a.oox':'fn main() {}','bad.oox':'fn main() { missing(); } fn bad() { missing(); }'},'a.oox');
    assert.equal(checkRecovery[0].valid,false); assert.equal(checkRecovery[1].valid,true); compilerCheckCases++;
    const raw = invokeCheck('a.oox','a.oox',{'a.oox':'import "ungranted.oox"; fn main() {}'})[0];
    assert.equal(raw.valid,true); assert.equal(raw.entryGraphAdmissionVerified,false); compilerCheckCases++;
    const oversized = invokeCheck('a.oox','a.oox',{'a.oox':' '.repeat(4194305)})[0];
    assert.equal(oversized.valid,false); assert.match(oversized.error,/entry source byte budget exceeded/); compilerCheckCases++;
    const body = readFileSync(join(root,'oox.pkg'),'utf8');
    const plan = invoke(body,{},null,'plan')[0]; assert.equal(plan.valid,true);
    const all = [...new Set([...plan.graph.sources,...plan.graph.linkedSources])];
    const snapshots = Object.fromEntries(all.map(path=>[path,readFileSync(join(root,path))]));
    const repository = accepted(body,snapshots); repositoryEntries = repository.inventory.entryCount;
    const repositoryChecks = [];
    for (const path of repositoryCheckedEntries) {
      const entry = repository.inventory.entries[path]; assert.ok(entry);
      const report = invokeCheck(path,entry.order,snapshots)[0];
      assert.equal(report.valid,true,`${path}: ${report.error}`);
      assert.equal(report.inventorySha256,hash(report.inventory));
      assert.equal(report.inventory.order,entry.order); assert.equal(report.inventory.sourceCount,entry.sourceCount);
      for (const member of entry.order.split('\n')) assert.equal(report.inventory.sourceSha256[member],createHash('sha256').update(snapshots[member]).digest('hex'));
      compilerCheckCases++;
      repositoryChecks.push(report);
    }
    const evidence = {manifestBytes:Buffer.from(body),snapshots:new Map(Object.entries(snapshots)),plan,
      sourceAdmission:invoke(body,snapshots,null,'sources')[0],importAdmission:invoke(body,snapshots,null,'imports')[0],
      graphAdmission:repository,entryChecks:repositoryChecks};
    if (diagnosticEntry && !sanitized) {
      assert.ok(Object.hasOwn(repository.inventory.entries, diagnosticEntry), 'diagnostic entry must be a repository entry root');
      const graph = repository.inventory.entries[diagnosticEntry];
      const base = invokeCheck(diagnosticEntry, graph.order, snapshots, null, 'profile');
      assert.ifError(base.error); assert.equal(base.signal, null);
      assert.ok(base.status === 0 || base.status === 1);
      const rawC = readFileSync(checkC, 'utf8'), bytecode = readFileSync(checkArtifact, 'utf8');
      const tracedC = instrumentNativeFrames(rawC);
      const traceSource = join(scratch, 'entry-frame-profile.c'), traceBinary = join(scratch, 'entry-frame-profile');
      writeFileSync(traceSource, tracedC);
      run(systemCompiler(), ['-std=c11', '-O2', ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []),
        traceSource, '-o', traceBinary, ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
      const traced = invokeCheck(diagnosticEntry, graph.order, snapshots, null, 'profile', traceBinary);
      assert.ifError(traced.error); assert.equal(traced.signal, null);
      assert.equal(traced.status, base.status, 'native diagnostic changed exit status');
      assert.ok(traced.stdout.equals(base.stdout), 'native diagnostic changed stdout');
      const baseline = classifyEntryAttempt(diagnosticEntry, base);
      assert.ok(['accepted','compiler-rejected','process-failed'].includes(baseline.status), 'invalid native baseline output');
      if (baseline.status === 'accepted') verifyEntryResults({...evidence, entryChecks:[baseline.report], requireComplete:false});
      const digest = value => createHash('sha256').update(value).digest('hex');
      const failure = traced.status === 1;
      if (failure) assert.ok(traced.stderr.toString().endsWith(base.stderr.toString()), 'native diagnostic changed fatal diagnostic');
      else assert.equal(traced.stderr.length, 0);
      nativeFrameProfile = {diagnosticOnly:true, productionAccepted:false, nativeEntryAccepted:false,
        entry:diagnosticEntry, baselineStatus:baseline.status, baselineDiagnostic:baseline.diagnostic ?? '',
        sourceOrder:graph.order, sourceSha256:Object.fromEntries(graph.order.split('\n').map(path => [path,digest(snapshots[path])])),
        checkerArtifactSha256:digest(bytecode), nativeCSha256:digest(rawC), instrumentedCSha256:digest(tracedC),
        statusAndStdoutPreserved:true, fatalDiagnosticPreserved:true, framesOnlyOnFailure:true,
        profile:failure ? readNativeFrameProfile(tracedC, bytecode, traced.stderr.toString()) : null};
    }
    assert.throws(() => verifyEntryResults(evidence),/coverage incomplete/);
    const partial = verifyEntryResults({...evidence,requireComplete:false});
    assert.equal(partial.checkedEntryCount,3); assert.equal(partial.inventory.pendingEntries.length,repositoryEntries-3);
    assert.equal(partial.entryCompilerChecksExecuted,false); assert.equal(partial.productionAccepted,false); evidenceBindingCases++;
    if (sweep && !sanitized) {
      const attempts = new Map(), accepted = [];
      for (const [entry, graph] of Object.entries(repository.inventory.entries)) {
        const attempt = invokeCheck(entry,graph.order,snapshots,null,true);
        if (attempt.status === 'accepted') {
          try {
            verifyEntryResults({...evidence,entryChecks:[attempt.report],requireComplete:false});
            accepted.push(attempt.report);
          } catch (error) {
            attempt.status = 'evidence-rejected'; attempt.diagnostic = String(error.message).slice(0,2048);
          }
        }
        const {report,...record} = attempt;
        attempts.set(entry,record);
      }
      const bound = verifyEntryResults({...evidence,entryChecks:accepted,requireComplete:false});
      const counts = {};
      for (const attempt of attempts.values()) counts[attempt.status] = (counts[attempt.status] ?? 0) + 1;
      const inventory = {kind:'native-package-entry-sweep-inventory',formatVersion:1,
        entryGraphInventorySha256:repository.inventorySha256,bindingInventorySha256:bound.inventorySha256,
        attemptedEntryCount:attempts.size,attempts:Object.fromEntries(attempts),counts,pendingEntries:bound.inventory.pendingEntries};
      repositorySweep = {inventory,inventorySha256:entryInventoryDigest(inventory),optimizedOnly:true,
        perEntryTimeoutMs:20000,completeEntryCoverage:bound.completeEntryCoverage,
        entryCompilerChecksExecuted:bound.entryCompilerChecksExecuted,entryTypecheckExecuted:false,
        packageTypecheckExecuted:false,defaultRustHostRemoved:false,productionAccepted:false};
    }
  }
  const repositorySweepProgress = baselineSweep ? compareSweeps(baselineSweep, repositorySweep) : null;
  console.log(JSON.stringify({cases,compilerCheckCases,evidenceBindingCases,tokenMergeCases,repositoryEntries,repositoryCheckedEntries,repositorySweep,
    ...(repositorySweepProgress ? {repositorySweepProgress} : {}),
    ...(nativeFrameProfile ? {nativeFrameProfile} : {}),repositoryEntryGraphsResolved:true,normalAndSanitized:true,
    selfBytecodeReproduced:true,fixtureEntryCompilerChecksExecuted:true,repositoryEntryCompilerChecksExecuted:false,entryTypecheckExecuted:false,
    packageTypecheckExecuted:false,defaultRustHostRemoved:false,productionAccepted:false}));
  if (repositorySweepProgress && !repositorySweepProgress.noAcceptanceRegression) process.exitCode = 1;
} finally { rmSync(scratch,{recursive:true,force:true}); }
