import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {compilerToolPrefix,systemCompiler} from './native-system-compiler.mjs';
import {parseUniqueJson} from './unique-json.mjs';
import {verifyEntryResults} from './native-package-entry-results.mjs';
import {instrumentNativeFrames,instrumentNativeCallerTicks,readNativeFrameProfile,readNativeCallerProfile} from './native-frame-profile.mjs';
import {makeEntryCostDiagnostic,readCompletedEntryCostProfile,productionEntryBudget,diagnosticEntryBudget} from './native-entry-cost-profile.mjs';
import {createEntrySourceSnapshot} from './native-entry-source-snapshot.mjs';

assert.ok(process.argv.length>=6&&process.argv[2]==='--local-build',
 'usage: native-entry-cost-diagnostic.mjs --local-build directory receipt-sha256 entry [--also-entry name]... [--compiler-source path sha256] [--entry-source path sha256] [--profile-caller function] [--no-inline-build] [--retain-failure]');
const options={};
const entries=[process.argv[5]];
for(let index=6;index<process.argv.length;){
 const flag=process.argv[index++];
 if(flag==='--also-entry'){
  const name=process.argv[index++];
  assert.ok(name&&!name.startsWith('--')&&!entries.includes(name),'missing or duplicate additional entry');
  entries.push(name);
 }else if(flag==='--compiler-source'){
  assert.ok(options.compilerSource===undefined&&index+1<process.argv.length,'missing or duplicate compiler source');
  options.compilerSource=process.argv[index++];options.compilerSha256=process.argv[index++];
 }else if(flag==='--entry-source'){
  assert.ok(options.entrySource===undefined&&index+1<process.argv.length,'missing or duplicate entry source');
  options.entrySource=process.argv[index++];options.entrySha256=process.argv[index++];
 }else if(flag==='--profile-caller'){
  assert.ok(options.caller===undefined&&index<process.argv.length&&process.argv[index].length>0,'missing or duplicate caller target');
  options.caller=process.argv[index++];
 }else if(flag==='--no-inline-build'){
  assert.equal(options.noInlineBuild,undefined,'duplicate no-inline build option');
  options.noInlineBuild=true;
 }else if(flag==='--retain-failure'){
  assert.equal(options.retainFailure,undefined,'duplicate retain-failure option');
  options.retainFailure=true;
 }else assert.fail('unknown diagnostic option: '+flag);
}
const root=fileURLToPath(new URL('..',import.meta.url));
assert.ok(entries.length===1||(!options.entrySource&&!options.compilerSource),
 'source overrides require a single target');
