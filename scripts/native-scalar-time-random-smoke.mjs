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

assert.ok(process.argv.length===5&&process.argv[2]==='--local-build','usage: native-scalar-time-random-smoke.mjs --local-build directory receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const inputs=new Map(),hash=b=>createHash('sha256').update(b).digest('hex');
function capture(p){if(!inputs.has(p))inputs.set(p,readCheckedFile(join(root,p),8388608));return inputs.get(p);}
function snapshot(p){
 assert.ok(!posix.isAbsolute(p)&&!p.startsWith('../')&&!p.includes('\\')&&!p.includes('\0'));
 if(inputs.has(p))return;
 for(const m of capture(p).toString().matchAll(/^import "([^"\r\n]+)";\s*$/gm))snapshot(posix.normalize(posix.join(posix.dirname(p),m[1])));
}
snapshot('runtime/scalar-time-random-driver.oox');snapshot('runtime/scalar-system-time-random.oox');
for(const p of ['scripts/native-scalar-time-random-smoke.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs','harnesses/scalar-time-random.ooxh'])capture(p);
const expected=capture('harnesses/scalar-time-random.ooxh').toString().split('\n').filter(l=>l.startsWith('expect-output ')).map(l=>JSON.parse(l.slice(14)));
assert.equal(expected.length,33);
let clock='',identifier='';
const children=new Map([['runtime/scalar-clock-program.oox',Buffer.from('fn main() { println(Clock.now()); }\n')],['runtime/scalar-identifier-program.oox',Buffer.from('fn main() { println(Id.new()); }\n')]]);
const fixtures=new Map();
const faults=new Map();
function makeFixtures(){
for(const mode of ['both','clock','random']){
 let body=mode==='both'?`println([vm execute: ${JSON.stringify(clock)}]); let count = 0; while Number.isPositive(Number.subtract(64, count)) { println([vm execute: ${JSON.stringify(identifier)}]); count = Number.add(count, 1); }`:
 mode==='clock'?`println([vm execute: ${JSON.stringify(clock)}]); println([vm execute: ${JSON.stringify(identifier)}]);`:
 `println([vm execute: ${JSON.stringify(identifier)}]); println([vm execute: ${JSON.stringify(clock)}]);`;
 fixtures.set('runtime/scalar-system-'+mode+'.oox',Buffer.from(`import "scalar-system-time-random.oox";\nfn main() { let vm = ScalarVm limit: 1000; let provider = Json.object(); [vm timeRandom: scalarSystemClock identifiers: scalarSystemIdentifier context: provider clock: ${mode!=='random'} random: ${mode!=='clock'}]; ${body} }\n`));
}
 for(const [name,callback,target,diagnostic] of [
  ['clock-result','fn invalid(context: &mut Json, value: &mut Json) { [value setString: "value" value: "wrong"]; }',clock,'JSON field kind mismatch'],
  ['identifier-result','fn invalid(context: &mut Json, value: &mut Json) { [value setNumber: "value" value: 123]; }',identifier,'JSON field kind mismatch'],
  ['arity','fn invalid(value: &mut Json) { println("CALLBACK_RAN"); }',clock,'signature mismatch'],
  ['readonly','fn invalid(context: &Json, value: &Json) { println("CALLBACK_RAN"); }',clock,'signature mismatch'],
  ['result-type','fn invalid(context: &mut Json, value: &mut Json) -> Number { println("CALLBACK_RAN"); return 1; }',clock,'signature mismatch'],
  ['parameter-type','fn invalid(context: &mut String, value: &mut Json) { println("CALLBACK_RAN"); }',clock,'signature mismatch'],
  ['denied','fn invalid() { println("CALLBACK_RAN"); }',clock,null],
 ]){
  const path='runtime/scalar-provider-fault-'+name+'.oox',granted=name!=='denied';
  fixtures.set(path,Buffer.from(`import "scalar-vm.oox";\n${callback}\nfn main() { let vm = ScalarVm limit: 1000; let context = Json.object(); [vm timeRandom: invalid identifiers: invalid context: context clock: ${granted} random: ${granted}]; println([vm execute: ${JSON.stringify(target)}]); }\n`));
  faults.set(path,{diagnostic,denied:!granted});
 }
}
const scratch=mkdtempSync(join(tmpdir(),'oxide-scalar-time-random-'));
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'input changed: '+p);loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});}
function invoke(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:8388608});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(command,args,env={}){const r=invoke(command,args,env);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
const profiles=[],providerContractChecks=[];let refusals=0,contractRefusals=0,deniedMisconfiguredCallbacks=0;
try{
 const project=join(scratch,'project'),bin=join(scratch,'bin');mkdirSync(project,{mode:0o700});mkdirSync(bin,{mode:0o700});
 for(const[p,b]of [...inputs,...children])if(p.endsWith('.oox')){const target=join(project,p);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,b,{mode:0o600});}
 for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
 writeFileSync(join(bin,'oox'),capture('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 const compileChild=entry=>run('/bin/sh',[join(bin,'oox'),'--project-root',project,'bytecode',join(project,entry)]).toString();
 clock=compileChild('runtime/scalar-clock-program.oox');identifier=compileChild('runtime/scalar-identifier-program.oox');
 for(const child of [clock,identifier]){assert.ok(child.startsWith('oox-bytecode 1\n'));assert.ok(child.includes('\ncapability time_random\n'));}
 makeFixtures();for(const[p,b]of fixtures)writeFileSync(join(project,p),b,{mode:0o600});
 for(const entry of ['runtime/scalar-time-random-driver.oox',...fixtures.keys()]){
  const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',join(project,entry)]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
  const source=join(scratch,'program.c');writeFileSync(source,c);
  for(const sanitized of [false,true]){
   const executable=join(scratch,'program');run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',executable,...(process.platform==='linux'&&c.includes('#define OOX_LINK_CRYPTO 1\n')?['-lcrypto']:[])]);
   const env={ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1','clock.now':'ambient-clock','random':'system'};
   if(faults.has(entry)){
    const fault=faults.get(entry);
    if(fault.denied){assert.equal(run(executable,[],env).toString(),'runtime-error\nclock provider not granted\n');deniedMisconfiguredCallbacks++;}
    else{const failed=invoke(executable,[],env);assert.equal(failed.status,1);assert.equal(failed.stdout.length,0);assert.ok(failed.stderr.toString().includes(fault.diagnostic),failed.stderr.toString());refusals++;contractRefusals++;}
    providerContractChecks.push({entry,sanitized,deniedBeforeCallback:fault.denied,fatalContractRefusal:!fault.denied});continue;
   }
   if(entry==='runtime/scalar-time-random-driver.oox'){
    const observed=run(executable,[],env);
    assert.ok(observed.equals(Buffer.from(expected.join('\n')+'\n')),'deterministic VM contract mismatch: '+observed.toString());
    profiles.push({entry,sanitized,observations:expected.length,systemProviders:false});continue;
   }
   const mode=entry.includes('-both.')?'both':entry.includes('-clock.')?'clock':'random';
   const grant=mode==='both'?['system','system']:mode==='clock'?['system','none']:['none','system'];
   const before=Date.now(),output=run(executable,['--time-random',...grant],env),after=Date.now();
   const lines=output.toString().split('\n').filter(Boolean);
   if(mode!=='random'){const value=Number(lines[0]);assert.ok(Number.isSafeInteger(value)&&value>=before&&value<=after);}
   if(mode==='both'){
    assert.equal(lines.length,65);const ids=lines.slice(1);assert.ok(ids.every(id=>/^[a-f0-9]{32}$/.test(id)));assert.equal(new Set(ids).size,64);
    for(const [args,diagnostic] of [[[],'time_random capability requires grant'],[['--time-random','none','none'],'clock provider not granted'],[['--time-random','none','system'],'clock provider not granted'],[['--time-random','system','none'],'random provider not granted'],[['--time-random','invalid','system'],'invalid clock grant'],[['--time-random','system','system','--time-random','system','system'],'duplicate time_random grant']]){
     const failed=invoke(executable,args,env);assert.equal(failed.status,1);assert.ok(failed.stderr.toString().includes(diagnostic));refusals++;
    }
   }else if(mode==='clock'){assert.deepEqual(lines.slice(1),['runtime-error','random provider not granted']);}
   else{assert.match(lines[0],/^[a-f0-9]{32}$/);assert.deepEqual(lines.slice(1),['runtime-error','clock provider not granted']);}
   profiles.push({entry,sanitized,observations:lines.length,systemProviders:true});
  }
 }
 verify();console.log(JSON.stringify({kind:'native-scalar-time-random-smoke',formatVersion:1,profiles,refusals,providerContractChecks,contractRefusals,deniedMisconfiguredCallbacks,independentVmAndOsGrants:true,languageCompilerExecuted:true,compiledChildProgramsExecuted:true,compiledChildBytecodeSha256:{clock:hash(Buffer.from(clock)),identifier:hash(Buffer.from(identifier))},nativeBackendExecuted:true,nativeScalarVmExecuted:true,ordinaryInstructionBudget:true,generatedFixtureSha256:Object.fromEntries([...children,...fixtures].map(([p,b])=>[p,hash(b)])),receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
