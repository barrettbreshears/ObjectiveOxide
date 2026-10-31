import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync, mkdirSync, readFileSync, writeFileSync, statSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {systemCompiler} from './native-system-compiler.mjs';
import {checkedNativeSmokeResult} from './native-smoke-result.mjs';

assert.equal(process.argv.length, 2, 'usage: native-source-directory-smoke.mjs');
const root=fileURLToPath(new URL('..', import.meta.url));
const scratch=mkdtempSync(join(tmpdir(),'oxide-native-source-directory-'));
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const inputs=new Map(['build/native-compiler.c','build/native-driver.c','build/bytecode/ooxc.oox.ooxbc',
  'compiler/ooxc.oox','runtime/native-c.oox','runtime/native-driver.oox','runtime/json-string-codec.oox']
  .map(path=>[path,readFileSync(join(root,path))]));
function verify(){for(const[path,bytes]of inputs)assert.ok(readFileSync(join(root,path)).equals(bytes),`input changed: ${path}`);}
function run(command,args){
  verify();
  const result=spawnSync(command,args,{cwd:scratch,env:{},timeout:170000,maxBuffer:2097152});
  const output=checkedNativeSmokeResult(command,args,result);
  verify();
  return output;
}
function build(name,bytes){
  const source=join(scratch,`${name}.c`),binary=join(scratch,name);
  writeFileSync(source,bytes);
  const crypto=process.platform==='linux'&&bytes.toString().includes('#define OOX_LINK_CRYPTO 1\n');
  run(systemCompiler(),['-std=c11','-O2',...(process.platform==='linux'?['-B/usr/bin/']:[]),source,'-o',binary,...(crypto?['-lcrypto']:[])]);
  return binary;
}
try{
  const compiler=build('compiler',inputs.get('build/native-compiler.c'));
  const backend=build('backend',inputs.get('build/native-driver.c'));
  const compilerSource=join(scratch,'compiler.oox');
  writeFileSync(compilerSource,inputs.get('compiler/ooxc.oox'));
  const reproduced=run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode',
    '--config','compiler.input','compiler/ooxc.oox','--source','compiler/ooxc.oox',compilerSource]);
  // emitBytecode prints the artifact plus one transport newline, as bootstrap admission requires.
  assert.ok(reproduced.equals(Buffer.concat([inputs.get('build/bytecode/ooxc.oox.ooxbc'),Buffer.from('\n')])),'native compiler differs from current source artifact');
  const reference=join(scratch,'compiler.ooxbc');writeFileSync(reference,reproduced);
  const regenerated=run(backend,['--resource-profile','compiler','--config','native.input','compiler.ooxbc',
    '--source','compiler.ooxbc',reference]);
  assert.ok(regenerated.equals(inputs.get('build/native-compiler.c')),'native backend differs from current C reference');
  const program='fn main() { let snapshot = Directory.captureSource("project", "source.oox"); let bounded = Directory.captureSourceBounded("project", "source.oox", 16); println([snapshot string: "text"]); println([bounded number: "bytes"]); println([bounded string: "identity"]); println(String.equals([snapshot string: "text"], [bounded string: "text"])); }\n';
  const input=join(scratch,'reader.oox');writeFileSync(input,program);
  const artifact=run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode',
    '--config','compiler.input','reader.oox','--source','reader.oox',input]);
  assert.ok(artifact.toString().startsWith('oox-bytecode 1\n'));
  assert.match(artifact.toString(),/capability filesystem\n/);
  const bytecode=join(scratch,'reader.ooxbc');writeFileSync(bytecode,artifact);
  const c=run(backend,['--resource-profile','compiler','--config','native.input','reader.ooxbc','--source','reader.ooxbc',bytecode]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
  const binary=build('reader',c),directory=join(scratch,'project');mkdirSync(directory,{mode:0o700});
  const text='native-source-ok';writeFileSync(join(directory,'source.oox'),text,{mode:0o600});
  const metadata=statSync(join(directory,'source.oox'),{bigint:true});
  const output=run(binary,['--source-directory','project',directory]);
  assert.equal(Buffer.byteLength(text),16);
  assert.equal(output.toString(),`${text}\n${Buffer.byteLength(text)}\n${metadata.dev}:${metadata.ino}\ntrue\n`);
  console.log(JSON.stringify({kind:'native-source-directory-smoke',formatVersion:1,platform:process.platform,
    architecture:process.arch,nativeCompilerUsed:true,nativeBackendUsed:true,exactCurrentCompilerArtifact:true,
    exactCurrentCompilerC:true,actualDescriptorBoundSourceCapture:true,actualBoundedSourceCapture:true,perCallByteAllowance:16,immutableInputSnapshots:true,
    environment:'empty',workingDirectory:'isolated',rustLauncherInvoked:false,sourceDirectoryGrants:1,
    programSha256:digest(Buffer.from(program)),bytecodeSha256:digest(artifact),cSha256:digest(c),
    inputSha256:Object.fromEntries([...inputs].map(([path,bytes])=>[path,digest(bytes)])),
    defaultRustHostRemoved:false,nativeImportCollectorMigrated:false,physicalResourceAcceptance:false,
    productionAccepted:false,imageExported:false,installed:false,deployed:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
