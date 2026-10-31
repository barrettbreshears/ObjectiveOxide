import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,readFileSync,writeFileSync,rmSync,copyFileSync,chmodSync,existsSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {systemCompiler} from './native-system-compiler.mjs';

assert.equal(process.argv.length,2,'usage: native-staged-compiler-smoke.mjs');
const root=fileURLToPath(new URL('..',import.meta.url));
const scratch=mkdtempSync(join(tmpdir(),'oxide-staged-compiler-'));
const paths=['oox-staged-compiler.oox','oox-captured-compiler.oox','oox-source-collector.oox','compiler/ooxc.oox',
  'runtime/native-compiler-backend.oox','runtime/import-graph.oox','runtime/json-string-codec.oox','runtime/source-path.oox','runtime/source-syntax.oox'];
const backendPaths=['runtime/native-staged-backend.oox','runtime/native-c.oox','runtime/json-string-codec.oox'];
const inputs=new Map([...new Set([...paths,...backendPaths,'oox.pkg','scripts/native-staged-compiler-smoke.mjs','build/native-compiler','build/native-driver','build/native-compiler.c','build/native-driver.c'])].map(p=>[p,readFileSync(join(root,p))]));
const sha=b=>createHash('sha256').update(b).digest('hex');
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
function invoke(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:4194304});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
function run(command,args,env={}){const r=invoke(command,args,env);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
function project(name,files){const directory=join(scratch,name);mkdirSync(directory,{mode:0o700});for(const[p,b]of Object.entries(files)){mkdirSync(dirname(join(directory,p)),{recursive:true,mode:0o700});writeFileSync(join(directory,p),b,{mode:0o600});}return directory;}
function build(name,c,sanitized=false,extra=[]){const source=join(scratch,name+'.c'),binary=join(scratch,name);writeFileSync(source,c);run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),...extra,source,'-o',binary,...(process.platform==='linux'&&c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])]);return binary;}
function sourceGrants(directory,files){return Object.keys(files).flatMap(p=>['--source',p,join(directory,p)]);}
try{
  const seed=join(scratch,'seed'),emitter=join(scratch,'emitter');
  for(const[name,path]of [['seed','build/native-compiler'],['emitter','build/native-driver']]){copyFileSync(join(root,path),join(scratch,name));chmodSync(join(scratch,name),0o700);}
  const sources=project('sources',Object.fromEntries(paths.map(p=>[p,inputs.get(p)])));
  const artifact=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','oox-staged-compiler.oox',...sourceGrants(sources,Object.fromEntries(paths.map(p=>[p,true])))]);
  assert.ok(artifact.toString().startsWith('oox-bytecode 1\n'),artifact.toString());
  assert.ok(!/^class NativeC$/m.test(artifact.toString()),'frontend must not embed the backend');
  const ir=join(scratch,'frontend.ooxbc');writeFileSync(ir,artifact);
  const c=run(emitter,['--resource-profile','compiler','--config','native.input','frontend.ooxbc','--source','frontend.ooxbc',ir]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());
  const backendSources=project('backend-sources',Object.fromEntries(backendPaths.map(p=>[p,inputs.get(p)])));
  const backendArtifact=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','runtime/native-staged-backend.oox',...sourceGrants(backendSources,Object.fromEntries(backendPaths.map(p=>[p,true])))]);
  assert.ok(backendArtifact.toString().startsWith('oox-bytecode 1\n'),backendArtifact.toString());
  const backendIr=join(scratch,'backend.ooxbc');writeFileSync(backendIr,backendArtifact);
  const backendC=run(emitter,['--resource-profile','compiler','--config','native.input','backend.ooxbc','--source','backend.ooxbc',backendIr]);
  assert.ok(backendC.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),backendC.toString());
  const backend=build('backend',backendC);
  const fixtures=[
    {name:'hello',files:{'main.oox':'fn main() { println("staged"); }\n'}},
    {name:'diamond',files:{'main.oox':'import "lib/left.oox"; import "lib/shared.oox";\nfn main() { println(left()); }\n','lib/left.oox':'import "shared.oox";\nfn left() -> String { return shared(); }\nfn main() { println("not-entry"); }\n','lib/shared.oox':'fn shared() -> String { return "é"; }\n'}},
    {name:'semantic-error',files:{'main.oox':'fn main() { println(Number.isPositive("private")); }'},error:true},
  ].map(test=>({...test,directory:project(test.name,test.files)}));
  const expected=fixtures.map(test=>run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','main.oox',...sourceGrants(test.directory,test.files)]));
  const expectedC=expected.slice(0,2).map((bytes,i)=>{const file=join(scratch,'expected-'+i+'.ooxbc');writeFileSync(file,bytes);return run(emitter,['--resource-profile','compiler','--config','native.input','input.ooxbc','--source','input.ooxbc',file]);});
  const malformed=project('malformed',{'main.oox':'import "missing.oox"; fn main() { let x = ; }'});
  const irFile=join(scratch,'input.ooxbc');writeFileSync(irFile,expected[0]);
  const crlfIr=join(scratch,'crlf-input.ooxbc');writeFileSync(crlfIr,expected[0].toString().replaceAll('\n','\r\n'));
  const largeIr=join(scratch,'large-metadata.ooxbc');
  const metadata=('debug main lib/'+('x'.repeat(200))+'.oox 1\n').repeat(20000);
  const largeBytes=Buffer.from(expected[0].toString().replace('entry main\n',metadata+'entry main\n'));
  assert.ok(largeBytes.length>4194304&&largeBytes.length<8388608);writeFileSync(largeIr,largeBytes);
  const invalidIr=join(scratch,'invalid.ooxbc');writeFileSync(invalidIr,'not bytecode\n');
  const badBody=join(scratch,'bad-body.ooxbc');writeFileSync(badBody,'oox-bytecode 1\nmodule broken\nentry main\nfn main\nnot_an_instruction\nend\n');
  const childSource=`#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <signal.h>
#include <fcntl.h>
#include <unistd.h>
#include <time.h>
extern char **environ;
int main(int argc,char **argv){
 if(environ&&environ[0])return 41;
 const char *expected[]={"--resource-profile","compiler","--config","native.input","compiler-input.ooxbc","--source","compiler-input.ooxbc","compiler-input.ooxbc","--config","native.expected_sha256"};
 if(argc!=12)return 42;for(int i=0;i<10;++i)if(strcmp(argv[i+1],expected[i]))return 43;
 if(strlen(argv[11])!=64||strspn(argv[11],"0123456789abcdef")!=64)return 47;
 FILE *input=fopen("compiler-input.ooxbc","rb");if(!input)return 44;char header[16]={0};if(fread(header,1,15,input)!=15||strncmp(header,"oox-bytecode 1\\n",15))return 45;fclose(input);
 FILE *marker=fopen("executed","wb");if(!marker)return 46;fputs("executed",marker);fclose(marker);
 const char *valid="#define _POSIX_C_SOURCE 200809L\\nint main(void){return 0;}\\n";
 if(CASE==1){fputs(valid,stdout);fputs("private-backend-diagnostic",stderr);return 0;}
 if(CASE==2)return 7;
 if(CASE==3){raise(SIGTERM);return 8;}
 if(CASE==4){struct timespec delay={1,0};nanosleep(&delay,0);return 0;}
 if(CASE==5){fputs("compiler-error\\nprivate-backend-diagnostic\\n",stdout);return 0;}
 if(CASE==6){fputs("#define _POSIX_C_SOURCE 200809L\\nint main(void){}",stdout);return 0;}
 if(CASE==7){fputs("#define _POSIX_C_SOURCE 200809L\\nint main(void){}\\r\\n",stdout);return 0;}
 if(CASE==8){for(int i=0;i<2097153;++i)fputc('x',stdout);return 0;}
 fputs(valid,stdout);return 0;
}
`;
  const badBackends=Array.from({length:8},(_,i)=>build('bad-backend-'+(i+1),childSource,false,['-DCASE='+(i+1)]));
  let sequence=0;
  function call(binary,args,{env={},child=backend,publish=true,execute=true,timeout='170000',executionWork}={}){
    const work=project('work-'+sequence++,{});
    const grants=[...(publish?['--output','compiler.lowering.bytecode',join(work,'compiler-input.ooxbc')]:[]),
      ...(execute?['--execute','compiler.lowering.backend',child,'--execute-directory','compiler.lowering.work',executionWork??work]:[])];
    const result=invoke(binary,['--resource-profile','compiler','--config','compiler.backend.timeout',timeout,...args,...grants],env);
    return {...result,work};
  }
  const results=[];
  const selfCaptures=[];
  for(const sanitized of [false,true]){
    const binary=build(sanitized?'frontend-sanitized':'frontend',c,sanitized);
    const env=sanitized?{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}:{};
    let checks=0;
    {
      const self=call(binary,['--config','compiler.mode','bytecode','--config','compiler.input','oox-staged-compiler.oox','--source-directory','project',sources],{env,publish:false,execute:false});
      selfCaptures.push({sanitized,status:self.status,completeArtifactParity:self.stdout.equals(artifact),ordinarySourceGrants:0,requiredForMigration:true,diagnostic:self.stderr.toString()});
      if(self.status===0){assert.equal(self.stderr.length,0);assert.ok(self.stdout.equals(artifact),'captured staged compiler self reproduction differs');}
    }
    for(let i=0;i<fixtures.length;i++){
      const test=fixtures[i],args=['--config','compiler.mode','bytecode','--config','compiler.input','main.oox','--source-directory','project',test.directory];
      const actual=call(binary,args,{env,publish:false,execute:false});assert.equal(actual.status,0,actual.stderr.toString());assert.equal(actual.stderr.length,0);assert.ok(actual.stdout.equals(expected[i]));checks++;
      if(!test.error){const compiled=call(binary,args.map(value=>value==='bytecode'?'compile':value),{env});assert.equal(compiled.status,0,compiled.stderr.toString());assert.equal(compiled.stderr.length,0);assert.ok(compiled.stdout.equals(expectedC[i]),'staged C differs from direct backend');checks++;}
    }
    const lower=['--config','compiler.mode','lower','--config','native.input','input.ooxbc','--source','input.ooxbc',irFile];
    const lowered=call(binary,lower,{env});assert.equal(lowered.status,0,lowered.stderr.toString());assert.equal(lowered.stderr.length,0);assert.ok(lowered.stdout.equals(expectedC[0]));checks++;
    const crlf=call(binary,lower.slice(0,-1).concat(crlfIr),{env});assert.equal(crlf.status,0,crlf.stderr.toString());assert.equal(crlf.stderr.length,0);assert.ok(crlf.stdout.equals(expectedC[0]));checks++;
    const large=call(binary,lower.slice(0,-1).concat(largeIr),{env});assert.equal(large.status,0,large.stderr.toString());assert.equal(large.stderr.length,0);assert.ok(large.stdout.equals(expectedC[0]));checks++;
    const refused=call(binary,['--config','compiler.mode','bytecode','--config','compiler.input','main.oox','--source-directory','project',malformed],{env,publish:false,execute:false});assert.equal(refused.status,0);assert.equal(refused.stderr.length,0);assert.equal(refused.stdout.toString(),'compiler-error\nexpected expression\n');checks++;
    const mode=call(binary,['--config','compiler.mode','invalid','--source-directory','project',fixtures[0].directory],{env,publish:false,execute:false});assert.equal(mode.status,0,mode.stderr.toString());assert.equal(mode.stderr.length,0);assert.equal(mode.stdout.toString(),'compiler-error\nunsupported staged compiler mode\n');checks++;
    function failure(result,message){assert.equal(result.status,1);assert.equal(result.stdout.length,0);assert.ok(result.stderr.toString().includes(message),result.stderr.toString());assert.ok(!result.stderr.toString().includes('private-backend-diagnostic'));checks++;}
    const alternate=project('substituted-'+sequence++,{'compiler-input.ooxbc':expected[0].toString().replace('staged','substituted')});
    failure(call(binary,lower,{env,executionWork:alternate}),'native backend failed');
    const badHeader=call(binary,lower.slice(0,-1).concat(invalidIr),{env});failure(badHeader,'native backend requires bytecode version 1');assert.ok(!existsSync(join(badHeader.work,'compiler-input.ooxbc')));
    failure(call(binary,lower.slice(0,-1).concat(badBody),{env}),'invalid native backend output');
    for(const[timeout]of [['0'],['170001']]){const result=call(binary,lower,{env,timeout});failure(result,'invalid native backend deadline');assert.ok(!existsSync(join(result.work,'compiler-input.ooxbc')));}
    const messages=['native backend diagnostics','native backend failed','native backend signalled','native backend timed out','invalid native backend output','invalid native backend framing','invalid native backend framing','process'];
    for(let i=0;i<badBackends.length;i++)failure(call(binary,lower,{env,child:badBackends[i],timeout:i===3?'20':'170000'}),messages[i]);
    failure(call(binary,lower,{env,publish:false}),'native backend input publication failed');failure(call(binary,lower,{env,execute:false}),'process key not granted');
    results.push({sanitized,checks,sourceCompilationOrdinaryGrants:0,backendExecutedNatively:true,completeBytecodeAndCParity:true,inputDigestBound:true,substitutedWorkingDirectoryRefused:true,diagnosticsRedacted:true,unchangedResourceProfile:true});
  }
  const selfReproductionAccepted=selfCaptures.every(row=>row.status===0&&row.completeArtifactParity);
  console.log(JSON.stringify({kind:'native-staged-compiler-smoke',formatVersion:1,platform:process.platform,architecture:process.arch,results,
    componentChecksPassed:true,selfReproductionAccepted,programBytecodeSha256:sha(artifact),programCSha256:sha(c),backendBytecodeSha256:sha(backendArtifact),backendCSha256:sha(backendC),selfCaptures,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),
    frontendEmbedsCBackend:false,stagedCompilerContractExecuted:true,defaultCommandMigrated:false,imageFormatMigrated:false,
    productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false},null,2));
  if(!selfReproductionAccepted){console.error('staged compiler self-reproduction admission failed');process.exitCode=1;}
}finally{rmSync(scratch,{recursive:true,force:true});}
