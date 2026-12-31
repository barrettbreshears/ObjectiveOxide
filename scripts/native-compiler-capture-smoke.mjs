import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdtempSync,mkdirSync,rmSync,existsSync,symlinkSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {compilerToolPrefix,systemCompiler} from './native-system-compiler.mjs';

assert.equal(process.argv.length,2,'usage: native-compiler-capture-smoke.mjs');
const root=fileURLToPath(new URL('..',import.meta.url));
const paths=['oox-compiler-capture.oox','oox-compiler-body.oox','oox-captured-compiler.oox','oox-captured-bytecode.oox','oox-source-collector.oox','compiler/ooxc.oox','runtime/import-graph.oox','runtime/source-path.oox','runtime/source-syntax.oox','runtime/json-string-codec.oox','runtime/json-syntax-parser.oox','runtime/compiler-stage-receipt.oox'];
const inputs=new Map([...paths,'oox.pkg','scripts/native-compiler-capture-smoke.mjs','build/native-compiler.c','build/native-driver.c'].map(p=>[p,readFileSync(join(root,p))]));
const sha=b=>createHash('sha256').update(b).digest('hex');
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
const scratch=mkdtempSync(join(tmpdir(),'oxide-compiler-capture-'));
function invoke(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(command,args,env={}){const r=invoke(command,args,env);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
function project(name,files){const directory=join(scratch,name);mkdirSync(directory,{mode:0o700});for(const[p,b]of Object.entries(files)){mkdirSync(dirname(join(directory,p)),{recursive:true,mode:0o700});writeFileSync(join(directory,p),b,{mode:0o600});}return directory;}
function grants(directory,files){return Object.keys(files).flatMap(p=>['--source',p,join(directory,p)]);}
function build(name,c,sanitized=false){const path=join(scratch,name+'.c'),binary=join(scratch,name);writeFileSync(path,c);run(systemCompiler(),['-std=c11',...compilerToolPrefix(),sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),path,'-o',binary,...(process.platform==='linux'&&c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])]);return binary;}
try{
 const seed=build('seed',inputs.get('build/native-compiler.c')),emitter=build('emitter',inputs.get('build/native-driver.c'));
 const files=Object.fromEntries(paths.map(p=>[p,inputs.get(p)])),sources=project('sources',files);
 const compile=(entry,directory,files)=>run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input',entry,...grants(directory,files)]);
 const ir=compile('oox-compiler-capture.oox',sources,files);assert.ok(ir.toString().startsWith('oox-bytecode 1\n'),ir.toString());
 const lower=(name,ir)=>{const path=join(scratch,name+'.ooxbc');writeFileSync(path,ir);const c=run(emitter,['--resource-profile','compiler','--config','native.input','input.ooxbc','--source','input.ooxbc',path]);assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());return c;};
 const c=lower('capture',ir);
 const driver=inputs.get('oox-compiler-body.oox');
 const bodyFiles={'oox-compiler-body.oox':driver,'oox-captured-bytecode.oox':inputs.get('oox-captured-bytecode.oox'),'compiler/ooxc.oox':inputs.get('compiler/ooxc.oox'),'runtime/compiler-stage-receipt.oox':inputs.get('runtime/compiler-stage-receipt.oox'),'runtime/json-syntax-parser.oox':inputs.get('runtime/json-syntax-parser.oox'),'runtime/json-string-codec.oox':inputs.get('runtime/json-string-codec.oox')};
 const bodyProject=project('body',bodyFiles),bodyIR=compile('oox-compiler-body.oox',bodyProject,bodyFiles);
 assert.ok(bodyIR.toString().startsWith('oox-bytecode 1\n'),bodyIR.toString());
 assert.ok(!/^class (SourceSyntax|NativeSourceCollector|CapturedCompiler)$/m.test(bodyIR.toString()),'body stage must not embed source admission');
 const bodyC=lower('body',bodyIR);
 const fixtures=[
  {name:'hello',files:{'main.oox':'fn main() { println("captured stage"); }\n'}},
  {name:'diamond',files:{'main.oox':'import "lib/left.oox"; import "lib/shared.oox";\nfn main() { println(left()); }\n','lib/left.oox':'import "shared.oox";\nfn left() -> String { return shared(); }\nfn main() {}\n','lib/shared.oox':'fn shared() -> String { return "é雪"; }\n'}},
  {name:'semantic-error',files:{'main.oox':'fn main() { if 1 {} }'}},
  {name:'only-main',files:{'main.oox':'import "lib.oox";\r\nfn main() {}\r\n','lib.oox':'fn main() { println("removed"); }\r\n'}},
  {name:'indented',files:{'main.oox':' fn main() {}'}},
  {name:'unicode-entry',entry:'é雪.oox',files:{'é雪.oox':'fn main() { println("unicode entry"); }'}},
 ].map(test=>({...test,directory:project(test.name,test.files)}));
 const expected=fixtures.map(test=>compile(test.entry??'main.oox',test.directory,test.files));
 const malformed=project('malformed',{'main.oox':'import "missing.oox"; fn main() { let x = ; }'});
 const malformedChild=project('malformed-child',{'main.oox':'import "good.oox"; import "bad.oox"; fn main() {}','good.oox':'fn good() {}','bad.oox':'fn bad() { let x = ; }'});
 const large=project('large',{'main.oox':' fn '+ 'a'.repeat(2100000)+'() {}'});
 let sequence=0;
 function capture(binary,directory,entry,env,roles=['lexical','discovery','debug'],diagnostics=false){
  const work=project('output-'+sequence++,{});
  const args=['--resource-profile','compiler','--config','collector.entry',entry,'--source-directory','project',directory,...roles.flatMap(r=>['--output','compiler.capture.'+r,join(work,r)])];
  if(diagnostics)args.push('--config','compiler.capture.diagnostics','1');
  const result=invoke(binary,args,env);return {...result,work};
 }
 function admitted(result,entry,files){
  assert.equal(result.status,0,result.stderr.toString());assert.equal(result.stderr.length,0);
  const receipt=JSON.parse(result.stdout.toString());assert.equal(receipt.kind,'oox-compiler-capture');assert.equal(receipt.formatVersion,1);assert.equal(receipt.entry,entry);
  const artifacts={};for(const role of ['lexical','discovery','debug']){const b=readFileSync(join(result.work,role));assert.equal(receipt[role+'Bytes'],b.length);assert.equal(receipt[role+'Sha256'],sha(b));artifacts[role]=b;}
  let digest=sha('oox-compiler-source-graph 1\n');for(const path of artifacts.discovery.toString().trimEnd().split('\n')){assert.ok(Object.hasOwn(files,path));digest=sha(digest+'\n'+path+'\n'+sha(files[path])+'\n');}assert.equal(receipt.sourceGraphSha256,digest);
  assert.ok(result.stdout.length<65536,'receipt must not transport compiler tokens');return {receipt,artifacts,work:result.work};
 }
 function body(binary,capture,entry,env,overrides={}){
  const receipt={...capture.receipt};for(const[role,digest]of Object.entries(overrides))receipt[role+'Sha256']=digest;
  const file=join(capture.work,'receipt');writeFileSync(file,JSON.stringify(receipt)+'\n');
  return invoke(binary,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input',entry,'--artifact','compiler.capture.receipt',file,...['lexical','discovery','debug'].flatMap(role=>['--artifact','compiler.capture.'+role,join(capture.work,role)])],env);
 }
 const results=[];
 for(const sanitized of [false,true]){
  const binary=build(sanitized?'capture-sanitized':'capture',c,sanitized),bodyBinary=build(sanitized?'body-executor-sanitized':'body-executor',bodyC,sanitized);
  const env=sanitized?{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}:{};let checks=0;
  for(let i=0;i<fixtures.length;i++){
   const test=fixtures[i],entry=test.entry??'main.oox',prepared=admitted(capture(binary,test.directory,entry,env),entry,test.files);checks++;
   writeFileSync(join(test.directory,entry),'not source after capture');
   try{
    const result=body(bodyBinary,prepared,entry,env);
    assert.equal(result.status,0,result.stderr.toString());assert.equal(result.stderr.length,0);
    if(test.name==='semantic-error'){
     assert.equal(expected[i].toString(),'compiler-error\nif condition expects Bool but got Number\n');
     assert.equal(result.stdout.toString(),'compiler-error\ntype mismatch: expected `Bool`, got `Number`\n');
    }else{
     assert.ok(result.stdout.equals(expected[i]),'complete prepared body parity: '+test.name);
    }
    checks++;
   }finally{writeFileSync(join(test.directory,entry),test.files[entry]);}
   for(const role of ['lexical','discovery','debug']){const result=body(bodyBinary,prepared,entry,env,{[role]:'0'.repeat(64)});assert.equal(result.status,1);assert.equal(result.stdout.length,0);assert.equal(result.stderr.toString(),'native-error: invalid compiler capture receipt\n');checks++;}
   if(test.name==='indented'){
    assert.equal(prepared.artifacts.debug.length,0);
    const missing={...prepared.receipt};delete missing.debugBytes;
    const extra={...prepared.receipt,unexpected:'PRIVATE_CAPTURE_CANARY'};
    const good=JSON.stringify(prepared.receipt);
    for(const raw of [JSON.stringify(missing)+'\n',JSON.stringify(extra)+'\n',good,good.slice(0,-1)+',"debugBytes":0}\n',JSON.stringify(prepared.receipt,null,2)+'\n']){
     const file=join(prepared.work,'bad-receipt');writeFileSync(file,raw);
     const result=invoke(bodyBinary,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','main.oox','--artifact','compiler.capture.receipt',file,...['lexical','discovery','debug'].flatMap(role=>['--artifact','compiler.capture.'+role,join(prepared.work,role)])],env);
     assert.equal(result.status,1);assert.equal(result.stdout.length,0);assert.equal(result.stderr.toString(),'native-error: invalid compiler capture receipt\n');checks++;
    }
   }
  }
  const own=admitted(capture(binary,sources,'oox-compiler-capture.oox',env),'oox-compiler-capture.oox',files);checks++;
  const reproduced=body(bodyBinary,own,'oox-compiler-capture.oox',env);assert.equal(reproduced.status,0,reproduced.stderr.toString());assert.equal(reproduced.stderr.length,0);assert.ok(reproduced.stdout.equals(ir),'capture stage exact prepared self reproduction');checks++;
  const receiver=admitted(capture(binary,bodyProject,'oox-compiler-body.oox',env),'oox-compiler-body.oox',bodyFiles);checks++;
  const receiverReproduced=body(bodyBinary,receiver,'oox-compiler-body.oox',env);assert.equal(receiverReproduced.status,0,receiverReproduced.stderr.toString());assert.equal(receiverReproduced.stderr.length,0);assert.ok(receiverReproduced.stdout.equals(bodyIR),'production body stage exact prepared self reproduction');checks++;
  const publication=admitted(capture(binary,fixtures[0].directory,'main.oox',env),'main.oox',fixtures[0].files);
  const receiptFile=join(publication.work,'receipt');writeFileSync(receiptFile,JSON.stringify(publication.receipt)+'\n');
  const bodyArgs=['--resource-profile','compiler','--config','compiler.mode','publish','--config','compiler.input','main.oox','--artifact','compiler.capture.receipt',receiptFile,...['lexical','discovery','debug'].flatMap(role=>['--artifact','compiler.capture.'+role,join(publication.work,role)])];
  const destination=join(publication.work,'body.ooxbc');
  const published=run(bodyBinary,[...bodyArgs,'--output','compiler.body.bytecode',destination],env);
  const acknowledgement=JSON.parse(published.toString()),publishedBody=readFileSync(destination);
  assert.deepEqual(acknowledgement,{kind:'oox-compiler-body',formatVersion:1,entry:'main.oox',sha256:sha(publishedBody),bytes:publishedBody.length});
  assert.ok(Buffer.concat([publishedBody,Buffer.from('\n')]).equals(expected[0]));checks++;
  const deniedBody=invoke(bodyBinary,bodyArgs,env);assert.equal(deniedBody.status,1);assert.equal(deniedBody.stdout.length,0);assert.equal(deniedBody.stderr.toString(),'native-error: compiler body publication not acknowledged\n');checks++;
  const badMode=invoke(bodyBinary,bodyArgs.map(a=>a==='publish'?'unsupported':a),env);assert.equal(badMode.status,1);assert.equal(badMode.stdout.length,0);assert.equal(badMode.stderr.toString(),'native-error: unsupported compiler body mode\n');checks++;
  const semantic=admitted(capture(binary,fixtures[2].directory,'main.oox',env),'main.oox',fixtures[2].files);
  writeFileSync(receiptFile,JSON.stringify(semantic.receipt)+'\n');
  const semanticArgs=bodyArgs.map(a=>a===join(publication.work,'lexical')?join(semantic.work,'lexical'):a===join(publication.work,'discovery')?join(semantic.work,'discovery'):a===join(publication.work,'debug')?join(semantic.work,'debug'):a);
  const failedDestination=join(semantic.work,'failed.ooxbc');
  const semanticResult=invoke(bodyBinary,[...semanticArgs,'--output','compiler.body.bytecode',failedDestination],env);
  assert.equal(semanticResult.status,1);assert.equal(semanticResult.stdout.length,0);assert.equal(semanticResult.stderr.toString(),'native-error: compiler body compilation failed\n');assert.ok(!existsSync(failedDestination));checks++;
  const big=admitted(capture(binary,large,'main.oox',env),'main.oox',{'main.oox':' fn '+'a'.repeat(2100000)+'() {}'});assert.ok(big.artifacts.lexical.length>2097152);assert.ok(big.artifacts.lexical.length<8388608);checks++;
  for(const directory of [malformed,malformedChild]){const bad=capture(binary,directory,'main.oox',env);assert.equal(bad.status,1);assert.equal(bad.stdout.length,0);assert.equal(bad.stderr.toString(),'native-error: expected expression\n');for(const r of ['lexical','discovery','debug'])assert.ok(!existsSync(join(bad.work,r)));checks++;}
  for (const [directory, path] of [[malformed, 'main.oox'], [malformedChild, 'bad.oox']]) {
    const result = capture(binary, directory, 'main.oox', env, undefined, true);
    const column = readFileSync(join(directory, path), 'utf8').lastIndexOf(';') + 1;
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stderr.length, 0);
    const report = {column, line: 1, message: 'expected expression', path, token: ''};
    assert.equal(result.stdout.toString(), 'oox-source-diagnostic 1\n' + JSON.stringify(report) + '\n');
    for (const role of ['lexical', 'discovery', 'debug']) assert.ok(!existsSync(join(result.work, role)));
    checks++;
  }
  const graph = project('diagnostics-' + sequence++, {
    'main.oox': 'import "dir/lib.oox"; fn main() {}',
    'dir/lib.oox': 'import "absent/other.oox"; fn helper() {}',
  });
  function refusal(report) {
    const result = capture(binary, graph, 'main.oox', env, undefined, true);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stderr.length, 0);
    assert.equal(result.stdout.toString(), 'oox-source-diagnostic 1\n' + JSON.stringify(report) + '\n');
    for (const role of ['lexical', 'discovery', 'debug']) assert.ok(!existsSync(join(result.work, role)));
    checks++;
  }
  refusal({message: 'missing import', path: 'dir/lib.oox', token: 'absent/other.oox'});
  const nested = join(graph, 'dir/lib.oox');
  const prefix = Buffer.from('// 雪🦀\r\n');
  for (const [bytes, length] of [
    [[0xff], 1], [[0xc0, 0x80], 1], [[0xe0, 0x9f, 0x80], 1], [[0xed, 0xa0, 0x80], 1],
    [[0xf0, 0x8f, 0xbf, 0xbf], 1], [[0xf4, 0x90, 0x80, 0x80], 1], [[0xe2, 0x82, 0x20], 2],
    [[0xf0, 0x90, 0x80, 0x20], 3], [[0xe2, 0x20], 1], [[0xc2], 0], [[0xf0, 0x90, 0x80], 0],
  ]) {
    writeFileSync(nested, Buffer.concat([prefix, Buffer.from(bytes)]));
    refusal({length, message: 'invalid UTF-8', offset: prefix.length, path: 'dir/lib.oox'});
  }
  rmSync(nested);
  symlinkSync(join(graph, 'absent'), nested);
  const link = capture(binary, graph, 'main.oox', env, undefined, true);
  assert.equal(link.status, 1);
  assert.equal(link.stdout.length, 0);
  assert.equal(link.stderr.toString(), 'native-error: source directory entry open failed\n');
  for (const role of ['lexical', 'discovery', 'debug']) assert.ok(!existsSync(join(link.work, role)));
  checks++;
  for(const roles of [[],['lexical'],['lexical','discovery']]){const denied=capture(binary,fixtures[0].directory,'main.oox',env,roles);assert.equal(denied.status,1);assert.equal(denied.stdout.length,0);assert.equal(denied.stderr.toString(),'native-error: compiler capture publication not acknowledged\n');checks++;}
  const work=project('symlink-'+sequence++,{}),outside=join(work,'outside');writeFileSync(outside,'unchanged');symlinkSync(outside,join(work,'lexical'));
  const refused=invoke(binary,['--resource-profile','compiler','--config','collector.entry','main.oox','--source-directory','project',fixtures[0].directory,'--output','compiler.capture.lexical',join(work,'lexical')],env);assert.equal(refused.status,1);assert.equal(refused.stdout.length,0);assert.equal(readFileSync(outside,'utf8'),'unchanged');checks++;
  // Successful artifacts match byte for byte. T29 intentionally uses the reference diagnostic.
  results.push({sanitized,checks,completeLegacyOutputParity:false,immutableCapturedInputs:true,requiredCaptureStageSelfReproduction:true,requiredBodyStageSelfReproduction:true,receiptValidationLanguageOwned:true,largeLexicalBytes:big.artifacts.lexical.length,bodyStageEmbedsSourceAdmission:false,unchangedResourceProfile:true});
 }
 console.log(JSON.stringify({kind:'native-compiler-capture-smoke',formatVersion:1,results,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),captureBytecodeSha256:sha(ir),captureCSha256:sha(c),bodyProgramSha256:sha(driver),bodyBytecodeSha256:sha(bodyIR),bodyCSha256:sha(bodyC),bodyDriverIsTestFixture:false,explicitArtifactSnapshots:true,productionBodyEntryExecuted:true,bodyArtifactPublicationVerified:true,fullStagedCompilerSelfReproductionAccepted:false,defaultCommandMigrated:false,productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
