import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdtempSync,mkdirSync,rmSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {systemCompiler} from './native-system-compiler.mjs';

assert.equal(process.argv.length,2,'usage: native-source-transfer-smoke.mjs');
const root=fileURLToPath(new URL('..',import.meta.url));
const paths=['build/native-compiler.c','build/native-driver.c','build/bytecode/ooxc.oox.ooxbc','compiler/ooxc.oox','runtime/native-c.oox','runtime/native-driver.oox','runtime/json-string-codec.oox','scripts/native-source-transfer-smoke.mjs'];
const inputs=new Map(paths.map(p=>[p,readFileSync(join(root,p))]));
const sha=b=>createHash('sha256').update(b).digest('hex');
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
const scratch=mkdtempSync(join(tmpdir(),'oxide-native-source-transfer-'));
function run(command,args){verify();const r=spawnSync(command,args,{cwd:scratch,env:{},timeout:170000,maxBuffer:4194304});verify();assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
function build(name,c){const source=join(scratch,name+'.c'),binary=join(scratch,name);writeFileSync(source,c);run(systemCompiler(),['-std=c11','-O2',...(process.platform==='linux'?['-B/usr/bin/']:[]),source,'-o',binary,...(process.platform==='linux'&&c.includes(Buffer.from('#define OOX_LINK_CRYPTO 1\n'))?['-lcrypto']:[])]);return binary;}
try{
 const compiler=build('compiler',inputs.get('build/native-compiler.c')),backend=build('backend',inputs.get('build/native-driver.c'));
 const source=join(scratch,'compiler.oox');writeFileSync(source,inputs.get('compiler/ooxc.oox'));
 const reproduced=run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','compiler/ooxc.oox','--source','compiler/ooxc.oox',source]);
 assert.ok(reproduced.equals(Buffer.concat([inputs.get('build/bytecode/ooxc.oox.ooxbc'),Buffer.from('\n')])),'current compiler IR self reproduction');
 const reference=join(scratch,'compiler.ooxbc');writeFileSync(reference,reproduced);
 assert.ok(run(backend,['--resource-profile','compiler','--config','native.input','input.ooxbc','--source','input.ooxbc',reference]).equals(inputs.get('build/native-compiler.c')),'current compiler C reproduction');
 function program(name,text){
  const input=join(scratch,name+'.oox');writeFileSync(input,text);
  const ir=run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input',name+'.oox','--source',name+'.oox',input]);
  assert.ok(ir.toString().startsWith('oox-bytecode 1\n'),ir.toString());assert.match(ir.toString(),/capability filesystem\n/);
  const artifact=join(scratch,name+'.ooxbc');writeFileSync(artifact,ir);
  const c=run(backend,['--resource-profile','compiler','--config','native.input','input.ooxbc','--source','input.ooxbc',artifact]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());
  return {binary:build(name,c),sourceSha256:sha(text),bytecodeSha256:sha(ir),cSha256:sha(c)};
 }
 const child=program('child','fn main() { let capture = Directory.captureSource("forwarded", "source.oox"); println([capture string: "text"]); }');
 const parent=program('parent',`fn main() -> String {
  let args = Json.array();
  let child = Process.runTextWithSourceDirectory("child", args, "work", 1000, 4096, "project", "forwarded");
  if String.equals(Number.toString([child number: "exitCode"]), "0") {} else { Runtime.fail("source transfer child refused"); }
  if String.equals(Number.toString([child number: "signal"]), "0") {} else { Runtime.fail("source transfer child signaled"); }
  if [child bool: "timedOut"] { Runtime.fail("source transfer child timed out"); }
  if String.equals(Number.toString([child number: "cancelledSignal"]), "0") {} else { Runtime.fail("source transfer child cancelled"); }
  if String.isEmpty([child string: "stderr"]) {} else { Runtime.fail("source transfer child diagnostics"); }
  let result = [child string: "stdout"]; println(String.concat(result, "")); return result;
 }`);
 const project=join(scratch,'project'),work=join(scratch,'work');mkdirSync(project,{mode:0o700});mkdirSync(work,{mode:0o700});
 const text='descriptor-bound-é雪';writeFileSync(join(project,'source.oox'),text);writeFileSync(join(work,'source.oox'),'wrong working directory');
 const output=run(parent.binary,['--source-directory','project',project,'--execute','child',child.binary,'--process-directory','work',work]);
 assert.equal(output.toString(),text+'\n\n');
 console.log(JSON.stringify({kind:'native-source-transfer-smoke',formatVersion:1,platform:process.platform,architecture:process.arch,nativeCompilerUsed:true,nativeBackendUsed:true,exactCurrentCompilerArtifact:true,exactCurrentCompilerC:true,actualSourceDirectoryDescriptorForwarded:true,projectOutsideChildWorkingDirectory:true,sourceRootPathForwarded:false,environment:'empty',workingDirectory:'isolated',rustLauncherInvoked:false,parent:{sourceSha256:parent.sourceSha256,bytecodeSha256:parent.bytecodeSha256,cSha256:parent.cSha256},child:{sourceSha256:child.sourceSha256,bytecodeSha256:child.bytecodeSha256,cSha256:child.cSha256},inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,sha(b)])),fullStagedCompilerSelfReproductionAccepted:false,publicPipelineIntegrated:false,defaultRustHostRemoved:false,physicalResourceAcceptance:false,productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
