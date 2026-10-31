import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {systemCompiler} from './native-system-compiler.mjs';

assert.ok(process.argv.length===5&&process.argv[2]==='--local-build','usage: native-message-returns-smoke.mjs --local-build directory pinned-receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const sources=['compiler/ooxc.oox','compiler-message-returns.oox','oox-package-entry-check.oox','oox-package-linked.oox','oox-package-imports.oox',...['native-package-sources','native-package-manifest','source-path','json-syntax-parser','json-string-codec'].map(n=>'runtime/'+n+'.oox')];
const helpers=['scripts/native-message-returns-smoke.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs','oox.pkg'];
const inputs=new Map([...sources,...helpers].map(p=>[p,readCheckedFile(join(root,p),8388608)]));
const sha=b=>createHash('sha256').update(b).digest('hex');
const scratch=mkdtempSync(join(tmpdir(),'oxide-message-returns-'));
const project=join(scratch,'project'),bin=join(scratch,'bin');
let checks=0;
const profiles=[];
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'proof input changed: '+p);}
function run(command,args,env={}){
 verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:8388608});verify();
 assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;
}
const cases=[
 ['json-has-bool','class C { msg value -> Bool { let object = Json.object(); return [object has: "missing"]; } }',''],
 ['json-has-result','class C { msg value -> String { let object = Json.object(); return [object has: "missing"]; } }','returns Bool but declares String'],
 ['json-has-key-type','class C { msg value -> Bool { let object = Json.object(); return [object has: 1]; } }','argument 1 of Json.has: expects String but got Number'],
 ['json-has-condition','class C { msg value { let object = Json.object(); if [object has: "missing"] {} } }',''],
 ['variable-before-selector','class S { msg take first: Number with other: Number -> Number { return first; } } class C { msg value item: S number: Number -> Number { return [item take: number with: 2]; } }',''],
 ['wrong-variable-before-selector','class S { msg take first: Number with other: Number -> Number { return first; } } class C { msg value item: S number: String -> Number { return [item take: number with: 2]; } }','argument 1 of S.take:with: expects Number but got String'],
 ['local-before-selector','class S { msg take first: Number with other: Number -> Number { return first; } } class C { msg value item: S -> Number { let number = 1; return [item take: number with: 2]; } }',''],
 ['shadow-before-selector','class S { msg take first: Number with other: Number -> Number { return first; } } class C { msg value item: S -> Number { let number = 1; if true { let number = "x"; return [item take: number with: 2]; } return 1; } }','argument 1 of S.take:with: expects Number but got String'],
 ["if-send","class S { msg number -> Number { return 1; } } class C { msg value item: S { if [item number] {} } }","if condition expects Bool but got Number"],
 ["while-send","class S { msg number -> Number { return 1; } } class C { msg value item: S { while [item number] {} } }","while condition expects Bool but got Number"],
 ["if-alias","class S { msg number -> Number { return 1; } } class C { msg value item: S { let ready = [item number]; if ready {} } }","if condition expects Bool but got Number"],
 ["while-alias","class S { msg number -> Number { return 1; } } class C { msg value item: S { let ready = [item number]; while ready {} } }","while condition expects Bool but got Number"],
 ["if-unit","class S { msg noop {} } class C { msg value item: S { if [item noop] {} } }","if condition expects Bool but got Unit"],
 ["if-valid","class S { msg flag -> Bool { return false; } } class C { msg value item: S { if [item flag] {} } }",""],
 ["while-valid","class S { msg flag -> Bool { return false; } } class C { msg value item: S { while [item flag] {} } }",""],
 ["if-shadow","class S { msg number -> Number { return 1; } } class C { msg value item: S { let ready = true; if true { let ready = [item number]; if ready {} } } }","if condition expects Bool but got Number"],
 ["if-restored","class S { msg number -> Number { return 1; } } class C { msg value item: S { let ready = true; if true { let ready = [item number]; println(ready); } if ready {} } }",""],
 ["while-shadow","class S { msg number -> Number { return 1; } } class C { msg value item: S { let ready = true; if true { let ready = [item number]; while ready {} } } }","while condition expects Bool but got Number"],
 ["while-restored","class S { msg number -> Number { return 1; } } class C { msg value item: S { let ready = false; while false { let ready = [item number]; println(ready); } while ready {} } }",""],
 ["nested-condition","class S { msg next -> S { return S; } msg number -> Number { return 1; } } class C { msg value item: S { if [[item next] number] {} } }","if condition expects Bool but got Number"],
 ["protocol-condition","protocol P { msg flag -> Number; } class S: P { msg flag -> Number { return 1; } } class C { msg value item: P { if [item flag] {} } }","if condition expects Bool but got Number"],
 ["argument-in-call","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: Number.add([item take: \"x\"], 1)]; } }","argument 1 of S.take: expects Number but got String"],
 ["valid-argument-in-call","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: Number.add([item take: 1], 2)]; } }",""],
 ["argument-literal","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: \"x\"]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-valid","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: 1]; } }",""],
 ["argument-unused","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S { [item take: \"x\"]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-alias","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { let text = \"x\"; return [item take: text]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-call","class S { msg take value: Number -> Number { return value; } } fn text() -> String { return \"x\"; } class C { msg value item: S -> Number { return [item take: text()]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-shadow","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { let n = 1; if true { let n = \"x\"; return [item take: n]; } return 1; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-restored","class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { let n = 1; if true { let n = \"x\"; println(n); } return [item take: n]; } }",""],
 ["argument-position","class S { msg take first: Number with other: String -> Number { return first; } } class C { msg value item: S -> Number { return [item take: 1 with: 2]; } }","argument 2 of S.take:with: expects String but got Number"],
 ["argument-selector","class S { msg take first: Number with other: String -> Number { return first; } } class C { msg value item: S -> Number { return [item take: 1 with: \"x\"]; } }",""],
 ["argument-nested","class S { msg take value: Number -> Number { return value; } } class T { msg text -> String { return \"x\"; } } class C { msg value item: S other: T -> Number { return [item take: [other text]]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-borrow","class S { msg take value: &Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: \"x\"]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-borrow-valid","class S { msg take value: &Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: 1]; } }",""],
 ["argument-object","class S { msg take value: Object {} } class C { msg value item: S { [item take: 1]; } }",""],
 ["argument-receiver","class A { msg take value: String -> String { return value; } } class S { msg take value: Number -> Number { return value; } } class C { msg value item: S -> Number { return [item take: \"x\"]; } }","argument 1 of S.take: expects Number but got String"],
 ["argument-protocol","protocol P { msg take value: Number -> Number; } class S: P { msg take value: Number -> Number { return value; } } class C { msg value item: P -> Number { return [item take: \"x\"]; } }","argument 1 of P.take: expects Number but got String"],
 ["argument-field","class S { msg take value: Number -> Number { return value; } } class Holder { var item: S; } class C { msg value holder: Holder -> Number { return [holder.item take: \"x\"]; } }","argument 1 of S.take: expects Number but got String"],
 ["send-return","class S { msg number -> Number { return 1; } } class C { msg value item: S -> String { return [item number]; } }","returns Number but declares String"],
 ["valid-send","class S { msg number -> Number { return 1; } } class C { msg value item: S -> Number { return [item number]; } }",""],
 ["send-alias","class S { msg number -> Number { return 1; } } class C { msg value item: S -> String { let result = [item number]; return result; } }","returns Number but declares String"],
 ["send-assignment","class S { msg number -> Number { return 1; } } class C { msg value item: S { let result = \"\"; result = [item number]; } }","assignment to result expects String but got Number"],
 ["self-send","class C { msg number -> Number { return 1; } msg value -> String { return [self number]; } }","returns Number but declares String"],
 ["unit-send","class S { msg noop {} } class C { msg value item: S -> Number { return [item noop]; } }","returns Unit but declares Number"],
 ["unit-assignment","class S { msg noop {} } class C { msg value item: S { let result = 1; result = [item noop]; } }","assignment to result expects Number but got Unit"],
 ["selector-send","class S { msg number item: Number with other: Number -> Number { return item; } } class C { msg value item: S -> String { return [item number: 1 with: 2]; } }","returns Number but declares String"],
 ["nested-arguments","class S { msg number item: Number with other: Number -> Number { return item; } } class C { msg value item: S -> String { return [item number: Number.add(1, 2) with: [item number: 3 with: 4]]; } }","returns Number but declares String"],
 ["nested-receiver","class S { msg next -> S { return S; } msg number -> Number { return 1; } } class C { msg value item: S -> String { return [[item next] number]; } }","returns Number but declares String"],
 ["field-receiver","class S { msg number -> Number { return 1; } } class Holder { var item: S; } class C { msg value holder: Holder -> String { return [holder.item number]; } }","returns Number but declares String"],
 ["receiver-collision","class A { msg get -> String { return \"a\"; } } class B { msg get -> Number { return 1; } } class C { msg value item: B -> String { return [item get]; } }","returns Number but declares String"],
 ["selector-collision","class S { msg get -> String { return \"a\"; } msg get item: Number -> Number { return item; } } class C { msg value item: S -> String { return [item get: 1]; } }","returns Number but declares String"],
 ["protocol-send","protocol P { msg get -> Number; } class S: P { msg get -> Number { return 1; } } class C { msg value item: P -> String { return [item get]; } }","returns Number but declares String"],
 ["missing-receiver-message","class A { msg get -> Number { return 1; } } class B { msg other {} } class C { msg value item: B -> Number { return [item get]; } }","cannot resolve message B.get"],
 ["constructed-receiver","class S { msg number -> Number { return 1; } } class C { msg value -> String { let item = S; return [item number]; } }","returns Number but declares String"],
 ['assignment-local','class C { msg value { let item = 1; item = "x"; } }','assignment to item expects Number but got String'],
 ['valid-assignment','class C { msg value { let item = 1; item = 2; } }',''],
 ['assignment-implicit','class C { msg value: Number { value = "x"; } }','assignment to value expects Number but got String'],
 ['assignment-parameter','class C { msg value item: Number { item = "x"; } }','assignment to item expects Number but got String'],
 ['assignment-call','fn text() -> String { return "x"; } class C { msg value { let item = 1; item = text(); } }','assignment to item expects Number but got String'],
 ['assignment-alias','class C { msg value { let item = 1; let text = "x"; item = text; } }','assignment to item expects Number but got String'],
 ['assignment-shadow','class C { msg value { let item = 1; if true { let item = "x"; item = 2; } } }','assignment to item expects String but got Number'],
 ['valid-shadow-assignment','class C { msg value { let item = 1; if true { let item = "x"; item = "y"; } item = 2; } }',''],
 ['assignment-restoration','class C { msg value { let item = 1; if true { let item = "x"; println(item); } item = "y"; } }','assignment to item expects Number but got String'],
 ['assignment-object','class C { msg value item: Object { item = 1; } }',''],
 ['assignment-field','class Box { var n: Number; } class C { msg value item: Box { item.n = "x"; } }','assignment to item.n expects Number but got String'],
 ['valid-field-assignment','class Box { var n: Number; } class C { msg value item: Box { item.n = 1; } }',''],
 ['assignment-field-alias','class Box { var n: Number; } class C { msg value item: Box { let alias = item; alias.n = "x"; } }','assignment to alias.n expects Number but got String'],
 ['assignment-self-alias','class C { var n: Number; msg value { let text = "x"; self.n = text; } }','assignment to self.n expects Number but got String'],
 ['assignment-self-call','class C { var n: Number; msg value { self.n = String.concat("x", ""); } }','assignment to self.n expects Number but got String'],
 ['valid-self-assignment','class C { var n: Number; msg value { let item = 1; self.n = item; } }',''],
 ['assignment-nested-field','class Inner { var n: Number; } class Box { var inner: Inner; } class C { msg value item: Box { item.inner.n = "x"; } }','assignment to item.inner.n expects Number but got String'],
 ['valid-nested-field','class Inner { var n: Number; } class Box { var inner: Inner; } class C { msg value item: Box { item.inner.n = 1; } }',''],
 ['assignment-class','class A {} class B {} class C { msg value { let item = A; item = B; } }','assignment to item expects A but got B'],
 ['implicit','class C { msg value: Number -> String { return value; } }','Number but declares String'],
 ['valid-implicit','class C { msg value: Number -> Number { return value; } }',''],
 ['borrowed-implicit','class C { msg value: &Number -> String { return value; } }','Number but declares String'],
 ['borrowed-parameter','class C { msg value item: &Number -> String { return item; } }','Number but declares String'],
 ['multiple-parameters','class C { msg value: Number with text: String -> String { return value; } }','Number but declares String'],
 ['valid-second-parameter','class C { msg value: Number with text: String -> String { return text; } }',''],
 ['invalid-second-parameter','class C { msg value: Number with text: String -> Number { return text; } }','String but declares Number'],
 ['loop-restoration','class C { msg value -> Number { let item = 1; while false { let item = "x"; println(item); } return item; } }',''],
 ['loop-shadow','class C { msg value -> Number { while false { let item = "x"; return item; } return 1; } }','String but declares Number'],
 ['implicit-alias','class C { msg value: Number -> String { let alias = value; return alias; } }','Number but declares String'],
 ['branch-shadow','class C { msg value -> Number { let item = 1; if true { let item = "x"; return item; } return item; } }','String but declares Number'],
 ['valid-restoration','class C { msg value -> Number { let item = 1; if true { let item = "x"; println(item); } return item; } }',''],
 ['invalid-restoration','class C { msg value -> Number { let item = "x"; if true { let item = 1; return item; } return item; } }','String but declares Number'],
 ['sibling-scopes','class C { msg value -> Number { let item = 1; if true { let item = "x"; println(item); } if true { return item; } return item; } }',''],
 ['same-scope-shadow','class C { msg value -> Number { let item = 1; let item = "x"; return item; } }','String but declares Number'],
 ['outer-initializer','class C { msg value -> Number { let item = 1; if true { let item = item; return item; } return 1; } }',''],
 ['field','class Box { var n: Number; } class C { msg value item: Box -> String { return item.n; } }','Number but declares String'],
 ['self-field','class C { var n: String; msg value -> Number { return self.n; } }','String but declares Number'],
 ['parameter-restoration','class C { msg value item: Number -> Number { if true { let item = "x"; println(item); } return item; } }',''],
 ['call-initializer','fn text() -> String { return "x"; } class C { msg value -> Number { let alias = text(); return alias; } }','String but declares Number'],
 ['literal','class C { msg value -> String { return 1; } }','Number but declares String'],
 ['local','class C { msg value -> String { let result = 1; return result; } }','Number but declares String'],
 ['call','fn number() -> Number { return 1; } class C { msg value -> String { return number(); } }','Number but declares String'],
 ['cross-file','class C { msg value -> String { return number(); } }','Number but declares String','fn number() -> Number { return 1; }'],
 ['valid-cross-file','class C { msg value -> Number { return number(); } }','','fn number() -> Number { return 1; }'],
 ['parameter','class C { msg value item: Number -> String { return item; } }','Number but declares String'],
 ['branch','class C { msg value -> Number { if true { return "no"; } return 1; } }','String but declares Number'],
 ['unit','class C { msg value { return 1; } }','Number but declares Unit'],
 ['empty','class C { msg value -> String { return; } }','Unit but declares String'],
 ['protocol','protocol P { msg value -> String; } class C: P { msg value -> String { return 1; } }','Number but declares String'],
 ['function-boundary','fn unused() {} class C { msg value -> String { return 1; } }','Number but declares String'],
 ['valid-parameter','class C { msg value item: Number -> Number { return item; } }',''],
 ['valid-protocol','protocol P { msg value -> String; } class C: P { msg value -> String { return "ok"; } }',''],
 ['valid-unit','class C { msg value { return; } }',''],
];
try{
 mkdirSync(project,{mode:0o700});mkdirSync(bin,{mode:0o700});
 for(const p of sources){mkdirSync(dirname(join(project,p)),{recursive:true,mode:0o700});writeFileSync(join(project,p),inputs.get(p),{mode:0o600});}
 for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
 writeFileSync(join(bin,'oox'),inputs.get('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 writeFileSync(join(project,'recovery.oox'),'import "compiler-message-returns.oox"; fn main() { let compiler = OxCompiler target: "oox-ir"; let checker = NativeMessageReturnCheck; let bad = [compiler lex: "class C { msg value -> String { return 1; } }"]; let initial = [compiler checkLinkedTokens: bad]; if String.isEmpty(initial) {} else { Runtime.fail(initial); } let rejected = [checker check: bad compiler: compiler]; if String.contains(rejected, "message C.value returns Number but declares String") {} else { Runtime.fail("missing message rejection"); } let good = [compiler lex: "class C { msg value -> String { return \\"ok\\"; } }"]; let admitted = [compiler checkLinkedTokens: good]; if String.isEmpty(admitted) {} else { Runtime.fail(admitted); } let accepted = [checker check: good compiler: compiler]; if String.isEmpty(accepted) {} else { Runtime.fail(accepted); } if compiler.validationNullaryReturns { Runtime.fail("inference mode leaked"); } if String.isEmpty(compiler.validationLocalScope) {} else { Runtime.fail("scope leaked"); } println("native message checker recovery passed"); }');
 const units=new Map();
 for(const [name,entry]of [['entry','oox-package-entry-check.oox'],['linked','oox-package-linked.oox'],['recovery','recovery.oox']]){
  const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',join(project,entry)]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));const path=join(scratch,name+'.c');writeFileSync(path,c);units.set(name,path);
 }
 const source=join(scratch,'case.oox'),helper=join(scratch,'helper.oox'),order=join(scratch,'order'),manifest=join(scratch,'manifest');
 for(const sanitized of [false,true]){
  const env=sanitized?{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}:{};
  const before=checks;
  for(const[name,c]of units){
   const binary=join(scratch,name+'-'+sanitized);
   run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),c,'-o',binary,...(process.platform==='linux'?['-lcrypto']:[])]);
   if(name==='recovery'){
    assert.equal(run(binary,['--resource-profile','compiler','--source','policy.input',join(project,'recovery.oox')],env).toString(),'native message checker recovery passed\n');checks++;continue;
   }
   for(const[label,body,error,dependency]of cases){
    writeFileSync(source,body+' fn main() {}');
    writeFileSync(order,dependency?'helper.oox\ncase.oox':'case.oox');writeFileSync(manifest,dependency?'typecheck_set "case.oox" "helper.oox"\n':'typecheck_set "case.oox"\n');
    if(dependency)writeFileSync(helper,dependency);
    const args=['--resource-profile','compiler','--source','case.oox',source,...(dependency?['--source','helper.oox',helper]:[]),...(name==='entry'?['--config','package.entry','case.oox','--source','package.order',order]:['--config','package.operation','admit','--config','package.input','package.manifest','--source','package.manifest',manifest])];
    const report=JSON.parse(run(binary,args,env));assert.equal(report.kind,name==='entry'?'native-package-entry-check':'native-package-linked-admission');assert.equal(report.formatVersion,1);assert.equal(report.valid,!error,name+' '+label+': '+report.error);
    if(error){assert.ok(report.error.includes('message C.value '));assert.ok(report.error.includes(error));}
    else{assert.equal(report.packageTypecheckExecuted,false);assert.equal(report.defaultRustHostRemoved,false);assert.equal(name==='entry'?report.entryTypecheckExecuted:report.linkedTypecheckExecuted,false);}
    checks++;
   }
  }
  profiles.push({sanitized,checks:checks-before});
 }
 verify();loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
 console.log(JSON.stringify({kind:'native-message-return-smoke',formatVersion:1,checks,profiles,entryAndLinkedToolsExecuted:true,checkerReuseAfterRejection:true,receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),fullTypecheckAccepted:false,productionAccepted:false,imageExported:false,installed:false,deployed:false,liveProviderCalls:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
