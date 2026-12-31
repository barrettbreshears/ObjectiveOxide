import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdtempSync,mkdirSync,rmSync,existsSync,statSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {compilerToolPrefix,systemCompiler} from './native-system-compiler.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {retainPipelineBuild,verifyPipelineBuild} from './native-pipeline-build-artifacts.mjs';

assert.ok(process.argv.length===2||(process.argv.length===3&&process.argv[2]==='--retain-local-build'),'usage: native-compiler-pipeline-smoke.mjs [--retain-local-build]');
const retain=process.argv.length===3;
const root=fileURLToPath(new URL('..',import.meta.url));
const capturePaths=['oox-compiler-capture.oox','oox-captured-compiler.oox','oox-source-collector.oox','compiler/ooxc.oox','runtime/import-graph.oox','runtime/source-path.oox','runtime/source-syntax.oox','runtime/json-string-codec.oox'];
const bodyPaths=['oox-compiler-body.oox','oox-captured-bytecode.oox','compiler/ooxc.oox','runtime/compiler-stage-receipt.oox','runtime/json-syntax-parser.oox','runtime/json-string-codec.oox'];
const pipelinePaths=['oox-compiler-pipeline.oox','runtime/native-compiler-pipeline.oox','runtime/native-pipeline-build.oox','runtime/compiler-stage-receipt.oox','runtime/native-compiler-backend.oox','runtime/source-path.oox','runtime/json-syntax-parser.oox','runtime/json-string-codec.oox'];
const backendPaths=['runtime/native-staged-backend.oox','runtime/native-c.oox','runtime/json-string-codec.oox'];
const paths=[...new Set([...capturePaths,...bodyPaths,...pipelinePaths,...backendPaths,'oox.pkg','scripts/native-compiler-pipeline-smoke.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/compiler-pipeline-fixture.c','build/native-compiler.c','build/native-driver.c'])];
const inputs=new Map(paths.map(p=>[p,readFileSync(join(root,p))]));
const sha=b=>createHash('sha256').update(b).digest('hex');
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
const scratch=mkdtempSync(join(tmpdir(),'oxide-compiler-pipeline-'));
let ordinal=0;
function invoke(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(command,args,env={}){const r=invoke(command,args,env);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
function project(name,files){const dir=join(scratch,name);mkdirSync(dir,{mode:0o700});for(const[p,b]of Object.entries(files)){mkdirSync(dirname(join(dir,p)),{recursive:true,mode:0o700});writeFileSync(join(dir,p),b,{mode:0o600});}return dir;}
function build(name,c,sanitized=false){
 const source=join(scratch,name+'.c'),binary=join(scratch,name);
 const actual=sanitized?Buffer.from(c.toString().replace('int main(int argc,char **argv){','int main(int argc,char **argv){struct sigaction initial={0};initial.sa_handler=SIG_DFL;sigemptyset(&initial.sa_mask);if(sigaction(SIGINT,&initial,NULL)||sigaction(SIGTERM,&initial,NULL))return 99;')):c;
 writeFileSync(source,actual);run(systemCompiler(),['-std=c11',...compilerToolPrefix(),sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',binary,...(process.platform==='linux'&&c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])]);return binary;
}
try{
 const seed=build('seed',inputs.get('build/native-compiler.c')),emitter=build('emitter',inputs.get('build/native-driver.c'));
 const sources=project('sources',Object.fromEntries(paths.filter(p=>p.endsWith('.oox')).map(p=>[p,inputs.get(p)])));
 const compile=(entry,files,dir=sources)=>run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input',entry,...files.flatMap(p=>['--source',p,join(dir,p)])]);
 const lower=(name,ir)=>{const file=join(scratch,name+'.ooxbc');writeFileSync(file,ir);const c=run(emitter,['--resource-profile','compiler','--config','native.input','input.ooxbc','--source','input.ooxbc',file]);assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());return c;};
 const specs=[['capture','oox-compiler-capture.oox',capturePaths],['body','oox-compiler-body.oox',bodyPaths],['pipeline','oox-compiler-pipeline.oox',pipelinePaths],['backend','runtime/native-staged-backend.oox',backendPaths]];
 const units={};
 for(const[name,entry,files]of specs){const ir=compile(entry,files);assert.ok(ir.toString().startsWith('oox-bytecode 1\n'),ir.toString());const c=lower(name,ir);units[name]={entry,files,ir,c,binary:build(name,c)};}
 assert.ok(!/^class (OxCompiler|SourceSyntax|NativeSourceCollector|NativeC)$/m.test(units.pipeline.ir.toString()),'orchestrator embeds a compiler stage');
 assert.ok(!/^call Json\.parse /m.test(units.pipeline.ir.toString()),'orchestrator uses host receipt parsing');
 function call(binary,dir,entry,mode='compile',extra={},env={}){
  const work=extra.work??project('work-'+ordinal++,{});
  const args=['--resource-profile','compiler','--config','compiler.mode',mode,'--config','compiler.input',entry,
   '--source-directory','project',dir,'--execute','compiler.pipeline.capture',extra.capture??units.capture.binary,
   '--execute','compiler.pipeline.body',extra.body??units.body.binary,'--execute','compiler.lowering.backend',extra.backend??units.backend.binary,
   '--process-directory','compiler.lowering.work',work,
   '--output','compiler.pipeline.entry',join(work,'compiler-entry.txt'),'--output','compiler.pipeline.receipt',join(work,'compiler-capture.json'),...(extra.args??[])];
  return {...invoke(binary,args,env),work};
 }
 const fixtures=[
  {name:'hello',entry:'main.oox',files:{'main.oox':'fn main() { println("pipeline"); }\n'}},
  {name:'diamond',entry:'main.oox',files:{'main.oox':'import "lib/left.oox"; import "lib/shared.oox";\r\nfn main() { println(left()); }\r\n','lib/left.oox':'import "shared.oox";\nfn left() -> String { return shared(); }\nfn main() {}','lib/shared.oox':'fn shared() -> String { return "é雪"; }'}},
  {name:'semantic',entry:'main.oox',files:{'main.oox':'fn main() { if 1 {} }'},semantic:true},
 ].map(f=>({...f,dir:project(f.name,f.files)}));
 for(const f of fixtures){f.ir=compile(f.entry,Object.keys(f.files),f.dir);if(!f.semantic)f.c=lower(f.name,f.ir);}
 const results=[],retainedUnits={};
 const forged=join(scratch,'forged.ooxbc');writeFileSync(forged,fixtures[1].ir);
 function wrapper(name,action,real){const binary=join(scratch,name);run(systemCompiler(),['-std=c11',...compilerToolPrefix(),'-O2','-DACTION='+action,'-DREAL_TOOL='+JSON.stringify(real),'-DFORGED_INPUT='+JSON.stringify(forged),join(root,'scripts/compiler-pipeline-fixture.c'),'-o',binary]);return binary;}
 const attacks=[];
 for(const [stage,action]of [['capture',1],['body',2],['body',3],['capture',4],['capture',5],['capture',6],['capture',7],['body',4],['body',5],['body',6],['body',7]])attacks.push({stage,action,binary:wrapper(stage+'-attack-'+action,action,units[stage].binary)});
 const receiptAttacks=[...attacks.filter(a=>a.action!==3),{stage:'body',action:12,binary:wrapper('receipt-body-oversized',12,units.body.binary)}];
 const buildFailures=[8,9,10,11].map(action=>({action,binary:wrapper('build-attack-'+action,action,systemCompiler())}));
 for(const sanitized of [false,true]){
  const binary=sanitized?build('pipeline-sanitized',units.pipeline.c,true):units.pipeline.binary;
  const env=sanitized?{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}:{};let checks=0;
  for(const f of fixtures)for(const mode of ['bytecode','compile']){
   const r=call(binary,f.dir,f.entry,mode,{},env);
   assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);
   if(f.semantic){
    assert.equal(f.ir.toString(),'compiler-error\nif condition expects Bool but got Number\n');
    assert.equal(r.stdout.toString(),'compiler-error\ntype mismatch: expected `Bool`, got `Number`\n');
    assert.ok(!existsSync(join(r.work,'compiler-input.ooxbc')));
   }else{
    assert.ok(r.stdout.equals(mode==='bytecode'?f.ir:f.c),'complete pipeline artifact parity: '+f.name+' '+mode);
   }
   checks++;
  }
  for(const f of fixtures){
   const r=call(binary,f.dir,f.entry,'receipt',{},env);
   assert.equal(r.stderr.length===0,!f.semantic);
   assert.ok(!existsSync(join(r.work,'compiler-input.ooxbc')),'receipt mode published bytecode');
   if(f.semantic){assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);assert.match(r.stderr.toString(),/compiler pipeline stage failed: body/);}
   else{assert.equal(r.status,0,r.stderr.toString());assert.ok(r.stdout.subarray(-2).equals(Buffer.from('\n\n')));const receipt=JSON.parse(r.stdout);const artifact=f.ir.subarray(0,-1);assert.deepEqual(receipt,{kind:'oox-compiler-body',formatVersion:1,entry:f.entry,sha256:sha(artifact),bytes:artifact.length});}
   checks++;
  }
  const regenerated={};
  for(const name of ['capture','body','pipeline','backend']){
   const unit=units[name];
   const bc=call(binary,sources,unit.entry,'bytecode',{},env);assert.equal(bc.status,0,bc.stderr.toString());assert.equal(bc.stderr.length,0);assert.ok(bc.stdout.equals(unit.ir),'full pipeline bytecode self reproduction: '+name);checks++;
   const lowered=call(binary,sources,unit.entry,'compile',{},env);assert.equal(lowered.status,0,lowered.stderr.toString());assert.equal(lowered.stderr.length,0);assert.ok(lowered.stdout.equals(unit.c),'full pipeline C self reproduction: '+name);checks++;
   regenerated[name]=build('generation2-'+sanitized+'-'+name,lowered.stdout,name==='pipeline'&&sanitized);
  }
  const replacements={capture:regenerated.capture,body:regenerated.body,backend:regenerated.backend};
  for(const name of ['capture','body','pipeline','backend'])for(const mode of ['bytecode','compile']){const r=call(regenerated.pipeline,sources,units[name].entry,mode,replacements,env);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);assert.ok(r.stdout.equals(mode==='bytecode'?units[name].ir:units[name].c),'second generation exact parity: '+name+' '+mode);checks++;}
  if(!sanitized)for(const name of ['capture','body','pipeline','backend'])retainedUnits[name]={...units[name],binary:readCheckedFile(regenerated[name],8388608,s=>assert.ok((s.mode&0o111n)!==0n))};
  for(const attack of attacks){const r=call(binary,fixtures[0].dir,fixtures[0].entry,'compile',{[attack.stage]:attack.binary},env);assert.notEqual(r.status,0,'accepted altered stage '+attack.stage+' '+attack.action);assert.equal(r.stdout.length,0);assert.ok(!r.stderr.includes(Buffer.from('PRIVATE_PIPELINE_CANARY')));assert.match(r.stderr.toString(),/compiler pipeline|native backend failed/);checks++;}
  for(const attack of receiptAttacks){const r=call(binary,fixtures[0].dir,fixtures[0].entry,'receipt',{[attack.stage]:attack.binary},env);assert.notEqual(r.status,0,'accepted altered receipt stage '+attack.stage+' '+attack.action);assert.equal(r.stdout.length,0);assert.ok(!r.stderr.includes(Buffer.from('PRIVATE_PIPELINE_CANARY')));if(attack.action===12)assert.equal(r.stderr.toString(),'native-error: process capture limit exceeded\n');else assert.match(r.stderr.toString(),/compiler pipeline/);checks++;}
  const work=project('build-work-'+sanitized,{});
  const buildArgs=(cc=systemCompiler(),authority=true)=>['--config','build.platform',process.platform,'--output','build.source',join(work,'program.c'),'--execute','build.compiler',cc,authority?'--execute-directory':'--process-directory','build.work',work];
  const built=call(binary,fixtures[0].dir,fixtures[0].entry,'build',{work,args:buildArgs()},env);
  assert.equal(built.status,0,built.stderr.toString());assert.equal(built.stderr.length,0);assert.equal(built.stdout.toString(),'native compiler build complete\n');assert.equal(run(join(work,'program'),[]).toString(),'pipeline\n');checks++;
  const destination=join(scratch,'published-'+sanitized),receiptPath=join(work,'directory-receipt');
  const created=call(binary,fixtures[0].dir,fixtures[0].entry,'create-build-destination',{work,args:['--directory-new','build.destination',destination]},env);assert.equal(created.status,0,created.stderr.toString());assert.match(created.stdout.toString(),/^\d+:\d+\n$/);assert.equal(statSync(destination).mode&0o777,0o700);writeFileSync(receiptPath,created.stdout);checks++;
  const publishArgs=['--source','build.receipt',receiptPath,'--directory-read','build.destination',destination,'--asset','build.executable',join(work,'program'),'--output-executable','build.program',join(destination,'program')];
  writeFileSync(receiptPath,Buffer.concat([created.stdout,Buffer.from('\n')]));
  const refused=call(binary,fixtures[0].dir,fixtures[0].entry,'publish-build-destination',{work,args:publishArgs},env);assert.notEqual(refused.status,0);assert.equal(refused.stdout.length,0);assert.ok(!existsSync(join(destination,'program')));checks++;
  writeFileSync(receiptPath,created.stdout);
  const published=call(binary,fixtures[0].dir,fixtures[0].entry,'publish-build-destination',{work,args:publishArgs},env);assert.equal(published.status,0,published.stderr.toString());assert.equal(published.stderr.length,0);assert.equal(published.stdout.toString(),'native build publication complete\n');assert.equal(run(join(destination,'program'),[]).toString(),'pipeline\n');checks++;
  for(const attack of buildFailures){rmSync(join(work,'program'));const failed=call(binary,fixtures[0].dir,fixtures[0].entry,'build',{work,args:buildArgs(attack.binary)},env);assert.notEqual(failed.status,0);assert.equal(failed.stdout.length,0);assert.ok(!failed.stderr.includes(Buffer.from('PRIVATE_PIPELINE_CANARY')));const diagnostic={8:'native build compiler diagnostics',9:'native build compiler failed',10:'native build unexpected compiler output',11:'native-error: admitted executable open failed\n'}[attack.action];if(attack.action===11)assert.equal(failed.stderr.toString(),diagnostic);else assert.ok(failed.stderr.toString().includes(diagnostic));assert.ok(!existsSync(join(work,'program')));checks++;writeFileSync(join(work,'program'),'stale');}
  rmSync(join(work,'program'));
  const bytecodeInput=join(work,'build-input.ooxbc');writeFileSync(bytecodeInput,fixtures[0].ir);
  const bcBuilt=call(binary,fixtures[0].dir,fixtures[0].entry,'build-bytecode',{work,args:[...buildArgs(),'--config','native.input','build-input.ooxbc','--source','build-input.ooxbc',bytecodeInput,'--output','compiler.lowering.bytecode',join(work,'compiler-input.ooxbc')]},env);assert.equal(bcBuilt.status,0,bcBuilt.stderr.toString());assert.equal(bcBuilt.stderr.length,0);assert.equal(bcBuilt.stdout.toString(),'native compiler build complete\n');assert.equal(run(join(work,'program'),[]).toString(),'pipeline\n');checks++;
  results.push({sanitized,checks,completeBytecodeAndCParity:true,fullPipelineSelfReproduction:true,secondGenerationExecuted:true,substitutionAndFramingRefusals:attacks.length,receiptModeChecks:3,receiptStageRefusals:receiptAttacks.length,receiptModePublishesArtifacts:false,buildAndPublicationChecks:9,stageUnitsReproduced:4,unchangedResourceProfile:true});
 }
 const report={kind:'native-compiler-pipeline-smoke',formatVersion:1,results,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),units:Object.fromEntries(Object.entries(units).map(([name,u])=>[name,{entry:u.entry,bytecodeSha256:sha(u.ir),cSha256:sha(u.c)}])),languageOwnedSequencing:true,receiptDigestBound:true,sourceDirectoryDescriptorForwarded:true,generatedFixtureDriver:false,fullStagedCompilerSelfReproductionAccepted:true,publicPipelineIntegrated:false,defaultCommandMigrated:false,imageFormatMigrated:false,productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false};
 if(retain){
  verify();report.localBuildArtifacts=retainPipelineBuild(root,{inputs,units:retainedUnits,report:structuredClone(report)});verify();
  const retained=report.localBuildArtifacts,replacements=Object.fromEntries(['capture','body','backend'].map(n=>[n,join(retained.directory,n)]));let checks=0;
  for(const name of ['capture','body','pipeline','backend'])for(const mode of ['bytecode','compile']){const r=call(join(retained.directory,'pipeline'),sources,units[name].entry,mode,replacements);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);assert.ok(r.stdout.equals(mode==='bytecode'?units[name].ir:units[name].c),'retained executable exact parity: '+name+' '+mode);checks++;}
  verifyPipelineBuild(retained.directory,retained.receiptSha256);verify();retained.retainedExecutionChecks=checks;retained.retainedExecutablesExecuted=true;
 }
 console.log(JSON.stringify(report,null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
