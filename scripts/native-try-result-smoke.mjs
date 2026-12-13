import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,readFileSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {systemCompiler} from './native-system-compiler.mjs';
import {checkedNativeSmokeResult} from './native-smoke-result.mjs';

assert.equal(process.argv.length,2,'usage: native-try-result-smoke.mjs');
const root=fileURLToPath(new URL('..',import.meta.url));
const scratch=mkdtempSync(join(tmpdir(),'oxide-captured-compiler-'));
const hash=b=>createHash('sha256').update(b).digest('hex');
const sourcePaths=['oox-captured-compiler.oox','compiler/ooxc.oox','oox-source-collector.oox',
  'runtime/import-graph.oox','runtime/json-string-codec.oox','runtime/source-path.oox','runtime/source-syntax.oox',
  'runtime/native-driver.oox','runtime/native-c.oox'];
const inputs=new Map(['build/native-compiler.c','build/native-driver.c',...sourcePaths].map(p=>[p,readFileSync(join(root,p))]));
const diagnostics={ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'};
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
function invoke(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:2097152});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(command,args,env={}){return checkedNativeSmokeResult(command,args,invoke(command,args,env));}
function build(name,c,sanitized=false){const source=join(scratch,name+'.c'),binary=join(scratch,name);writeFileSync(source,c);run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),...(process.platform==='linux'?['-B/usr/bin/']:[]),source,'-o',binary,...(process.platform==='linux'&&c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])]);return binary;}
function project(name,files){const directory=join(scratch,name);mkdirSync(directory,{mode:0o700});for(const[p,b]of Object.entries(files)){mkdirSync(dirname(join(directory,p)),{recursive:true,mode:0o700});writeFileSync(join(directory,p),b,{mode:0o600});}return directory;}
function sourceGrants(directory,files){return Object.keys(files).flatMap(p=>['--source',p,join(directory,p)]);}
try{
  const reference=build('reference',inputs.get('build/native-compiler.c'));
  const backend=build('backend',inputs.get('build/native-driver.c'));
  const snapshots=project('program',Object.fromEntries(sourcePaths.map(p=>[p,inputs.get(p)])));
  const compilerArgs=['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','compiler/ooxc.oox','--source','compiler/ooxc.oox',join(snapshots,'compiler/ooxc.oox')];
  const compilerArtifact=run(reference,compilerArgs);
  assert.ok(compilerArtifact.toString().startsWith('oox-bytecode 1\n'));
  const compilerBytecode=join(scratch,'compiler.ooxbc');writeFileSync(compilerBytecode,compilerArtifact);
  const compilerC=run(backend,['--resource-profile','compiler','--config','native.input','compiler.ooxbc','--source','compiler.ooxbc',compilerBytecode]);
  const seed=build('current-compiler',compilerC);
  assert.ok(run(seed,compilerArgs).equals(compilerArtifact),'current compiler self-reproduction differs');
  const driverSource=['runtime/native-driver.oox','runtime/native-c.oox','runtime/json-string-codec.oox'];
  const driverArtifact=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input',driverSource[0],...driverSource.flatMap(p=>['--source',p,join(snapshots,p)])]);
  assert.ok(driverArtifact.toString().startsWith('oox-bytecode 1\n'),driverArtifact.toString());
  const driverBytecode=join(scratch,'current-driver.ooxbc');writeFileSync(driverBytecode,driverArtifact);
  const driverC=run(backend,['--resource-profile','compiler','--config','native.input','current-driver.ooxbc','--source','current-driver.ooxbc',driverBytecode]);
  assert.ok(driverC.toString().startsWith('#define _POSIX_C_SOURCE'),driverC.toString());
  const currentBackend=build('current-backend',driverC);
  const regeneratedDriverC=run(currentBackend,['--resource-profile','compiler','--config','native.input','current-driver.ooxbc','--source','current-driver.ooxbc',driverBytecode]);
  assert.ok(regeneratedDriverC.toString().startsWith('#define _POSIX_C_SOURCE'),regeneratedDriverC.toString());
  const regeneratedBackend=build('regenerated-backend',regeneratedDriverC);
  assert.ok(run(regeneratedBackend,['--resource-profile','compiler','--config','native.input','current-driver.ooxbc','--source','current-driver.ooxbc',driverBytecode]).equals(regeneratedDriverC),'current backend C self-reproduction differs');
  const regeneratedCompilerC=run(currentBackend,['--resource-profile','compiler','--config','native.input','compiler.ooxbc','--source','compiler.ooxbc',compilerBytecode]);
  assert.ok(run(regeneratedBackend,['--resource-profile','compiler','--config','native.input','compiler.ooxbc','--source','compiler.ooxbc',compilerBytecode]).equals(regeneratedCompilerC),'compiler C differs between current backend generations');
  const trySource='class Box { msg value -> Result<Number, String> { return Result.ok(3); } msg failure -> Result<Number, String> { return Result.err("failure"); } } fn local(x: Result<Number, String>) -> Result<Number, String> { let n = try x; return Result.ok(n); } fn direct() -> Result<Number, String> { let n = try Result.ok(7); return Result.ok(n); } fn directError() -> Result<Number, String> { let n = try Result.err("failure"); return Result.ok(n); } fn message(b: Box) -> Result<Number, String> { let n = try [b value]; return Result.ok(n); } fn messageError(b: Box) -> Result<Number, String> { let n = try [b failure]; return Result.ok(n); } fn main() { let a = Result.ok(9); let b = Result.err("failure"); let x = local(a); let y = local(b); let d = direct(); let e = directError(); let box = Box; let m = message(box); let f = messageError(box); println([x valueOr: 0]); println([y errorOr: "none"]); println([d valueOr: 0]); println([e errorOr: "none"]); println([m valueOr: 0]); println([f errorOr: "none"]); println([x isOk]); println([y isErr]); println(x); println(y); }';
  const tryFile=join(scratch,'try-fixture.oox');writeFileSync(tryFile,trySource);
  const tryArtifact=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','try-fixture.oox','--source','try-fixture.oox',tryFile]);
  assert.ok(tryArtifact.toString().startsWith('oox-bytecode 1\n'),tryArtifact.toString());
  const tryBytecode=join(scratch,'try-fixture.ooxbc');writeFileSync(tryBytecode,tryArtifact);
  const tryC=run(currentBackend,['--resource-profile','compiler','--config','native.input','try-fixture.ooxbc','--source','try-fixture.ooxbc',tryBytecode]);
  assert.ok(tryC.toString().startsWith('#define _POSIX_C_SOURCE'),tryC.toString());
  const originalC=tryC.toString();
  assert.ok(originalC.includes('int main(int argc,char **argv)'));
  const pressureC=originalC.replace('int main(int argc,char **argv)','int generated_main(int argc,char **argv)')+`
#include <assert.h>
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[5]={0};Frame frame={0};enter(&frame,roots);frame.arity=5;
 if(argc>1&&strcmp(argv[1],"capacity")&&strcmp(argv[1],"overflow")){roots[0]=new_result(val(1,1),0);V args[1]={0};(void)message(roots[0],0,args,0);return 9;}
 if(argc>1){V held[1025]={0};Frame many={0};enter(&many,held);many.arity=1025;
  for(unsigned i=0;i<1024;i++)held[i]=new_result(val(1,i),0);
  if(!strcmp(argv[1],"overflow")){held[1024]=new_result(val(1,1024),0);return 9;}
  held[0]=val(0,0);held[1024]=new_result(val(1,1024),0);collect();
  assert(result_object(held[1024])->fields[0].number==1024);
  assert(result_object(held[1023])->fields[0].number==1023);
  puts("Result capacity and reuse verified");return 0;
 }
 roots[0]=number_text(123456);roots[1]=new_result(roots[0],0);roots[2]=new_result(roots[1],1);
 roots[0]=val(0,0);roots[1]=val(0,0);
 roots[0]=allocate_object(99);object(roots[0])->fields[0]=number_text(987654);
 roots[3]=new_result(roots[0],0);roots[0]=val(0,0);
 for(unsigned i=0;i<1200;i++)roots[4]=new_result(val(1,i),0);
 roots[4]=val(0,0);collect();
 V inner=result_object(roots[2])->fields[0];V text=result_object(inner)->fields[0];
 assert(text.kind==3&&text.length==6&&!memcmp(text.bytes,"123456",6));
 assert(result_object(roots[2])->class_id==1&&result_object(inner)->class_id==0);
 V retained=result_object(roots[3])->fields[0];V objectText=object(retained)->fields[0];
 assert(object(retained)->class_id==99&&objectText.kind==3&&objectText.length==6&&!memcmp(objectText.bytes,"987654",6));
 puts("nested Result payload survives collection");return 0;
}`;
  const signatureCases=[
    {name:'good',argument:'push_number 7\ncall Result.ok 1',ok:true},
    {name:'bad-ok',argument:'push_string "wrong"\ncall Result.ok 1',ok:false},
    {name:'bad-error',argument:'push_number 7\ncall Result.err 1',ok:false},
    {name:'nested-good',type:'Result<Result<Number, String>, String>',argument:'push_number 7\ncall Result.ok 1\ncall Result.ok 1',ok:true},
    {name:'nested-bad',type:'Result<Result<Number, String>, String>',argument:'push_string "wrong"\ncall Result.ok 1\ncall Result.ok 1',ok:false},
    {name:'return-good',returnType:'Result<Number, String>',argument:'push_string "failure"\ncall Result.err 1',ok:true},
    {name:'return-bad',returnType:'Result<Number, String>',argument:'push_number 7\ncall Result.err 1',ok:false},
    {name:'nested-return-bad',returnType:'Result<Number, Result<Number, String>>',argument:'push_string "wrong"\ncall Result.ok 1\ncall Result.err 1',ok:false},
    {name:'try-return-bad',returnType:'Result<Number, String>',argument:'push_number 7\ncall Result.err 1\ntry_unwrap_or_return',ok:false},
  ];
  for(const test of signatureCases){
    const signature=JSON.stringify({parameters:test.returnType?'':test.type??'Result<Number, String>',result:test.returnType??'Unit'});
    const ir=test.returnType?`oox-bytecode 1\nentry main\nfn target\nsignature ${signature}\n${test.argument}\nreturn_value\nend\nfn main\ncall target 0\npop\nend\n`:`oox-bytecode 1\nentry main\nfn target\nsignature ${signature}\nparam ignored\nreturn_unit\nend\nfn main\n${test.argument}\ncall target 1\npop\nend\n`;
    const path=join(scratch,`signature-${test.name}.ooxbc`);writeFileSync(path,ir);
    const c=run(currentBackend,['--resource-profile','compiler','--config','native.input','fixture.ooxbc','--source','fixture.ooxbc',path]);
    assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE'),c.toString());
    for(const sanitized of [false,true]){
      const binary=build(`signature-${test.name}-${sanitized}`,c,sanitized);
      const result=invoke(binary,[],sanitized?diagnostics:{});
      assert.equal(result.status,test.ok?0:1,test.name+': '+result.stderr);
      assert.equal(result.stderr.toString(),test.ok?'':`native-error: Function ${test.returnType?'result':'parameter'} type mismatch\n`);
    }
  }
  for(const type of ['Result<Number>','Result<Number, String','Result<Number, String, Bool>','Result<, String>','Result<Number, >']){
    const ir=`oox-bytecode 1\nentry main\nfn main\nsignature ${JSON.stringify({parameters:'',result:type})}\nreturn_unit\nend\n`;
    const path=join(scratch,'malformed-signature.ooxbc');writeFileSync(path,ir);
    const output=run(currentBackend,['--resource-profile','compiler','--config','native.input','fixture.ooxbc','--source','fixture.ooxbc',path]).toString();
    assert.ok(output.startsWith('compiler-error\n'),`${type}: ${output.slice(0,200)}`);
  }
  for(const target of ['Result.ok','Result.err']){
    for(const arity of [0,2]){
      const ir=`oox-bytecode 1\nentry main\nfn main\ncall ${target} ${arity}\npop\nend\n`;
      const path=join(scratch,'invalid-result-arity.ooxbc');writeFileSync(path,ir);
      const output=run(currentBackend,['--resource-profile','compiler','--config','native.input','fixture.ooxbc','--source','fixture.ooxbc',path]).toString();
      assert.equal(output,`compiler-error\nnative-c: ${target} arity\n`);
    }
  }
  const invalidCases=[
    {name:'try-nonresult',body:'push_number 1\ntry_unwrap_or_return',diagnostic:'expected Result'},
    {name:'isOk-extra',body:'push_number 1\ncall Result.ok 1\npush_number 2\nsend isOk 1',diagnostic:'Result selector arity'},
    {name:'valueOr-missing',body:'push_number 1\ncall Result.ok 1\nsend valueOr: 0',diagnostic:'Result selector arity'},
  ];
  for(const test of invalidCases){
    const ir=`oox-bytecode 1\nentry main\nfn main\n${test.body}\npop\nend\n`;
    const path=join(scratch,`invalid-${test.name}.ooxbc`);writeFileSync(path,ir);
    const c=run(currentBackend,['--resource-profile','compiler','--config','native.input','fixture.ooxbc','--source','fixture.ooxbc',path]);
    assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE'),c.toString());
    for(const sanitized of [false,true]){
      const binary=build(`invalid-${test.name}-${sanitized}`,c,sanitized);
      const result=invoke(binary,[],sanitized?diagnostics:{});
      assert.equal(result.status,1,test.name+': '+result.stderr);
      assert.equal(result.stdout.length,0);assert.equal(result.stderr.toString(),`native-error: ${test.diagnostic}\n`);
    }
  }
  for(const sanitized of [false,true]){
    const tryBinary=build(sanitized?'try-sanitized':'try-normal',tryC,sanitized);
    assert.equal(run(tryBinary,[],sanitized?diagnostics:{}).toString(),'9\nfailure\n7\nfailure\n3\nfailure\ntrue\ntrue\n<Result.ok>\n<Result.err>\n');
    const pressureBinary=build(sanitized?'result-pressure-sanitized':'result-pressure',pressureC,sanitized);
    assert.equal(run(pressureBinary,[],sanitized?diagnostics:{}).toString(),'nested Result payload survives collection\n');
    const refusal=invoke(pressureBinary,['unsupported'],sanitized?diagnostics:{});
    assert.equal(refusal.status,1);assert.equal(refusal.stderr.toString(),'native-error: unsupported Result selector\n');
    assert.equal(run(pressureBinary,['capacity'],sanitized?diagnostics:{}).toString(),'Result capacity and reuse verified\n');
    const overflow=invoke(pressureBinary,['overflow'],sanitized?diagnostics:{});
    assert.equal(overflow.status,1);assert.equal(overflow.stderr.toString(),'native-error: object budget exceeded\n');
  }
  console.log(JSON.stringify({kind:'native-try-result-smoke',formatVersion:1,platform:process.platform,architecture:process.arch,compilerSelfReproduction:true,backendSelfReproduction:true,tryOperandsNativeExecution:true,nestedResultCollectorPressure:true,resultSignatureCases:signatureCases.length,productionAccepted:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
