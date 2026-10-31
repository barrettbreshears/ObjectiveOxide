import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,readFileSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {systemCompiler} from './native-system-compiler.mjs';
import {checkedNativeSmokeResult} from './native-smoke-result.mjs';

assert.equal(process.argv.length,2,'usage: native-captured-compiler-smoke.mjs');
const root=fileURLToPath(new URL('..',import.meta.url));
const scratch=mkdtempSync(join(tmpdir(),'oxide-captured-compiler-'));
const hash=b=>createHash('sha256').update(b).digest('hex');
const sourcePaths=['oox-captured-compiler.oox','compiler/ooxc.oox','oox-source-collector.oox',
  'runtime/import-graph.oox','runtime/json-string-codec.oox','runtime/source-path.oox','runtime/source-syntax.oox'];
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
  const artifact=run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','oox-captured-compiler.oox',...sourceGrants(snapshots,Object.fromEntries(sourcePaths.map(p=>[p,true])))]);
  assert.ok(artifact.toString().startsWith('oox-bytecode 1\n'),artifact.toString());
  const bytecode=join(scratch,'adapter.ooxbc');writeFileSync(bytecode,artifact);
  const c=run(backend,['--resource-profile','compiler','--config','native.input','adapter.ooxbc','--source','adapter.ooxbc',bytecode]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());
  const cases=[
    {name:'simple',files:{'main.oox':'fn main() { println("captured"); }\n'}},
    {name:'diamond',files:{'main.oox':'import "lib/left.oox"; import "lib/shared.oox";\nfn main() { println(left()); }\n','lib/left.oox':'import "shared.oox";\nfn left() -> String { return shared(); }\nfn main() { println("not-library-main"); }\n','lib/shared.oox':'fn shared() -> String { return "exact"; }\n'}},
    {name:'branches',files:{'main.oox':'import "a.oox"; import "b.oox";\nfn main() { println(a()); println(b()); }','a.oox':'fn a() -> String { return "a"; }','b.oox':'fn b() -> String { return "b"; }'}},
    {name:'crlf-unicode',files:{'main.oox':'import "lib.oox";\r\n\r\nfn main() { println(value()); }\r\n','lib.oox':'\r\nfn value() -> String { return "é\\r\\n"; }\r\nfn main() {}\r\n'}},
    {name:'only-main-debug',files:{'main.oox':'import "lib.oox";\nfn main() {}','lib.oox':'class C { msg go {} }\nfn main() {}'}},
    {name:'semantic-refusal',files:{'main.oox':'fn main() { println(Number.isPositive("private-value")); }'},error:true},
    {name:'empty-library',files:{'main.oox':'import "empty.oox";\nfn main() {}','empty.oox':''}},
    {name:'actual-compiler',files:{'compiler/ooxc.oox':inputs.get('compiler/ooxc.oox')},entry:'compiler/ooxc.oox'}
  ];
  const fixtures=cases.map(test=>({...test,directory:project(test.name,test.files)}));
  const expected=fixtures.map(test=>run(seed,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input',test.entry??'main.oox',...sourceGrants(test.directory,test.files)]));
  for(let i=0;i<fixtures.length;i++)assert.ok(expected[i].toString().startsWith(fixtures[i].error?'compiler-error\n':'oox-bytecode 1\n'),fixtures[i].name+': '+expected[i]);
  const malformed=project('malformed',{'main.oox':'import "missing.oox"; fn main() { let x = ; }'});
  const results=[];
  for(const sanitized of [false,true]){
    const binary=build(sanitized?'captured-sanitized':'captured',c,sanitized),env=sanitized?diagnostics:{};
    let checks=0;
    for(let i=0;i<fixtures.length;i++){
      const test=fixtures[i];
      const actual=run(binary,['--resource-profile','compiler','--config','collector.entry',test.entry??'main.oox','--source-directory','project',test.directory],env);
      assert.ok(actual.equals(expected[i]),test.name+': captured and legacy complete outputs differ');checks++;
    }
    const refused=run(binary,['--resource-profile','compiler','--config','collector.entry','main.oox','--source-directory','project',malformed],env);
    assert.equal(refused.toString(),'compiler-error\nexpected expression\n');checks++;
    results.push({sanitized,checks,completeLegacyOutputParity:true,ordinarySourceGrants:0,parentSyntaxBeforeMissingChild:true,actualCompilerSourceCompiled:true});
  }
  console.log(JSON.stringify({kind:'native-captured-compiler-smoke',formatVersion:1,platform:process.platform,architecture:process.arch,
    results,environment:'empty except explicit sanitizer diagnostics',sanitizerEnvironment:diagnostics,workingDirectory:'isolated',
    compilerBytecodeSha256:hash(compilerArtifact),compilerCSha256:hash(compilerC),compilerSelfReproduction:true,
    programBytecodeSha256:hash(artifact),programCSha256:hash(c),inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),
    capturedTokenDebugIntegration:true,legacyFileBackedRoutePreserved:true,defaultRustHostRemoved:false,productionAccepted:false,imageExported:false,installed:false,deployed:false,liveProviderCalls:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
