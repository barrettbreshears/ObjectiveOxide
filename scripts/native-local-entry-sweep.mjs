import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {compilerToolPrefix,systemCompiler} from './native-system-compiler.mjs';
import {classifyEntryAttempt} from './native-package-entry-attempt.mjs';
import {entryInventoryDigest,verifyEntryResults} from './native-package-entry-results.mjs';
import {parseUniqueJson} from './unique-json.mjs';
import {instrumentNativeFrames,readNativeFrameProfile} from './native-frame-profile.mjs';
import {checkEntryGraphPolicy} from './native-entry-graph-policy.mjs';

const profileGraph=process.argv[5]==='--profile-graph';
const profileEntry=process.argv[5]==='--profile-entry'?process.argv[6]:null;
assert.ok((process.argv.length===5||(process.argv.length===6&&profileGraph)||(process.argv.length===7&&profileEntry))&&process.argv[2]==='--local-build',
 'usage: native-local-entry-sweep.mjs --local-build directory receipt-sha256 [--profile-graph | --profile-entry entry]');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const inputs=new Map();
function capture(p){if(!inputs.has(p))inputs.set(p,readCheckedFile(join(root,p),8388608));return inputs.get(p);}
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'input changed: '+p);}
const sha=b=>createHash('sha256').update(b).digest('hex');
const scratch=mkdtempSync(join(tmpdir(),'oxide-entry-sweep-'));
const project=join(scratch,'project'),bin=join(scratch,'bin');
let stage='compile-tools';
let graphProfile=null;
let entryProfile=null;
const graphPolicyChecks=[];
function run(command,args){verify();const r=spawnSync(command,args,{cwd:scratch,env:{},timeout:170000,maxBuffer:8388608});verify();assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
try{
 const sources=['oox-package-entries.oox','oox-package-entry-check.oox','compiler-message-returns.oox','compiler/ooxc.oox','oox-package-imports.oox',...['native-package-sources','native-package-manifest','source-path','json-syntax-parser','json-string-codec'].map(n=>'runtime/'+n+'.oox')];
 for(const p of ['scripts/native-local-entry-sweep.mjs','scripts/native-entry-graph-policy.mjs','scripts/native-frame-profile.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs','scripts/native-package-entry-attempt.mjs','scripts/native-package-entry-results.mjs','oox.pkg'])capture(p);
 mkdirSync(project,{mode:0o700});mkdirSync(bin,{mode:0o700});
 for(const p of sources){mkdirSync(dirname(join(project,p)),{recursive:true});writeFileSync(join(project,p),capture(p),{mode:0o600});}
 for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
 writeFileSync(join(bin,'oox'),capture('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 const binaries=[];let profileBinary=null,profileC=null,profileArtifact=null;
 for(const entry of ['oox-package-entries.oox','oox-package-entry-check.oox']){
  process.stderr.write('Compiling '+entry+'\n');
  const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',join(project,entry)]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
  const path=join(scratch,entry+'.c'),exe=join(scratch,entry);writeFileSync(path,c);
  run(systemCompiler(),['-std=c11',...compilerToolPrefix(),'-O2',path,'-o',exe,...(process.platform==='linux'?['-lcrypto']:[])]);binaries.push(exe);
  if((profileGraph&&entry==='oox-package-entries.oox')||(profileEntry&&entry==='oox-package-entry-check.oox')){
   profileArtifact=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'bytecode',join(project,entry)]).toString();
   profileC=instrumentNativeFrames(c.toString());const traced=join(scratch,'profile.c');profileBinary=join(scratch,'profile');writeFileSync(traced,profileC);
   run(systemCompiler(),['-std=c11',...compilerToolPrefix(),'-O2',traced,'-o',profileBinary,...(process.platform==='linux'?['-lcrypto']:[])]);
  }
 }
 stage='graph-policy-checks';
 for(const sanitized of [false,true]){
  const executable=sanitized?join(scratch,'entries-sanitized'):binaries[0];
  if(sanitized)run(systemCompiler(),['-std=c11',...compilerToolPrefix(),'-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all',join(scratch,'oox-package-entries.oox.c'),'-o',executable,...(process.platform==='linux'?['-lcrypto']:[])]);
  const checks=checkEntryGraphPolicy((text,files,next=null)=>{
   const input=join(scratch,'policy-manifest'),again=join(scratch,'policy-again');writeFileSync(input,text);if(next!==null)writeFileSync(again,next);
   const grants=Object.entries(files).flatMap(([p,b],i)=>{const f=join(scratch,'policy-'+i);writeFileSync(f,b);return ['--source',p,f];});
   verify();const r=spawnSync(executable,['--resource-profile','compiler','--config','package.operation','admit','--config','package.input','package.input','--source','package.input',input,...(next===null?[]:['--source','package.again',again]),...grants],{cwd:scratch,env:sanitized?{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}:{},timeout:20000,maxBuffer:2097152});verify();assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);
   return r.stdout.toString().trim().split('\n').map(parseUniqueJson);
  });graphPolicyChecks.push({sanitized,checks});process.stderr.write('Graph policy checks passed: '+checks+' sanitized='+sanitized+'\n');
 }
 const manifest=join(scratch,'manifest');writeFileSync(manifest,capture('oox.pkg'));
 let grants=[];
 function admit(operation){
  const args=['--resource-profile','compiler','--config','package.operation',operation,'--config','package.input','package.input','--source','package.input',manifest,...grants];
  if(profileGraph&&operation==='admit'){
   verify();const base=spawnSync(binaries[0],args,{cwd:scratch,env:{},timeout:170000,maxBuffer:8388608});
   const traced=spawnSync(profileBinary,args,{cwd:scratch,env:{},timeout:170000,maxBuffer:8388608});verify();
   assert.ifError(base.error);assert.ifError(traced.error);assert.equal(traced.signal,base.signal);assert.equal(traced.status,base.status);assert.ok(traced.stdout.equals(base.stdout));
   if(base.status===1){assert.ok(traced.stderr.toString().endsWith(base.stderr.toString()));graphProfile=readNativeFrameProfile(profileC,profileArtifact,traced.stderr.toString());}
   else assert.ok(traced.stderr.equals(base.stderr));
  }
  return parseUniqueJson(run(binaries[0],args).toString('utf8'));
 }
 stage='manifest-plan';
 const plan=admit('plan');assert.equal(plan.valid,true,plan.error);
 const snapshots=new Map([...new Set([...plan.graph.sources,...plan.graph.linkedSources])].map(p=>[p,capture(p)]));
 for(const[p,b]of snapshots){const path=join(scratch,'source-'+grants.length);writeFileSync(path,b);grants.push('--source',p,path);}
 stage='source-admission';const sourceAdmission=admit('sources');
 stage='import-admission';const importAdmission=admit('imports');
 stage='entry-graph-admission';const graphAdmission=admit('admit');
 const evidence={manifestBytes:capture('oox.pkg'),snapshots,plan,sourceAdmission,importAdmission,graphAdmission};
 verifyEntryResults({...evidence,entryChecks:[],requireComplete:false});
 if(profileEntry)assert.ok(Object.hasOwn(graphAdmission.inventory.entries,profileEntry),'profile entry is outside admitted roots');
 stage='entry-checks';const accepted=[],attempts={},counts={};
 for(const[entry,graph]of Object.entries(graphAdmission.inventory.entries)){
  const order=join(scratch,'order');writeFileSync(order,graph.order);verify();
  const args=['--resource-profile','compiler','--config','package.entry',entry,'--source','package.order',order,...grants];
  const result=spawnSync(binaries[1],args,{cwd:scratch,env:{},timeout:20000,maxBuffer:2097152});verify();
  if(entry===profileEntry){
   const traced=spawnSync(profileBinary,args,{cwd:scratch,env:{},timeout:20000,maxBuffer:8388608});verify();
   assert.ifError(result.error);assert.ifError(traced.error);assert.equal(result.signal,null);assert.equal(traced.signal,null);assert.equal(traced.status,result.status);assert.ok(traced.stdout.equals(result.stdout));
   if(result.status===1){assert.ok(traced.stderr.toString().endsWith(result.stderr.toString()));entryProfile={entry,statusAndStdoutPreserved:true,fatalDiagnosticPreserved:true,diagnosticOnly:true,profile:readNativeFrameProfile(profileC,profileArtifact,traced.stderr.toString())};}
   else {assert.equal(result.status,0);assert.ok(traced.stderr.equals(result.stderr));entryProfile={entry,statusAndStdoutPreserved:true,diagnosticOnly:true,profile:null};}
  }
  const attempt=classifyEntryAttempt(entry,result);
  if(attempt.status==='accepted'){
   try{verifyEntryResults({...evidence,entryChecks:[attempt.report],requireComplete:false});accepted.push(attempt.report);}
   catch(error){attempt.status='evidence-rejected';attempt.diagnostic=String(error.message).slice(0,2048);}
  }
  const{report,...record}=attempt;attempts[entry]=record;counts[record.status]=(counts[record.status]??0)+1;
  process.stderr.write(entry+': '+record.status+'\n');
 }
 const bound=verifyEntryResults({...evidence,entryChecks:accepted,requireComplete:false});
 const inventory={kind:'native-package-entry-sweep-inventory',formatVersion:1,entryGraphInventorySha256:graphAdmission.inventorySha256,bindingInventorySha256:bound.inventorySha256,attemptedEntryCount:Object.keys(attempts).length,attempts,counts,pendingEntries:bound.inventory.pendingEntries};
 verify();loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
 console.log(JSON.stringify({kind:'native-local-entry-sweep',formatVersion:1,graphPolicyChecks,entryProfile,receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),repositorySweep:{inventory,inventorySha256:entryInventoryDigest(inventory),optimizedOnly:true,perEntryTimeoutMs:20000,completeEntryCoverage:bound.completeEntryCoverage,entryCompilerChecksExecuted:bound.entryCompilerChecksExecuted,entryTypecheckExecuted:false,packageTypecheckExecuted:false,defaultRustHostRemoved:false,productionAccepted:false},imageExported:false,installed:false,deployed:false},null,2));
}catch(error){
 verify();loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
 console.log(JSON.stringify({kind:'native-local-entry-sweep-failure',formatVersion:1,stage,diagnostic:String(error.message).slice(0,2048),graphProfile,graphPolicyChecks,receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),completeEntryCoverage:false,entryTypecheckExecuted:false,packageTypecheckExecuted:false,productionAccepted:false,imageExported:false,installed:false,deployed:false},null,2));
 process.exitCode=1;
}finally{rmSync(scratch,{recursive:true,force:true});}
