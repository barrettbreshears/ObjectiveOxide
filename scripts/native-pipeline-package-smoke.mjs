import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {compilerToolPrefix,systemCompiler} from './native-system-compiler.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {checkedPackagePlan,packageArtifactName,packageArtifactFromCli,packageSourceByteLimit,packageSourceCountLimit,checkPackagePlanCoverage,verifyNativePackageReceipts,hashPackageBytes as hash} from './native-pipeline-package-artifacts.mjs';

assert.ok(process.argv.length===5&&process.argv[2]==='--local-build','usage: native-pipeline-package-smoke.mjs --local-build directory pinned-receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const helperPaths=['scripts/native-pipeline-launcher.sh','scripts/native-pipeline-package-smoke.mjs','scripts/native-pipeline-package-artifacts.mjs','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs'];
const inputs=new Map(helperPaths.map(p=>[p,readCheckedFile(join(root,p),8388608)]));
const manifest=readCheckedFile(join(root,'oox.pkg'),1048576);inputs.set('oox.pkg',manifest);
const scratch=fs.mkdtempSync(join(tmpdir(),'oxide-native-package-')),project=join(scratch,'sources'),bin=join(scratch,'compiler','bin');
const sources=new Map(),references=new Map(),results=[];
let planned=[],failure=null,referencePlanSha256=null,nativeCoordination=null,sanitizedCoordination=null,nativeRefusalChecks=0;
const publication=[];
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'package proof input changed: '+p);}
function snapshot(p){
 const b=readCheckedFile(join(root,p),8388608);
 const total=[...sources.values()].reduce((n,v)=>n+v.length,0)+b.length;
 assert.ok(total<=packageSourceByteLimit,'package source snapshot byte limit exceeded');
 const path=join(project,p);fs.mkdirSync(dirname(path),{recursive:true,mode:0o700});fs.writeFileSync(path,b,{mode:0o600});sources.set(p,b);inputs.set(p,b);
}
function invoke(args,projectRoot=project){verify();const r=spawnSync('/bin/sh',[join(bin,'oox'),'--project-root',projectRoot,...args],{cwd:scratch,env:{},timeout:240000,maxBuffer:8388609});verify();return r;}
try{
 fs.mkdirSync(project,{mode:0o700});fs.mkdirSync(bin,{recursive:true,mode:0o700});
 for(const path of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])fs.writeFileSync(join(bin,path.slice(4)),saved.payloads.get(path),{mode:0o700});
 fs.writeFileSync(join(bin,'oox'),inputs.get('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 const planner='runtime/native-package-manifest-driver.oox';
 for(const p of [planner,'runtime/native-package-manifest.oox','runtime/source-path.oox','runtime/json-syntax-parser.oox','runtime/json-string-codec.oox'])snapshot(p);
 const manifestPath=join(scratch,'package.manifest');fs.writeFileSync(manifestPath,manifest,{mode:0o600});
 const planResult=invoke(['run',join(project,planner),'--','--resource-profile','compiler','--config','package.input','package.manifest','--source','package.manifest',manifestPath]);
 assert.ifError(planResult.error);assert.equal(planResult.status,0,planResult.stderr.toString());assert.equal(planResult.signal,null);assert.equal(planResult.stderr.length,0);
 const plan=checkedPackagePlan(JSON.parse(planResult.stdout));planned=plan.sources;
 snapshot('compiler/ooxc.oox');
 const referenceProject=join(scratch,'reference-plan-sources');fs.mkdirSync(join(referenceProject,'compiler'),{recursive:true,mode:0o700});
 fs.writeFileSync(join(referenceProject,'compiler/ooxc.oox'),sources.get('compiler/ooxc.oox'),{mode:0o600});
 const referenceDriver=join(referenceProject,'reference-plan.oox');
 fs.writeFileSync(referenceDriver,'import "compiler/ooxc.oox"; fn main() { let compiler = OxCompiler target: "oox-ir"; println([compiler packagePlan: Config.get("package.input")]); }',{mode:0o600});
 const referenceResult=invoke(['run',referenceDriver,'--','--resource-profile','compiler','--config','package.input','package.manifest','--source','package.manifest',manifestPath],referenceProject);
 assert.ifError(referenceResult.error);assert.equal(referenceResult.signal,null);assert.equal(referenceResult.status,0,referenceResult.stderr.toString());assert.equal(referenceResult.stderr.length,0);
 referencePlanSha256=checkPackagePlanCoverage(plan,referenceResult.stdout);
 for(const p of plan.snapshotSources)if(!sources.has(p))snapshot(p);
 for(const p of sources.keys())assert.ok(plan.snapshotSources.includes(p),'planner source absent from package inventory');
 for(const p of planned){const bytes=readCheckedFile(join(root,'build/bytecode',packageArtifactName(p)),8388608);assert.ok(bytes.subarray(0,15).equals(Buffer.from('oox-bytecode 1\n')));references.set(p,{bytes:bytes.length,sha256:hash(bytes)});}
 for(const entry of planned){
  const r=invoke(['bytecode',join(project,entry)]),expected=references.get(entry);
  try{
   const artifact=packageArtifactFromCli(r);assert.equal(artifact.length,expected.bytes,'package artifact size mismatch');assert.equal(hash(artifact),expected.sha256,'package artifact digest mismatch');
   results.push({entry,reproduced:true,...expected});
  }catch(error){failure={entry,reason:error.message,status:r.status,signal:r.signal,stderr:r.stderr?.toString().slice(0,4096)};results.push({entry,reproduced:false,...expected});}
  process.stderr.write(JSON.stringify({kind:'native-package-artifact-progress',attempted:results.length,planned:planned.length,entry,reproduced:!failure})+'\n');
  if(failure)break;
 }
 if(!failure){
  let coordinated;
  try{
   const destination=join(scratch,'native-package-coordinator'),work=join(scratch,'coordinator-work');fs.mkdirSync(work,{mode:0o700});
   const built=invoke(['build',join(project,'runtime/native-package-compiler.oox'),destination]);assert.ifError(built.error);assert.equal(built.status,0,built.stderr.toString());assert.equal(built.signal,null);assert.equal(built.stderr.length,0);
   const args=['--resource-profile','compiler','--config','package.expected_sha256',hash(manifest),'--source','package.manifest',manifestPath,'--source-directory','project',project,
    '--execute','package.pipeline',join(bin,'oox-native'),'--execute-directory','compiler.lowering.work',work,
    '--config','package.capture',join(bin,'oox-capture'),'--config','package.body',join(bin,'oox-body'),'--config','package.work',work];
   verify();coordinated=spawnSync(join(destination,'program'),args,{cwd:work,env:{},timeout:600000,maxBuffer:2097152});verify();
   nativeCoordination=verifyNativePackageReceipts(coordinated,plan,references,hash(manifest));
   const lowered=invoke(['compile',join(project,'runtime/native-package-compiler.oox')]);
   assert.ifError(lowered.error);assert.equal(lowered.status,0,lowered.stderr.toString());assert.equal(lowered.signal,null);assert.equal(lowered.stderr.length,0);
   assert.ok(lowered.stdout.subarray(0,34).toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
   const sanitizedSource=join(scratch,'coordinator-sanitized.c'),sanitizedProgram=join(scratch,'coordinator-sanitized');
   // Keep the child environment empty without external symbolizer startup warnings.
   fs.writeFileSync(sanitizedSource,Buffer.concat([lowered.stdout,Buffer.from('\nconst char *__asan_default_options(void){return "symbolize=0";}\n')]),{mode:0o600});
   verify();const instrumented=spawnSync(systemCompiler(),['-std=c11',...compilerToolPrefix(),'-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer',sanitizedSource,'-o',sanitizedProgram,
    ...(process.platform==='linux'&&lowered.stdout.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])],{cwd:scratch,env:{},timeout:240000,maxBuffer:1048576});verify();
   assert.ifError(instrumented.error);assert.equal(instrumented.status,0,instrumented.stderr.toString());assert.equal(instrumented.signal,null);assert.equal(instrumented.stdout.length,0);assert.equal(instrumented.stderr.length,0);
   const sanitizedWork=join(scratch,'sanitized-work');fs.mkdirSync(sanitizedWork,{mode:0o700});
   const sanitizedArgs=args.map(value=>value===work?sanitizedWork:value);
   verify();const sanitized=spawnSync(sanitizedProgram,sanitizedArgs,{cwd:sanitizedWork,env:{},timeout:600000,maxBuffer:2097152});verify();
   sanitizedCoordination=verifyNativePackageReceipts(sanitized,plan,references,hash(manifest));assert.deepEqual(sanitizedCoordination,nativeCoordination);
   for(const [sanitized,binary]of [[false,join(destination,'program')],[true,sanitizedProgram]]){
    const output=join(scratch,'published-'+sanitized),stage=join(scratch,'stage-'+sanitized),publishWork=join(scratch,'publish-work-'+sanitized);
    fs.mkdirSync(publishWork,{mode:0o700});assert.ok(!fs.existsSync(output));assert.ok(!fs.existsSync(stage));
    const publishArgs=[...args.map(value=>value===work?publishWork:value),'--config','package.output',stage,'--config','package.transaction','true',
     '--directory-new','package.stage',stage,'--directory-new','package.destination',output];
    verify();const result=spawnSync(binary,publishArgs,{cwd:publishWork,env:{},timeout:600000,maxBuffer:2097152});verify();
    const receipt=verifyNativePackageReceipts(result,plan,references,hash(manifest),true,true);
    assert.deepEqual(fs.readdirSync(output).sort(),plan.sources.map(packageArtifactName).sort());
    for(const entry of plan.sources){const bytes=readCheckedFile(join(output,packageArtifactName(entry)),8388608,s=>assert.equal(Number(s.mode&0o7777n),0o600));const expected=references.get(entry);assert.equal(bytes.length,expected.bytes);assert.equal(hash(bytes),expected.sha256,'published artifact digest mismatch');}
    const after=fs.lstatSync(output,{bigint:true});assert.equal(receipt.directoryIdentity,after.dev+':'+after.ino);assert.equal(Number(after.mode&0o7777n),0o700);assert.ok(!fs.existsSync(stage));
    publication.push({sanitized,compiledEntries:receipt.compiledEntries,artifactBytes:receipt.artifactBytes,publishedFilesVerified:true,directoryCommitted:true});
   }
   function refused(label,text,pin,directory,stages=false,capture=true,publishing=false,preexisting=false){
    const caseWork=join(scratch,label);fs.mkdirSync(caseWork,{mode:0o700});
    const input=join(caseWork,'manifest');fs.writeFileSync(input,text,{mode:0o600});
    const args=['--resource-profile','compiler','--config','package.expected_sha256',pin,'--source','package.manifest',input];
    const output=join(caseWork,'output');if(publishing){fs.mkdirSync(output,{mode:0o700});args.push('--config','package.output',output);}
    let prior=null;if(preexisting){fs.writeFileSync(join(output,'good.oox.ooxbc'),'preserve existing artifact',{mode:0o600});prior=fs.lstatSync(join(output,'good.oox.ooxbc'),{bigint:true});}
    if(directory)args.push('--source-directory','project',directory);
    if(stages){
     args.push('--execute','package.pipeline',join(bin,'oox-native'),'--execute-directory','compiler.lowering.work',caseWork,
      '--config','package.capture',capture?join(bin,'oox-capture'):join(caseWork,'missing-capture'),
      '--config','package.body',join(bin,'oox-body'),'--config','package.work',caseWork);
    }
    verify();const result=spawnSync(join(destination,'program'),args,{cwd:caseWork,env:{},timeout:240000,maxBuffer:65536});verify();
    assert.ifError(result.error);assert.equal(result.signal,null);assert.notEqual(result.status,0,'coordinator accepted '+label);
    assert.ok(!result.stderr.includes(Buffer.from('PRIVATE_PACKAGE_CANARY')));
    const rows=result.stdout.toString().trimEnd().split('\n').filter(Boolean).map(line=>JSON.parse(line));
    assert.ok(rows.every(row=>row.kind==='native-package-artifact'),'failed coordinator emitted completion');
    return {result,rows,output,prior};
   }
   let refusedCase=refused('wrong-pin',manifest,'0'.repeat(64));
   assert.equal(refusedCase.rows.length,0);assert.match(refusedCase.result.stderr.toString(),/package manifest digest mismatch/);nativeRefusalChecks++;
   const invalid=Buffer.from('name "invalid"\nexample "../PRIVATE_PACKAGE_CANARY.oox"\n');
   refusedCase=refused('invalid-manifest',invalid,hash(invalid));
   assert.equal(refusedCase.rows.length,0);assert.match(refusedCase.result.stderr.toString(),/invalid native package manifest/);nativeRefusalChecks++;
   refusedCase=refused('missing-capture',manifest,hash(manifest),project,true,false);
   assert.equal(refusedCase.rows.length,0);assert.ok(refusedCase.result.stderr.length>0);nativeRefusalChecks++;
   const negative=join(scratch,'partial-sources');fs.mkdirSync(negative,{mode:0o700});
   fs.writeFileSync(join(negative,'good.oox'),'fn main() { println("fixture"); }\n',{mode:0o600});
   fs.writeFileSync(join(negative,'bad.oox'),'fn main() { if 1 {} }\n',{mode:0o600});
   const good=packageArtifactFromCli(invoke(['bytecode',join(negative,'good.oox')],negative));
   const partial=Buffer.from('name "partial"\nexample "good.oox"\nexample "bad.oox"\n');
   refusedCase=refused('partial-failure',partial,hash(partial),negative,true);
   assert.deepEqual(refusedCase.rows,[{kind:'native-package-artifact',formatVersion:1,entry:'good.oox',bytes:good.length,sha256:hash(good)}]);
   assert.match(refusedCase.result.stderr.toString(),/compiler pipeline stage failed: package/);nativeRefusalChecks++;
   refusedCase=refused('partial-publication',partial,hash(partial),negative,true,true,true);
   assert.deepEqual(refusedCase.rows,[{kind:'native-package-artifact',formatVersion:1,entry:'good.oox',bytes:good.length,sha256:hash(good)}]);
   assert.deepEqual(fs.readdirSync(refusedCase.output),['good.oox.ooxbc']);assert.ok(readCheckedFile(join(refusedCase.output,'good.oox.ooxbc'),8388608).equals(good));nativeRefusalChecks++;
   const collision=Buffer.from('name "collision"\nexample "lib/a.oox"\nexample "lib__a.oox"\n');
   refusedCase=refused('artifact-collision',collision,hash(collision));assert.equal(refusedCase.rows.length,0);assert.match(refusedCase.result.stderr.toString(),/native package artifact path collision/);nativeRefusalChecks++;
   refusedCase=refused('existing-artifact',partial,hash(partial),negative,true,true,true,true);
   assert.equal(refusedCase.rows.length,0);assert.deepEqual(fs.readdirSync(refusedCase.output),['good.oox.ooxbc']);
   const preserved=join(refusedCase.output,'good.oox.ooxbc');assert.equal(fs.readFileSync(preserved,'utf8'),'preserve existing artifact');
   const current=fs.lstatSync(preserved,{bigint:true});assert.equal(current.dev,refusedCase.prior.dev);assert.equal(current.ino,refusedCase.prior.ino);nativeRefusalChecks++;
   function transactionRefused(label,text,existing=false,mismatch=false){
    const root=join(scratch,label),stage=join(root,'stage'),destination=join(root,'destination'),working=join(root,'work'),input=join(root,'manifest'),other=join(root,'other');
    fs.mkdirSync(root,{mode:0o700});fs.mkdirSync(working,{mode:0o700});fs.writeFileSync(input,text,{mode:0o600});
    if(existing){fs.mkdirSync(destination,{mode:0o700});fs.writeFileSync(join(destination,'sentinel'),'preserved',{mode:0o600});}
    if(mismatch){fs.mkdirSync(other,{mode:0o700});fs.writeFileSync(join(other,'sentinel'),'preserved',{mode:0o600});}
    const prior=existing?fs.lstatSync(destination,{bigint:true}):null;
    const txArgs=[...args.map(value=>value===work?working:value===project?negative:value===manifestPath?input:value===hash(manifest)?hash(text):value),
     '--config','package.output',mismatch?other:stage,'--config','package.transaction','true','--directory-new','package.stage',stage,'--directory-new','package.destination',destination];
    verify();const result=spawnSync(join(destinationPath,'program'),txArgs,{cwd:working,env:{},timeout:240000,maxBuffer:65536});verify();
    assert.ifError(result.error);assert.equal(result.signal,null);assert.notEqual(result.status,0);assert.ok(!result.stderr.includes(Buffer.from('PRIVATE_PACKAGE_CANARY')));
    const rows=result.stdout.toString().trimEnd().split('\n').filter(Boolean).map(row=>JSON.parse(row));assert.ok(rows.every(row=>row.kind==='native-package-artifact'));
    if(existing){const after=fs.lstatSync(destination,{bigint:true});assert.equal(after.dev,prior.dev);assert.equal(after.ino,prior.ino);assert.equal(fs.readFileSync(join(destination,'sentinel'),'utf8'),'preserved');assert.ok(!fs.existsSync(stage));assert.equal(rows.length,0);}
    else{assert.ok(!fs.existsSync(destination));if(mismatch){assert.equal(rows.length,0);assert.equal(fs.readFileSync(join(other,'sentinel'),'utf8'),'preserved');assert.equal(fs.readdirSync(stage).length,0);}else{assert.deepEqual(rows,[{kind:'native-package-artifact',formatVersion:1,entry:'good.oox',bytes:good.length,sha256:hash(good)}]);assert.deepEqual(fs.readdirSync(stage),['good.oox.ooxbc']);}}
   }
   const destinationPath=destination;
   transactionRefused('transaction-partial',partial);nativeRefusalChecks++;
   transactionRefused('transaction-existing',partial,true);nativeRefusalChecks++;
   transactionRefused('transaction-output-identity',partial,false,true);nativeRefusalChecks++;
  }catch(error){failure={entry:'<native-package-coordinator>',reason:error.message,status:coordinated?.status,signal:coordinated?.signal,stderr:coordinated?.stderr?.toString().slice(0,4096),partialReceipts:coordinated?.stdout?.toString().split('\n').filter(Boolean).length??0};}
 }
 verify();
 for(const [entry,expected]of references){const bytes=readCheckedFile(join(root,'build/bytecode',packageArtifactName(entry)),8388608);assert.equal(bytes.length,expected.bytes);assert.equal(hash(bytes),expected.sha256,'reference package artifact changed');}
 const again=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});assert.equal(again.compilerInventorySha256,saved.compilerInventorySha256);
 const complete=!failure&&results.length===planned.length&&nativeCoordination?.nativeCoordinationExecuted===true&&sanitizedCoordination?.nativeCoordinationExecuted===true&&nativeRefusalChecks===10&&publication.length===2;
 console.log(JSON.stringify({kind:'native-pipeline-package-smoke',formatVersion:1,plannedEntries:planned.length,attemptedEntries:results.length,reproducedEntries:results.filter(r=>r.reproduced).length,completeSweep:complete,packageArtifactsReproduced:complete,nativeCoordination,sanitizedCoordination,nativeRefusalChecks,publication,sourceSnapshotFiles:sources.size,sourceSnapshotBytes:[...sources.values()].reduce((n,b)=>n+b.length,0),sourceSnapshotByteLimit:packageSourceByteLimit,sourceSnapshotCountLimit:packageSourceCountLimit,manifestSha256:hash(manifest),referencePlanSha256,independentSourcePlanVerified:true,receiptSha256:saved.receiptSha256,compilerInventorySha256:saved.compilerInventorySha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),results,failure,cliFramingBytesRemoved:1,languageOwnedPackagePlan:true,realStageExecutables:true,linkedTypecheckExecuted:false,allArtifactsLoweredToC:false,applicationsExecuted:false,packageLifecycleMigrated:false,defaultRustHostRemoved:false,physicalResourceAcceptance:false,productionAccepted:false,imageExported:false,installed:false,deployed:false},null,2));
 if(!complete)process.exitCode=1;
}finally{fs.rmSync(scratch,{recursive:true,force:true});}
