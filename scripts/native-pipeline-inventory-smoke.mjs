import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdtempSync,mkdirSync,chmodSync,rmSync,renameSync,symlinkSync,linkSync,unlinkSync,existsSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {compilerToolPrefix,systemCompiler} from './native-system-compiler.mjs';
import {pipelineSnapshotPaths,verifyPipelineSnapshots} from './native-pipeline-snapshots.mjs';
import {loadPipelineImagePayloads,pipelineCompilerInventorySha256} from './native-pipeline-image-payloads.mjs';
import {verifyStagedCompilerImage,publishStagedCompilerImage} from './native-compiler-image.mjs';

assert.ok(process.argv.length===2||(process.argv.length===5&&process.argv[2]==='--local-build'),'usage: native-pipeline-inventory-smoke.mjs [--local-build directory pinned-receipt-sha256]');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=process.argv.length===5?loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root}):null;
const sources=['native-image-integrity','artifact-digest','source-path','json-syntax-parser','json-string-codec','staged-bootstrap-evidence','staged-image-layout'].map(n=>'runtime/'+n+'.oox');
const bound=[...sources,'scripts/native-pipeline-inventory-smoke.mjs','scripts/native-compiler-image.mjs','scripts/native-pipeline-image-admission.mjs','scripts/native-pipeline-image-publication.mjs','scripts/native-image-directory-writer.c','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-snapshots.mjs','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs','build/native-compiler.c','build/native-driver.c'];
bound.push('runtime/staged-image-tool-driver.oox');
bound.push('scripts/native-staged-image-verifier.sh','scripts/native-image-tree-snapshot.c','scripts/build-native-staged-image-verifier.sh');
bound.push('bin/oox','scripts/native-pipeline-launcher-smoke.mjs');
bound.push('scripts/native-signal-exec.c');
const inputs=new Map(bound.map(p=>[p,readFileSync(join(root,p))]));
const hash=b=>createHash('sha256').update(b).digest('hex');
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
const scratch=mkdtempSync(join(tmpdir(),'oxide-pipeline-inventory-'));
function run(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
function build(name,c,sanitized=false){const source=join(scratch,name+'.c'),binary=join(scratch,name);if(sanitized)c=Buffer.from(c.toString().replace('int main(int argc,char **argv){','int main(int argc,char **argv){struct sigaction initial={0};initial.sa_handler=SIG_DFL;sigemptyset(&initial.sa_mask);if(sigaction(SIGINT,&initial,NULL)||sigaction(SIGTERM,&initial,NULL))return 99;'));writeFileSync(source,c);run(systemCompiler(),['-std=c11',...compilerToolPrefix(),sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',binary,...(process.platform==='linux'&&c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])]);return binary;}
const sourcePaths=['oox-compiler-pipeline.oox','oox-compiler-capture.oox','oox-compiler-body.oox','oox-captured-compiler.oox','oox-captured-bytecode.oox','oox-source-collector.oox','compiler/ooxc.oox','runtime/native-compiler-pipeline.oox','runtime/native-pipeline-build.oox','runtime/native-compiler-backend.oox','runtime/native-staged-backend.oox','runtime/native-c.oox','runtime/compiler-stage-receipt.oox','runtime/import-graph.oox','runtime/source-path.oox','runtime/source-syntax.oox','runtime/json-syntax-parser.oox','runtime/json-string-codec.oox'];
const expectedPaths=['bin/oox','bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend','share/bootstrap-verification.json',...['pipeline','capture','body','backend'].flatMap(n=>['share/'+n+'.c','share/'+n+'.ooxbc']),...sourcePaths.map(p=>'src/'+p)];
assert.deepEqual(pipelineSnapshotPaths,expectedPaths);
const legacyPaths=['bin/oox','bin/oox-native','share/bootstrap-verification.json','share/compiler.ooxbc','share/native-entry.c','src/compiler/ooxc.oox','src/oox-native.oox','src/runtime/json-string-codec.oox','src/runtime/native-c.oox'];
try{
 const seed=build('seed',inputs.get('build/native-compiler.c')),emitter=build('emitter',inputs.get('build/native-driver.c'));
 const driver=join(scratch,'driver.oox');writeFileSync(driver,`import "runtime/native-image-integrity.oox";
import "runtime/staged-bootstrap-evidence.oox";
fn main() {
 if String.equals(Config.get("mode"), "evidence") {
  let proof = StagedBootstrapEvidence;
  println([proof verify: File.read("manifest") receipt: Config.get("receipt") inventory: Config.get("inventory") platform: Config.get("platform") architecture: Config.get("architecture")]);
  return;
 }
 let verifier = NativeImageIntegrity;
 let pipeline = [verifier pipeline];
 if String.equals(Config.get("mode"), "file") { pipeline = [verifier pipelineFile: Config.get("selected")]; }
 if String.equals(Config.get("mode"), "paths") { println([verifier pipelinePaths]); return; }
 let error = [pipeline verify: "{" expected: Bytes.sha256(Bytes.fromUtf8("{")) platform: Config.get("platform") architecture: Config.get("architecture")];
 if String.equals(error, "invalid image manifest JSON") {} else { Runtime.fail("inventory recovery precondition failed"); }
 if String.equals(Config.get("mode"), "legacy") {
  error = [verifier verify: File.read("manifest") expected: Config.get("expected") platform: Config.get("platform") architecture: Config.get("architecture")];
 } else {
  error = [pipeline verify: File.read("manifest") expected: Config.get("expected") platform: Config.get("platform") architecture: Config.get("architecture")];
 }
 println(String.concat(error, ""));
}`);
 const ir=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','driver.oox','--source','driver.oox',driver,...sources.flatMap(p=>['--source',p,join(root,p)])]);assert.ok(ir.toString().startsWith('oox-bytecode 1\n'));
 const artifact=join(scratch,'driver.ooxbc');writeFileSync(artifact,ir);
 const c=run(emitter,['--resource-profile','compiler','--config','native.input','input','--source','input',artifact]);assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
 const toolIr=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','runtime/staged-image-tool-driver.oox','--source','runtime/staged-image-tool-driver.oox',join(root,'runtime/staged-image-tool-driver.oox'),...sources.flatMap(p=>['--source',p,join(root,p)])]);
 assert.ok(toolIr.toString().startsWith('oox-bytecode 1\n'));
 const toolArtifact=join(scratch,'tool.ooxbc');writeFileSync(toolArtifact,toolIr);
 const toolC=run(emitter,['--resource-profile','compiler','--config','native.input','input','--source','input',toolArtifact]);
 assert.ok(toolC.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
 const payload=Buffer.from(Array.from({length:256},(_,i)=>i)),payloadPath=join(scratch,'payload');writeFileSync(payloadPath,payload);
 const manifestPath=join(scratch,'manifest');writeFileSync(manifestPath,'{}');
 const manifest=(version,paths)=>({formatVersion:version,kind:'objective-oxide-native-compiler',platform:process.platform,architecture:process.arch,entrypoint:'bin/oox-native',commandEntrypoint:'bin/oox',installedRustCommandReplaced:false,modes:['bytecode','lower','compile'],commands:['bytecode','compile','lower','build','run','serve'],files:paths.map(path=>({path,bytes:payload.length,sha256:hash(payload)}))});
 const original=manifest(4,expectedPaths),legacy=manifest(3,legacyPaths),results=[];
 for(const sanitized of [false,true]){
  writeFileSync(payloadPath,payload);
  const binary=build('verifier-'+sanitized,c,sanitized),env=sanitized?{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}:{};let checks=0;
  const sanitizerDefaults=Buffer.from(sanitized?'const char *__asan_default_options(void){return "symbolize=0";}\n':'');
  const standalone=build('staged-tool-'+sanitized,Buffer.concat([sanitizerDefaults,toolC]),sanitized);
  let standaloneChecks=0;
  let repositorySelectionChecks=0;
  let verifierInventoryPin='';
  const base=['--resource-profile','compiler','--config','platform',process.platform,'--config','architecture',process.arch,'--source','manifest',manifestPath];
  writeFileSync(manifestPath,JSON.stringify(original));
  for(const args of [[],['--config','operation','unknown'],['--config','operation','verify-file','--config','selected','../escape'],['--config','operation','verify-file','--config','selected','bin/oox','--config','expected',hash(Buffer.from(JSON.stringify(original)))],['--config','operation','verify-evidence','--config','receipt','invalid','--config','inventory','invalid']]){
   verify();const refused=spawnSync(standalone,[...base,...args],{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();
   assert.ifError(refused.error);assert.equal(refused.signal,null);assert.notEqual(refused.status,0);assert.equal(refused.stdout.length,0);assert.ok(refused.stderr.toString().startsWith('native-error: '));checks++;
  }
  const fixtureInventory=pipelineCompilerInventorySha256(new Map(expectedPaths.filter(p=>!['bin/oox','share/bootstrap-verification.json'].includes(p)).map(p=>[p,payload])));
  const reversed=structuredClone(original);reversed.files.reverse();
  const changed=structuredClone(original);changed.files.find(r=>r.path==='bin/oox-body').sha256='0'.repeat(64);
  const excluded=structuredClone(original);for(const r of excluded.files)if(['bin/oox','share/bootstrap-verification.json'].includes(r.path))r.sha256='0'.repeat(64);
  const excessive=structuredClone(original);for(const r of excessive.files)r.bytes=600000;
  const batch=structuredClone(original);batch.files[0].bytes=8388608;
  const missing=structuredClone(original);missing.files.pop();
  const duplicateInventory=structuredClone(original);duplicateInventory.files[31]=duplicateInventory.files[30];
  for(const [value,pin,diagnostic]of [[original,fixtureInventory,''],[reversed,fixtureInventory,''],[excluded,fixtureInventory,''],[changed,fixtureInventory,'staged compiler inventory pin mismatch'],[original,'0'.repeat(64),'staged compiler inventory pin mismatch'],[original,'invalid','invalid staged inventory pin'],[excessive,fixtureInventory,'staged retained snapshot byte limit exceeded'],[batch,fixtureInventory,'staged snapshot exceeds native batch budget'],[missing,fixtureInventory,'invalid image file inventory'],[duplicateInventory,fixtureInventory,'duplicate image path']]){
   const manifest=Buffer.from(JSON.stringify(value));writeFileSync(manifestPath,manifest);verify();
   const result=spawnSync(standalone,[...base,'--config','operation','verify-inventory','--config','expected',hash(manifest),'--config','inventory',pin],{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();
   assert.ifError(result.error);assert.equal(result.signal,null);
   if(diagnostic){assert.notEqual(result.status,0);assert.equal(result.stdout.length,0);assert.equal(result.stderr.toString(),'native-error: '+diagnostic+'\n');}
   else{assert.equal(result.status,0,result.stderr.toString());assert.equal(result.stdout.toString(),'\n');assert.equal(result.stderr.length,0);}checks++;
  }
  writeFileSync(manifestPath,JSON.stringify(original));writeFileSync(payloadPath,payload);
  for(const [pin,diagnostic]of [['0'.repeat(64),'staged compiler inventory pin mismatch'],['invalid','invalid staged inventory pin'],['','invalid staged inventory pin']]){
   verify();const result=spawnSync(standalone,[...base,'--config','operation','verify-file','--config','selected','bin/oox','--config','expected',hash(Buffer.from(JSON.stringify(original))),'--config','inventory',pin,'--asset','bin/oox',payloadPath],{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();
   assert.ifError(result.error);assert.equal(result.signal,null);assert.notEqual(result.status,0);assert.equal(result.stdout.length,0);assert.equal(result.stderr.toString(),'native-error: '+diagnostic+'\n');checks++;
  }
  const paths=run(binary,[...base,'--config','mode','paths'],env).toString().trimEnd().split('\n');assert.equal(paths.length,32);assert.deepEqual([...paths].sort(),[...expectedPaths].sort());checks++;
  function check(value,diagnostic,{mode='pipeline',grants=expectedPaths,expected=null,selected=''}={}){const text=typeof value==='string'?value:JSON.stringify(value);writeFileSync(manifestPath,text);const actual=run(binary,[...base,'--config','mode',mode,'--config','selected',selected,'--config','expected',expected??hash(Buffer.from(text)),...grants.flatMap(p=>['--asset',p,payloadPath])],env);assert.equal(actual.toString(),diagnostic+'\n');checks++;}
  function mutation(edit,diagnostic){const value=structuredClone(original);edit(value);check(value,diagnostic);}
  check(original,'');check(legacy,'',{mode:'legacy',grants:legacyPaths});check(legacy,'unsupported image manifest format',{grants:legacyPaths});check({...legacy,formatVersion:4},'unsupported image manifest format',{mode:'legacy',grants:legacyPaths});
  check(original,'image manifest digest mismatch',{expected:'0'.repeat(64)});check(original,'invalid image manifest digest',{expected:'invalid'});
  check('{','invalid image manifest JSON');check(' '.repeat(16385),'image manifest character limit exceeded');
  mutation(v=>{v.files.pop();},'invalid image file inventory');mutation(v=>{v.files[1]=v.files[0];},'duplicate image path');mutation(v=>{v.files[0].path='bin/unknown';},'unexpected image path');mutation(v=>{v.files[0].path='../escape';},'unsafe image path');
  mutation(v=>{v.files[0].bytes='256';},'invalid image size type');mutation(v=>{v.files[0].bytes=257;},'image file size mismatch');mutation(v=>{v.files[0].sha256='0'.repeat(64);},'artifact digest mismatch');mutation(v=>{v.files[0].sha256='A'.repeat(64);},'invalid image file digest');
  mutation(v=>{v.installedRustCommandReplaced=true;},'invalid image Rust boundary claim');mutation(v=>{v.commands.pop();},'invalid image commands');mutation(v=>{v.modes.reverse();},'invalid image modes');mutation(v=>{v.extra=1;},'invalid image manifest schema');
  check(JSON.stringify(original).replace('"formatVersion":4','"formatVersion":4,"formatVersion":4'),'invalid image manifest schema');check(JSON.stringify(original).replace('"bytes":256','"bytes":256,"bytes":256'),'invalid image file record');
  for(const missing of expectedPaths)check(original,'image snapshot not granted',{grants:expectedPaths.filter(p=>p!==missing)});
  mutation(v=>{v.files.reverse();},'');check(original,'');
  for(const selected of expectedPaths){
   check(original,'',{mode:'file',selected,grants:[selected]});
   check(original,'image snapshot not granted',{mode:'file',selected,grants:[]});
  }
  for(const selected of ['','unknown','../escape','bin/oox\n'])check(original,'invalid image snapshot selection',{mode:'file',selected,grants:[]});
  const malformed=structuredClone(original);malformed.files[31].sha256='invalid';
  check(malformed,'invalid image file digest',{mode:'file',selected:expectedPaths[0],grants:[expectedPaths[0]]});
  const duplicate=structuredClone(original);duplicate.files[31]=duplicate.files[30];
  check(duplicate,'duplicate image path',{mode:'file',selected:expectedPaths[0],grants:[expectedPaths[0]]});
  check({...original,files:original.files.slice(0,-1)},'invalid image file inventory',{mode:'file',selected:expectedPaths[0],grants:[expectedPaths[0]]});
  const wrongHash=structuredClone(original);wrongHash.files[0].sha256='0'.repeat(64);
  check(wrongHash,'artifact digest mismatch',{mode:'file',selected:expectedPaths[0],grants:[expectedPaths[0]]});
  const wrongSize=structuredClone(original);wrongSize.files[0].bytes=257;
  check(wrongSize,'image file size mismatch',{mode:'file',selected:expectedPaths[0],grants:[expectedPaths[0]]});
  // Sources and binary assets share the startup snapshot budget, even when
  // the language entry point does not read either grant.
  writeFileSync(manifestPath,'{}');
  const boundaryPath=join(scratch,'snapshot-boundary');
  writeFileSync(boundaryPath,Buffer.alloc(8388606));
  const boundaryArgs=[...base,'--config','mode','paths','--asset','boundary',boundaryPath];
  assert.deepEqual(run(binary,boundaryArgs,env).toString().trimEnd().split('\n'),paths);checks++;
  writeFileSync(boundaryPath,Buffer.alloc(8388607));
  verify();
  const refused=spawnSync(binary,boundaryArgs,{cwd:scratch,env,timeout:170000,maxBuffer:4194304});
  verify();assert.ifError(refused.error);assert.equal(refused.signal,null);
  assert.notEqual(refused.status,0);assert.equal(refused.stdout.length,0);
  assert.equal(refused.stderr.toString(),'native-error: source grant byte limit exceeded\n');checks++;
  const largePayload=Buffer.alloc(400000,0xa5),largeManifest=structuredClone(original);
  for(const record of largeManifest.files){record.bytes=largePayload.length;record.sha256=hash(largePayload);}
  function verifySnapshot({path,bytes,manifest,expectedSha256}){
   writeFileSync(manifestPath,manifest);writeFileSync(payloadPath,bytes);verify();
   const result=spawnSync(standalone,[...base,'--config','operation','verify-file','--config','selected',path,'--config','expected',expectedSha256,'--config','inventory',verifierInventoryPin,'--asset',path,payloadPath],{cwd:scratch,env,timeout:170000,maxBuffer:4194304});
   verify();return result;
  }
  function coordinate(value,payloads){const manifest=Buffer.from(JSON.stringify(value));let calls=0;
  verifierInventoryPin=pipelineCompilerInventorySha256(new Map([...payloads].filter(([p])=>!['bin/oox','share/bootstrap-verification.json'].includes(p))));
  const result=verifyPipelineSnapshots({manifest,expectedSha256:hash(manifest),payloads,verifyFile:request=>{calls++;return verifySnapshot(request);}});
  assert.equal(calls,32);assert.equal(result.verifiedFiles,32);assert.ok(result.retainedBytes>8388608);checks+=calls;return result;}
  const coordinated=coordinate(largeManifest,new Map(expectedPaths.map(p=>[p,largePayload])));
  for(const bytes of coordinated.payloads.values())assert.ok(bytes.equals(largePayload));
  let actualCompilerPayloadChecks=0,actualCompilerPayloadRetainedBytes=0,imageSnapshotAdmissionChecks=0,imagePublicationChecks=0;
  if(saved){
   const payloads=new Map(saved.payloads);
   payloads.set('bin/oox',inputs.get('scripts/native-pipeline-launcher.sh'));
   payloads.set('share/bootstrap-verification.json',saved.bootstrapEvidence);
   const value=structuredClone(original);for(const record of value.files){const bytes=payloads.get(record.path);record.bytes=bytes.length;record.sha256=hash(bytes);}
   const checked=coordinate(value,payloads);
   for(const[path,bytes]of saved.payloads)assert.ok(checked.payloads.get(path).equals(bytes));
   actualCompilerPayloadChecks=32;actualCompilerPayloadRetainedBytes=checked.retainedBytes;
   const image=join(scratch,'staged-image-fixture-'+sanitized);
   mkdirSync(image,{mode:0o700});
   for(const[path,bytes]of [...payloads,['manifest.json',Buffer.from(JSON.stringify(value))]]){
    const target=join(image,path);mkdirSync(dirname(target),{recursive:true,mode:0o700});
    writeFileSync(target,bytes,{mode:path.startsWith('bin/')?0o700:0o600});chmodSync(target,path.startsWith('bin/')?0o700:0o600);
   }
   const admitted=await verifyStagedCompilerImage(image,{expectedManifestSha256:hash(Buffer.from(JSON.stringify(value))),expectedReceiptSha256:saved.receiptSha256,expectedCompilerInventorySha256:saved.compilerInventorySha256,
    verifyFile:request=>{imageSnapshotAdmissionChecks++;return verifySnapshot(request);},
    verifyEvidence:({bytes,receipt,inventory})=>{
     writeFileSync(manifestPath,bytes);verify();
     const result=spawnSync(standalone,[...base,'--config','operation','verify-evidence','--config','receipt',receipt,'--config','inventory',inventory],{cwd:scratch,env,timeout:170000,maxBuffer:4194304});
     verify();imageSnapshotAdmissionChecks++;return result;
    }});
   assert.equal(imageSnapshotAdmissionChecks,33);assert.equal(admitted.imagePermissionsVerified,true);assert.equal(admitted.imageSnapshotsVerified,true);
   for(const[path,bytes]of payloads)assert.ok(admitted.payloads.get(path).equals(bytes));checks+=imageSnapshotAdmissionChecks;
   // The publisher intentionally supplies an empty environment. Configure only
   // symbol lookup in the sanitizer fixture; diagnostics still fail publication.
   const writerSource=Buffer.concat([Buffer.from(sanitized?'const char *__asan_default_options(void){return "symbolize=0";}\n':''),inputs.get('scripts/native-image-directory-writer.c')]);
   const publicationTool=build('directory-writer-'+sanitized,writerSource,sanitized);
   // Publication must consume admitted bytes, not reopen this now-stale source.
   writeFileSync(join(image,'bin/oox-native'),Buffer.from('changed source image after admission'));
   const published=await publishStagedCompilerImage(join(scratch,'published-fixture-'+sanitized),{
    manifest:admitted.manifest,payloads:admitted.payloads,expectedManifestSha256:admitted.manifestSha256,
    expectedReceiptSha256:saved.receiptSha256,expectedCompilerInventorySha256:saved.compilerInventorySha256,
    publicationTool,expectedPublicationToolSha256:hash(readFileSync(publicationTool)),
    verifyFile:request=>{imagePublicationChecks++;return verifySnapshot(request);},
    verifyEvidence:({bytes,receipt,inventory})=>{
     writeFileSync(manifestPath,bytes);verify();
     const result=spawnSync(standalone,[...base,'--config','operation','verify-evidence','--config','receipt',receipt,'--config','inventory',inventory],{cwd:scratch,env,timeout:170000,maxBuffer:4194304});
     verify();imagePublicationChecks++;return result;
    }});
   assert.equal(imagePublicationChecks,66);assert.equal(published.imagePublished,true);assert.equal(published.manifestPublishedLast,true);assert.equal(published.atomicDirectoryVisibility,false);
   for(const[path,bytes]of payloads)assert.ok(published.payloads.get(path).equals(bytes));checks+=imagePublicationChecks;
   const toolDirectory=join(scratch,'standalone-tool-'+sanitized);mkdirSync(toolDirectory,{mode:0o700});
   const snapshotTool=build('tree-snapshot-'+sanitized,Buffer.concat([sanitizerDefaults,inputs.get('scripts/native-image-tree-snapshot.c')]),sanitized);
   const signalTool=build('signal-exec-'+sanitized,Buffer.concat([sanitizerDefaults,inputs.get('scripts/native-signal-exec.c')]),sanitized);
   writeFileSync(join(toolDirectory,'signal-exec'),readFileSync(signalTool),{mode:0o700});
   for(const [name,bytes]of [['program',readFileSync(standalone)],['tree-snapshot',readFileSync(snapshotTool)],['oox-staged-verify',inputs.get('scripts/native-staged-image-verifier.sh')]])writeFileSync(join(toolDirectory,name),bytes,{mode:0o700});
   const pins=[published.manifestSha256,saved.receiptSha256,saved.compilerInventorySha256];
   function checkStandalone({candidate=published.destination,expectedPins=pins,accepted=true,directory=toolDirectory}={}){
    verify();const result=spawnSync('/bin/sh',[join(directory,'oox-staged-verify'),candidate,...expectedPins],{cwd:scratch,env:{},timeout:600000,maxBuffer:65536});verify();
    assert.ifError(result.error);assert.equal(result.signal,null);
    if(accepted){assert.equal(result.status,0,result.stderr.toString());assert.equal(result.stdout.toString(),'native image snapshots verified\n');assert.equal(result.stderr.length,0);}
    else{assert.notEqual(result.status,0);assert.equal(result.stdout.length,0);}
    standaloneChecks++;checks++;
   }
   checkStandalone();
   for(let i=0;i<3;i++){const changedPins=[...pins];changedPins[i]='0'.repeat(64);checkStandalone({expectedPins:changedPins,accepted:false});}
   const extra=join(published.destination,'unexpected');writeFileSync(extra,'extra');checkStandalone({accepted:false});unlinkSync(extra);
   const body=join(published.destination,'bin/oox-body');chmodSync(body,0o777);checkStandalone({accepted:false});chmodSync(body,0o755);
   const hard=join(scratch,'external-hard-'+sanitized);linkSync(body,hard);checkStandalone({accepted:false});unlinkSync(hard);
   const backup=join(scratch,'body-backup-'+sanitized);renameSync(body,backup);symlinkSync(backup,body);checkStandalone({accepted:false});unlinkSync(body);renameSync(backup,body);
   const rootLink=join(scratch,'candidate-link-'+sanitized);symlinkSync(published.destination,rootLink);checkStandalone({candidate:rootLink,accepted:false});unlinkSync(rootLink);
   writeFileSync(body,'tampered');checkStandalone({accepted:false});writeFileSync(body,payloads.get('bin/oox-body'));chmodSync(body,0o755);
   // Even an independently repinned candidate launcher is data, never code.
   const marker=join(scratch,'candidate-executed-'+sanitized),launcher=join(published.destination,'bin/oox');
   const canary=Buffer.from(`#!/bin/sh\n: > '${marker}'\nexit 77\n`),repinned=structuredClone(value);
   const record=repinned.files.find(r=>r.path==='bin/oox');record.bytes=canary.length;record.sha256=hash(canary);
   const repinnedBytes=Buffer.from(JSON.stringify(repinned));writeFileSync(launcher,canary);writeFileSync(join(published.destination,'manifest.json'),repinnedBytes);
   checkStandalone({expectedPins:[hash(repinnedBytes),pins[1],pins[2]]});assert.equal(existsSync(marker),false);
   writeFileSync(launcher,payloads.get('bin/oox'));writeFileSync(join(published.destination,'manifest.json'),published.manifest);
   renameSync(join(toolDirectory,'program'),join(toolDirectory,'real-program'));
   writeFileSync(join(toolDirectory,'program'),`#!/bin/sh\n'${join(toolDirectory,'real-program')}' "$@" || exit $?\ncase " $* " in *' verify-evidence '*) /bin/chmod 700 '${body}' ;; esac\n`,{mode:0o700});
   checkStandalone({accepted:false});chmodSync(body,0o755);unlinkSync(join(toolDirectory,'program'));renameSync(join(toolDirectory,'real-program'),join(toolDirectory,'program'));
   if(!sanitized){
    const builtTool=join(scratch,'pipeline-built-verifier');
    run('/bin/sh',[join(root,'scripts/build-native-staged-image-verifier.sh'),published.destination,builtTool]);
    checkStandalone({directory:builtTool});
    const selectedReport=JSON.parse(run(process.execPath,[join(root,'scripts/native-pipeline-launcher-smoke.mjs'),'--selected-image',published.destination,join(builtTool,'oox-staged-verify'),...pins]));
    // The selected image also runs the five nested source refusals and
    // the parent path and integer refusals. Only the local fallback test is skipped.
    assert.equal(selectedReport.repositorySelected,true);assert.equal(selectedReport.checks,17);assert.equal(selectedReport.productionAccepted,false);
    repositorySelectionChecks=selectedReport.checks;checks+=repositorySelectionChecks;
   }
  }
  const receiptPin=saved?.receiptSha256??'a'.repeat(64),inventoryPin=saved?.compilerInventorySha256??'b'.repeat(64);
  const evidence=saved?JSON.parse(saved.bootstrapEvidence):{formatVersion:1,kind:'objective-oxide-staged-bootstrap',platform:process.platform,architecture:process.arch,buildReceiptSha256:receiptPin,compilerInventorySha256:inventoryPin,stages:4,checks:84,secondGenerationExecuted:true,exactReproduction:true,physicalResourceAcceptance:false,producerAuthenticated:false,installed:false,deployed:false,imageExported:false,productionAccepted:false};
  let evidenceChecks=0;
  function checkEvidence(value,diagnostic,{receipt=receiptPin,inventory=inventoryPin}={}){
   writeFileSync(manifestPath,typeof value==='string'?value:JSON.stringify(value));
   const actual=run(binary,[...base,'--config','mode','evidence','--config','receipt',receipt,'--config','inventory',inventory],env);
   assert.equal(actual.toString(),diagnostic+'\n');checks++;evidenceChecks++;
  }
  checkEvidence(evidence,'');checkEvidence('{','invalid staged evidence JSON');checkEvidence({},'invalid staged evidence schema');
  for(const key of Object.keys(evidence)){const value=structuredClone(evidence);delete value[key];checkEvidence(value,'invalid staged evidence schema');}
  for(const key of ['secondGenerationExecuted','exactReproduction'])checkEvidence({...evidence,[key]:false},'incomplete staged bootstrap proof');
  for(const key of ['physicalResourceAcceptance','producerAuthenticated','installed','deployed','imageExported','productionAccepted'])checkEvidence({...evidence,[key]:true},'invalid staged acceptance claim');
  for(const [key,value,diagnostic]of [['formatVersion','1','invalid staged evidence version'],['kind','wrong','invalid staged evidence kind'],['platform','wrong','staged evidence platform mismatch'],['architecture','wrong','staged evidence architecture mismatch'],['buildReceiptSha256','0'.repeat(64),'staged evidence receipt mismatch'],['compilerInventorySha256','0'.repeat(64),'staged evidence inventory mismatch'],['stages','4','invalid staged evidence stage count'],['checks',83,'invalid staged evidence check count']])checkEvidence({...evidence,[key]:value},diagnostic);
  checkEvidence(JSON.stringify(evidence).replace('"stages":4','"stages":4,"stages":4'),'invalid staged evidence JSON');
  checkEvidence({...evidence,extra:true},'invalid staged evidence schema');
  checkEvidence(evidence,'invalid staged receipt pin',{receipt:'invalid'});checkEvidence(evidence,'invalid staged inventory pin',{inventory:'invalid'});
  results.push({sanitized,checks,requiredFiles:32,missingGrantRefusals:32,selectedFileAcceptanceChecks:32,selectedFileMissingGrantRefusals:32,coordinatedNativeVerifications:32,coordinatedRetainedBytes:coordinated.retainedBytes,coordinatorRetainedByteLimit:coordinated.retainedByteLimit,actualCompilerPayloadChecks,actualCompilerPayloadRetainedBytes,imageSnapshotAdmissionChecks,imagePublicationChecks,evidenceChecks,completeMetadataRequiredForSelectedFile:true,legacyProfilePreserved:true,recoveryAfterRefusal:true,startupSnapshotBoundaryChecks:2,sharedSourceAssetByteLimit:8388608});
  results[results.length-1].standaloneVerifierChecks=standaloneChecks;
  results[results.length-1].repositorySelectionChecks=repositorySelectionChecks;
 }
 let localBuild=null;if(saved){const again=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});assert.equal(again.compilerPayloadBytes,saved.compilerPayloadBytes);assert.ok(again.bootstrapEvidence.equals(saved.bootstrapEvidence));localBuild={receiptSha256:saved.receiptSha256,compilerInventorySha256:saved.compilerInventorySha256,compilerPayloadFiles:30,compilerPayloadBytes:saved.compilerPayloadBytes,currentCompilerSourcesVerified:true,localStagePermissionsVerified:true,stagedEvidenceSemanticsVerified:true,realLauncherIncluded:true,fixtureSlots:[]};}
 console.log(JSON.stringify({kind:'native-pipeline-inventory-smoke',formatVersion:1,results,localBuild,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),verifierBytecodeSha256:hash(ir),verifierCSha256:hash(c),languageOwnedVerification:true,pinnedManifestDigest:true,exactInventoryAndSizes:true,immutableExplicitSnapshots:true,actualImageVerified:false,imageSnapshotsVerified:saved!==null,executablePermissionsVerified:saved!==null,stagedBootstrapEvidencePolicyVerified:true,bootstrapEvidenceSemanticsVerified:saved!==null,signaturesVerified:false,publicCommandMigrated:false,productionAccepted:false,installed:false,deployed:false,imageExported:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
