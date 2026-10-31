import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join,dirname,posix} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {systemCompiler} from './native-system-compiler.mjs';

assert.ok(process.argv.length===5&&process.argv[2]==='--local-build','usage: native-configuration-vm-smoke.mjs --local-build directory receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const inputs=new Map();
const capture=p=>{if(!inputs.has(p))inputs.set(p,readCheckedFile(join(root,p),8388608));return inputs.get(p);};
function snapshot(p){
  assert.ok(!posix.isAbsolute(p)&&!p.startsWith('../')&&!p.includes('\\')&&!p.includes('\0'));
  if(inputs.has(p))return;
  const text=capture(p).toString();
  for(const match of text.matchAll(/^import "([^"\r\n]+)";\s*$/gm))snapshot(posix.normalize(posix.join(posix.dirname(p),match[1])));
}
snapshot('runtime/configuration-driver.oox');
for(const p of ['scripts/native-configuration-vm-smoke.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs','harnesses/runtime-configuration.ooxh'])capture(p);
const expected=capture('harnesses/runtime-configuration.ooxh').toString().split('\n').filter(line=>line.startsWith('expect-output ')).map(line=>JSON.parse(line.slice(14)));
assert.equal(expected.length,67);
const expectedBytes=Buffer.from(expected.join('\n')+'\n');
const typeModule='oox-bytecode 1\nmodule boolean-presence\nentry main\nfn main\npush_string "present"\ncall Config.has 1\njump_if_false wrong\npush_string "missing"\ncall Config.has 1\njump_if_false typed\nlabel wrong\npush_string "wrong-kind-or-value"\ncall println 1\npop\njump done\nlabel typed\npush_string "typed-bool"\ncall println 1\npop\nlabel done\nend';
const typeFixture='import "scalar-vm.oox";\nfn main() { let vm = ScalarVm limit: 1000; [vm setting: "present" value: ""]; println([vm execute: '+JSON.stringify(typeModule)+']); }\n';
const scratch=mkdtempSync(join(tmpdir(),'oxide-native-configuration-vm-'));
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'input changed: '+p);loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});}
function run(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:8388608});verify();assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
try{
  const project=join(scratch,'project'),bin=join(scratch,'bin');mkdirSync(project,{mode:0o700});mkdirSync(bin,{mode:0o700});
  for(const[p,b]of inputs)if(p.endsWith('.oox')){const target=join(project,p);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,b,{mode:0o600});}
  for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
  writeFileSync(join(bin,'oox'),capture('scripts/native-pipeline-launcher.sh'),{mode:0o700});
  const typePath='runtime/configuration-presence-types.oox';writeFileSync(join(project,typePath),typeFixture,{mode:0o600});
  const profiles=[];
  for(const [entry,observations,expectedOutput] of [['runtime/configuration-driver.oox',expected.length,expectedBytes],[typePath,1,Buffer.from('typed-bool\n\n')]]){
    const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',join(project,entry)]);
    assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());
    const source=join(scratch,'configuration.c');writeFileSync(source,c);
    for(const sanitized of [false,true]){
    const executable=join(scratch,'configuration');
    run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',executable,...(process.platform==='linux'&&c.includes('#define OOX_LINK_CRYPTO 1\n')?['-lcrypto']:[])]);
    const output=run(executable,[],{'host.secret':'ambient-must-not-leak','parent.private':'ambient-must-not-inherit',ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'});
    assert.ok(output.equals(expectedOutput),'native configuration VM output differs from its contract harness: '+entry);
    profiles.push({entry,sanitized,observations,outputBytes:output.length});
    }
  }
  verify();
  console.log(JSON.stringify({kind:'native-configuration-vm-smoke',formatVersion:1,profiles,booleanBranchTypesVerified:true,generatedTypeFixtureSha256:createHash('sha256').update(typeFixture).digest('hex'),languageCompilerExecuted:true,nativeBackendExecuted:true,nativeScalarVmExecuted:true,ordinaryInstructionBudget:true,receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,createHash('sha256').update(b).digest('hex')])),productionAccepted:false,imageExported:false,installed:false,deployed:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
