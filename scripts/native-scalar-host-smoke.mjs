import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join,dirname,posix} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {systemCompiler} from './native-system-compiler.mjs';

assert.ok(process.argv.length===5&&process.argv[2]==='--local-build','usage: native-scalar-host-smoke.mjs --local-build directory receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url)),saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const inputs=new Map(),hash=b=>createHash('sha256').update(b).digest('hex');
function capture(p){if(!inputs.has(p))inputs.set(p,readCheckedFile(join(root,p),8388608));return inputs.get(p);}
function snapshot(p){assert.ok(!posix.isAbsolute(p)&&!p.startsWith('../')&&!p.includes('\\')&&!p.includes('\0'));if(inputs.has(p))return;for(const m of capture(p).toString().matchAll(/^import "([^"\r\n]+)";\s*$/gm))snapshot(posix.normalize(posix.join(posix.dirname(p),m[1])));}
snapshot('runtime/scalar-configured-vm.oox');snapshot('runtime/scalar-system-host.oox');
snapshot('runtime/auth-envelope.oox');
for(const p of ['scripts/native-scalar-host-smoke.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs'])capture(p);
const children=new Map([['plain','fn main() { println("host-ok"); }\n'],['clock','fn main() { println(Clock.now()); }\n'],['identifier','fn main() { println(Id.new()); }\n'],['both','fn main() { println(Clock.now()); println(Id.new()); }\n']]);
children.set('cursor','fn main() { let cursor = TokenCursor.new("a\\n\\nstop\\nb"); println([cursor takeUntil: "stop"]); println([cursor position]); println([cursor peek]); [cursor next]; println([cursor takeUntil: ""]); println([cursor position]); }\n');
children.set('prefix','fn main() { let cursor = TokenCursor.new("semicolon\\ndot\\nident target\\nlparen"); println([cursor previous]); println([cursor advanceUntil: "fn\\nif" prefix: "ident "]); println([cursor previous]); println([cursor peek]); [cursor next]; println([cursor previous]); println([cursor advanceUntil: "" prefix: "absent"]); println([cursor previous]); }\n');
children.set('binary',`fn main() {
 let bytes = Bytes.concat(Bytes.fromByte(0), Bytes.fromByte(255));
 let key = Bytes.fromUtf8("0123456789abcdef0123456789abcdef");
 let tag = Bytes.hmacSha256(key, bytes);
 println(bytes); println(Bytes.length(bytes)); println(Bytes.sha256(bytes));
 println(Bytes.length(tag)); println(Bytes.verifyHmacSha256(key, bytes, tag));
}\n`);
children.set('parse-or','fn main() { let fallback = Number.subtract(0, 73); println(Number.parseOr("+42", fallback)); println(Number.parseOr("9223372036854775808", fallback)); println(Number.parseOr("-9223372036854775808", 0)); println(Number.parseOr(" 1", fallback)); }\n');
children.set('results','fn good() -> Result<String, String> { return Result.ok("ready"); } fn bad() -> Result<String, String> { return Result.err("missing"); } fn forward() -> Result<String, String> { let value = try bad(); return Result.ok(value); } fn main() { let ok = good(); println([ok isOk]); println([ok valueOr: "fallback"]); let error = forward(); println([error isErr]); println([error errorOr: "fallback"]); }\n');
children.set('functions','fn join(left: &String, right: &String) -> String { return String.concat(left, right); } fn main() { let callback = join; println(callback); println([callback signature]); println([callback invokeBorrowed: "left-" with: "right"]); }\n');
children.set('envelope',`import "auth-envelope.oox";
fn main() {
 let envelope = AuthEnvelope limit: 4096;
 let key = Bytes.fromUtf8("0123456789abcdef0123456789abcdef");
 let payload = Bytes.concat(Bytes.fromByte(0), Bytes.fromByte(255));
 let token = [envelope sign: payload key: key];
 println([envelope verify: token key: key]); println(Bytes.sha256([envelope payload]));
 println([envelope verify: String.concat(token, "x") key: key]);
}\n`);
children.set('byte-files','fn main() { println(File.existsBytes("payload.bin")); println(File.exists("payload.bin")); println(File.existsBytes("asset")); println(Bytes.sha256(File.readBytes("payload.bin"))); println(Bytes.sha256(File.readBytes("note.txt"))); }\n');
children.set('byte-file-text','fn main() { println(File.read("payload.bin")); }\n');
children.set('byte-file-missing','fn main() { println(File.readBytes("asset")); }\n');
children.set('forwarded','fn main() { println(Config.has("public")); println(Secret.bound("credential")); }\n');
children.set('forwarded-values','fn main() { println(Config.get("public")); println(Secret.require("credential")); }\n');
const byteFileHost=`import "scalar-vm.oox";
fn main() {
 let vm = ScalarVm limit: 10000;
 let diagnostic = [vm sourceBytes: "payload.bin" content: File.readBytes("asset")];
 if String.isEmpty(diagnostic) {} else { Runtime.fail(diagnostic); }
 diagnostic = [vm source: "note.txt" content: String.concat("雪", String.fromCodepoint(0))];
 if String.isEmpty(diagnostic) {} else { Runtime.fail(diagnostic); }
 println([vm execute: File.read(Config.get("scalar.input"))]);
}\n`;
const scratch=mkdtempSync(join(tmpdir(),'oxide-native-scalar-host-'));
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'input changed: '+p);loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});}
function invoke(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:8388608});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(command,args,env={}){const r=invoke(command,args,env);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
const profiles=[],modules=new Map(),bytecodeSha256={};
try{
 const project=join(scratch,'project'),bin=join(scratch,'bin');mkdirSync(project,{mode:0o700});mkdirSync(bin,{mode:0o700});
 for(const[p,b]of inputs)if(p.endsWith('.oox')){const target=join(project,p);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,b,{mode:0o600});}
 for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
 writeFileSync(join(bin,'oox'),capture('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 const secretFixture=join(scratch,'fixture.secret');writeFileSync(secretFixture,'local-fixture-only',{mode:0o600});
 for(const[name,source]of children){const entry=join(project,'runtime','host-child-'+name+'.oox');writeFileSync(entry,source,{mode:0o600});const bytes=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'bytecode',entry]);assert.ok(bytes.toString().startsWith('oox-bytecode 1\n'));const path=join(scratch,name+'.ooxbc');writeFileSync(path,bytes,{mode:0o600});modules.set(name,path);bytecodeSha256[name]=hash(bytes);}
 for(const entry of ['runtime/scalar-configured-vm.oox','runtime/scalar-system-host.oox']){
  const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',join(project,entry)]),source=join(scratch,'host.c');writeFileSync(source,c);
  for(const sanitized of [false,true]){
   const executable=join(scratch,'host');run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',executable,...(process.platform==='linux'&&c.includes('#define OOX_LINK_CRYPTO 1\n')?['-lcrypto']:[])]);
   const system=entry.endsWith('scalar-system-host.oox');let checks=0,refusals=0;
   const env={ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1','scalar.clock':'system','scalar.random':'system','scalar.max_instruction_steps':'0'};
   function args(module,settings={},os=system?['none','none']:null,input='module'){
    const values=input===null?['--config','host.test','true']:['--config','scalar.input',input];
    values.push('--source','module',modules.get(module),'--secret','credential',secretFixture);for(const[k,v]of Object.entries(settings))values.push('--config',k,v);if(os)values.push('--time-random',...os);return values;
   }
   function result(module,settings={},os=system?['none','none']:null,input='module'){
    const output=run(executable,args(module,settings,os,input),env);assert.ok(output.length&&output.at(-1)===10);checks++;return output.subarray(0,-1).toString();
   }
   function refused(module,settings,os,input,diagnostic){const r=invoke(executable,args(module,settings,os,input),env);assert.equal(r.status,1);assert.equal(r.stdout.length,0);assert.ok(r.stderr.toString().includes(diagnostic),r.stderr.toString());refusals++;}
   assert.equal(result('plain'),'host-ok\n');
   assert.equal(result('forwarded',{'public':'visible'}),'false\nfalse\n');
   assert.equal(result('forwarded-values',{'public':'visible','scalar.settings':'public','scalar.secrets':'credential'}),'visible\nlocal-fixture-only\n');
   assert.equal(result('plain',{'scalar.settings':'credential'}),'runtime-error\nprivate binding cannot be forwarded as public configuration');
   assert.equal(result('plain',{'scalar.secrets':'missing'}),'runtime-error\nscalar secret grant is unavailable');
   assert.equal(result('plain',{'scalar.settings':'public\npublic'}),'runtime-error\nduplicate scalar forwarding name');
   assert.equal(result('cursor'),'a\n\n2\nstop\nb\n4\n');
   assert.equal(result('prefix'),'\n2\ndot\nident target\nident target\n1\nlparen\n');
   assert.equal(result('binary'),'<Bytes 2>\n2\n'+hash(Buffer.from([0,255]))+'\n32\ntrue\n');
   assert.equal(result('parse-or'),'42\n-73\n-9223372036854775808\n-73\n');
   assert.equal(result('results'),'true\nready\ntrue\nmissing\n');
   assert.equal(result('results',{'scalar.max_stack_characters':'64'}),'runtime-error\nscalar stack character budget exceeded');
   assert.equal(result('functions'),'<Function join>\n{"parameters":"&String\\n&String","result":"String"}\nleft-right\n');
   assert.equal(result('envelope',{'scalar.max_instruction_steps':'100000'}),'true\n'+hash(Buffer.from([0,255]))+'\nfalse\n');
   assert.equal(result('plain',{'scalar.max_instruction_steps':'invalid'}),'host-ok\n');
   for(const[key,diagnostic]of [['scalar.max_instruction_steps','scalar instruction limit must be positive'],['scalar.max_stack_values','scalar stack value limit must be positive'],['scalar.max_output_characters','scalar output character limit must be positive'],['scalar.max_json_depth','scalar JSON depth limit must be positive']])assert.equal(result('plain',{[key]:'0'}),'runtime-error\n'+diagnostic);
   assert.equal(result('plain',{},system?['none','none']:null,null),'runtime-error\nscalar.input is required');
   assert.equal(result('plain',{},system?['none','none']:null,''),'runtime-error\nscalar.input is required');
   refused('plain',{},system?['none','none']:null,'other','source');
   if(!system){
    refused('plain',{},['none','none'],'module','time_random capability not declared');
   }else{
    assert.equal(result('clock',{},['system','system']),'runtime-error\nclock provider not granted');
    assert.equal(result('identifier',{},['system','system']),'runtime-error\nrandom provider not granted');
    for(const[key,value]of [['scalar.clock','SYSTEM'],['scalar.clock',' system'],['scalar.random','invalid']])assert.equal(result('plain',{[key]:value}),'runtime-error\ninvalid '+key+' grant');
    let before=Date.now(),text=result('clock',{'scalar.clock':'system'},['system','none']),after=Date.now();assert.ok(Number(text.trim())>=before&&Number(text.trim())<=after);
    assert.match(result('identifier',{'scalar.random':'system'},['none','system']).trim(),/^[a-f0-9]{32}$/);
    before=Date.now();text=result('both',{'scalar.clock':'system','scalar.random':'system'},['system','system']);after=Date.now();const rows=text.trim().split('\n');assert.equal(rows.length,2);assert.ok(Number(rows[0])>=before&&Number(rows[0])<=after);assert.match(rows[1],/^[a-f0-9]{32}$/);
    assert.equal(result('identifier',{'scalar.clock':'system'},['system','system']),'runtime-error\nrandom provider not granted');
    refused('clock',{'scalar.clock':'system'},['none','system'],'module','clock provider not granted');
    refused('both',{'scalar.clock':'system','scalar.random':'system'},['system','none'],'module','random provider not granted');
    refused('plain',{},null,'module','time_random capability requires grant');
   }
   profiles.push({entry,sanitized,checks,refusals});
  }
 }
 const byteHostEntry=join(project,'runtime','byte-file-host.oox');writeFileSync(byteHostEntry,byteFileHost,{mode:0o600});
 const asset=join(scratch,'asset.bin');writeFileSync(asset,Buffer.from(Array.from({length:256},(_,i)=>i)),{mode:0o600});
 const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',byteHostEntry]),source=join(scratch,'byte-host.c');writeFileSync(source,c);
 for(const sanitized of [false,true]){
  const executable=join(scratch,'byte-host');run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',executable,...(process.platform==='linux'&&c.includes('#define OOX_LINK_CRYPTO 1\n')?['-lcrypto']:[])]);
  const env={ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'};
  const args=(module,flag='--asset')=>['--config','scalar.input','module','--source','module',modules.get(module),flag,'asset',asset];
  for(const[module,expected]of [['byte-files','true\nfalse\nfalse\n'+hash(Buffer.from(Array.from({length:256},(_,i)=>i)))+'\n'+hash(Buffer.from('雪\0'))+'\n'],['byte-file-text','runtime-error\nscalar File: source grant is not text'],['byte-file-missing','runtime-error\nscalar File: source file not granted']])assert.equal(run(executable,args(module),env).toString(),expected+'\n');
  const refused=invoke(executable,args('byte-files','--source'),env);assert.equal(refused.status,1);assert.equal(refused.stdout.length,0);assert.ok(refused.stderr.toString().includes('invalid UTF-8 grant'));
  profiles.push({entry:'generated-byte-file-host',sanitized,checks:3,refusals:1});
 }
 verify();console.log(JSON.stringify({kind:'native-scalar-host-smoke',formatVersion:1,profiles,languageCompilerExecuted:true,nativeBackendExecuted:true,compiledChildProgramsExecuted:true,binaryBytesExecuted:true,envelopeSigningExecuted:true,binaryFileSnapshotsExecuted:true,generatedByteFileHostSha256:hash(Buffer.from(byteFileHost)),ordinaryInstructionBudget:true,outerInstructionLimit:50000000,signingChildInstructionLimit:100000,environmentDoesNotGrantAuthority:true,independentVmAndOsGrants:true,childSourceGrantsRequired:true,childBytecodeSha256:bytecodeSha256,childSourceSha256:Object.fromEntries([...children].map(([p,b])=>[p,hash(Buffer.from(b))])),receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),defaultCommandMigrated:false,productionAccepted:false,installed:false,deployed:false,imageExported:false,externalProviderNetworkRequests:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