const sourceSnapshot=createEntrySourceSnapshot(root,options.compilerSource,options.compilerSha256,options.entrySource,options.entrySha256);
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const hash=b=>createHash('sha256').update(b).digest('hex');
const capture=sourceSnapshot.capture;
function verify(){sourceSnapshot.verify();loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});}
const scratch=mkdtempSync(join(tmpdir(),'oxide-entry-cost-'));
const project=join(scratch,'project'),bin=join(scratch,'bin');
function execute(executable,args,timeout=170000){verify();const r=spawnSync(executable,args,{cwd:scratch,env:{},timeout,maxBuffer:8388608});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(executable,args,timeout){const r=execute(executable,args,timeout);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
// Instrumented C optimization may be slow on a busy host. This is a build
// deadline only; entry execution deadlines and instruction budgets stay fixed.
const cBuildTimeout=600000;
const nativeBuildFlags=['-std=c11','-O2',...compilerToolPrefix(),...(options.noInlineBuild?['-fno-inline-functions']:[])];
let diagnosticCompleted=false;
try{
 capture('scripts/native-entry-source-snapshot.mjs');
 for(const p of ['scripts/native-entry-cost-diagnostic.mjs','scripts/native-entry-cost-profile.mjs','scripts/native-frame-profile.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs','scripts/native-package-entry-results.mjs','scripts/native-package-entry-attempt.mjs','oox.pkg'])capture(p);
 const sources=['oox-package-entries.oox','oox-package-entry-check.oox','compiler-message-returns.oox','compiler/ooxc.oox','oox-package-imports.oox',...['native-package-sources','native-package-manifest','source-path','json-syntax-parser','json-string-codec'].map(n=>'runtime/'+n+'.oox')];
 mkdirSync(project,{mode:0o700});mkdirSync(bin,{mode:0o700});
 for(const p of sources){mkdirSync(dirname(join(project,p)),{recursive:true});writeFileSync(join(project,p),capture(p),{mode:0o600});}
 for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
 writeFileSync(join(bin,'oox'),capture('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 const tools=[];let checkerC;
 for(const name of ['oox-package-entries.oox','oox-package-entry-check.oox']){
  const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',join(project,name)]);assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
  const path=join(scratch,name+'.c'),binary=join(scratch,name);writeFileSync(path,c);run(systemCompiler(),[...nativeBuildFlags,path,'-o',binary,...(process.platform==='linux'?['-lcrypto']:[])],cBuildTimeout);tools.push(binary);if(name==='oox-package-entry-check.oox')checkerC=c.toString();
 }
 const manifest=join(scratch,'manifest');writeFileSync(manifest,capture('oox.pkg'));const grants=[];
 const admit=operation=>parseUniqueJson(run(tools[0],['--resource-profile','compiler','--config','package.operation',operation,'--config','package.input','package.input','--source','package.input',manifest,...grants]).toString());
 const plan=admit('plan');assert.equal(plan.valid,true,plan.error);
 const snapshots=new Map([...new Set([...plan.graph.sources,...plan.graph.linkedSources])].map(p=>[p,capture(p)]));
 for(const[p,b]of snapshots){const path=join(scratch,'source-'+grants.length);writeFileSync(path,b);grants.push('--source',p,path);}
 const sourceAdmission=admit('sources'),importAdmission=admit('imports'),graphAdmission=admit('admit');
 const evidence={manifestBytes:capture('oox.pkg'),snapshots,plan,sourceAdmission,importAdmission,graphAdmission};
 verifyEntryResults({...evidence,entryChecks:[],requireComplete:false});
 for(const entry of entries){
  assert.ok(Object.hasOwn(graphAdmission.inventory.entries,entry),'entry outside admitted graph');
  if(options.compilerSource)assert.ok(graphAdmission.inventory.entries[entry].order.split('\n').includes('compiler/ooxc.oox'),'candidate compiler must be included in the checked entry closure');
 }
 const artifact=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'bytecode',join(project,'oox-package-entry-check.oox')]).toString();
 const traced=options.caller?instrumentNativeCallerTicks(checkerC,artifact,options.caller):instrumentNativeFrames(checkerC);
 const diagnosticC=makeEntryCostDiagnostic(traced);const path=join(scratch,'diagnostic.c'),binary=join(scratch,'diagnostic');writeFileSync(path,diagnosticC);run(systemCompiler(),[...nativeBuildFlags,path,'-o',binary,...(process.platform==='linux'?['-lcrypto']:[])],cBuildTimeout);
 // Reuse only the immutable build and admitted graph. Every command runs
 // in a fresh process and verifies the same source snapshot.
 const reports=[];
 for(const entry of entries){
  const order=join(scratch,'order');writeFileSync(order,graphAdmission.inventory.entries[entry].order);
  const args=['--resource-profile','compiler','--config','package.entry',entry,'--source','package.order',order,...grants];
  const production=execute(tools[1],args,20000);assert.ok(production.status===0||production.status===1);
  if(production.status===0)verifyEntryResults({...evidence,entryChecks:[parseUniqueJson(production.stdout.toString())],requireComplete:false});
  else assert.equal(production.stderr.toString(),'native-error: instruction budget exceeded\n','target failed for a different reason');
  const diagnostic=execute(binary,args);assert.equal(diagnostic.status,1);const stderr=diagnostic.stderr.toString();const reachedEnd=stderr.endsWith('native-error: diagnostic measurement complete\n');
  let completedReport=null;if(reachedEnd){completedReport=parseUniqueJson(diagnostic.stdout.toString());assert.equal(completedReport.kind,'native-package-entry-check');assert.equal(completedReport.formatVersion,1);assert.equal(typeof completedReport.valid,'boolean');if(completedReport.valid)verifyEntryResults({...evidence,entryChecks:[completedReport],requireComplete:false});else assert.ok(typeof completedReport.error==='string'&&completedReport.error.length>0);}
  let profile;try{profile=reachedEnd?readCompletedEntryCostProfile(diagnosticC,artifact,stderr):readNativeFrameProfile(diagnosticC,artifact,stderr);}catch(error){process.stderr.write(stderr);throw error;}assert.equal(profile.instructionLimit,diagnosticEntryBudget);
  if(options.caller)profile.callerProfile=readNativeCallerProfile(artifact,stderr,profile,options.caller);
  const owners={};for(const row of profile.functionTicks){const owner=row.function.split('::')[0];owners[owner]=(owners[owner]??0)+row.ticks;}
  verify();reports.push({kind:'native-entry-cost-diagnostic',formatVersion:1,entry,nativeBuildFlags,receiptSha256:saved.receiptSha256,production:{status:production.status,instructionLimit:productionEntryBudget,entryPolicyCompletedWithinBudget:production.status===0,stderr:production.stderr.toString()},diagnostic:{status:diagnostic.status,instructionLimit:diagnosticEntryBudget,reachedEnd,completedReport,steps:profile.steps,stepsBeyondProductionBudget:Math.max(0,profile.steps-productionEntryBudget),owners,profile,originalCSha256:hash(checkerC),diagnosticCSha256:hash(diagnosticC)},inputSha256:sourceSnapshot.inputSha256(),...(sourceSnapshot.experiment()?{sourceExperiment:sourceSnapshot.experiment(),physicalInputSha256:sourceSnapshot.physicalInputSha256()}: {}),diagnosticOnly:true,entryTypecheckExecuted:false,packageTypecheckExecuted:false,productionAccepted:false,imageExported:false,installed:false,deployed:false});
 }
 console.log(JSON.stringify(reports.length===1?reports[0]:reports,null,2));
 diagnosticCompleted=true;
}finally{
 if(options.retainFailure&&!diagnosticCompleted)process.stderr.write(JSON.stringify({kind:'native-entry-cost-retained-failure',directory:scratch})+'\n');
 else rmSync(scratch,{recursive:true,force:true});
}
