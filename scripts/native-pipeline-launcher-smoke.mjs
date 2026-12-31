import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {spawn,spawnSync} from 'node:child_process';
import {createConnection} from 'node:net';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';

const selected=process.argv.length===8&&process.argv[2]==='--selected-image';
assert.ok(selected||(process.argv.length===5&&process.argv[2]==='--local-build'),'usage: native-pipeline-launcher-smoke.mjs --local-build directory pinned-receipt-sha256 | --selected-image image verifier manifest-pin receipt-pin inventory-pin');
const root=fileURLToPath(new URL('..',import.meta.url)),hash=b=>createHash('sha256').update(b).digest('hex');
const inputs=new Map(['native-pipeline-launcher.sh','native-pipeline-launcher-smoke.mjs','native-pipeline-image-payloads.mjs','native-pipeline-build-artifacts.mjs','native-pipeline-snapshots.mjs','checked-file-read.mjs','unique-json.mjs'].map(p=>['scripts/'+p,fs.readFileSync(join(root,'scripts',p))]));
if(selected)inputs.set('bin/oox',fs.readFileSync(join(root,'bin/oox')));
const verify=()=>{for(const[p,b]of inputs)assert.ok(fs.readFileSync(join(root,p)).equals(b),'input changed: '+p);};
const launcherBytes=fs.readFileSync(new URL('./native-pipeline-launcher.sh',import.meta.url));
const saved=selected?null:loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const scratch=fs.mkdtempSync(join(tmpdir(),'oxide-pipeline-launcher-'));
let checks=0;
try {
 const bin=selected?join(resolve(process.argv[3]),'bin'):join(scratch,'private compiler fixture','bin'),project=join(scratch,'project with spaces');
 if(!selected){fs.mkdirSync(bin,{recursive:true});for(const path of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])fs.writeFileSync(join(bin,path.slice(4)),saved.payloads.get(path),{mode:0o700});fs.writeFileSync(join(bin,'oox'),launcherBytes,{mode:0o700});}
 fs.mkdirSync(join(project,'nested'),{recursive:true});
 const launcher=selected?join(root,'bin/oox'):join(bin,'oox');assert.ok(fs.readFileSync(join(bin,'oox')).equals(launcherBytes));
 const main=join(project,'nested','main.oox');
 fs.writeFileSync(main,'import "library.oox"; fn main() { println(importedValue()); println(Config.get("value")); }');
 fs.writeFileSync(join(project,'nested','library.oox'),'fn importedValue() -> String { return "pipeline launcher"; }');
 fs.writeFileSync(join(project,'library.oox'),'fn outsideValue() -> String { return "outside"; }');
 const env={OOX_TEST_SECRET:'must-not-leak',PATH:'/unusable'};
 if(selected)Object.assign(env,{OOX_NATIVE_IMAGE:resolve(process.argv[3]),OOX_NATIVE_VERIFIER:resolve(process.argv[4]),OOX_NATIVE_MANIFEST_SHA256:process.argv[5],OOX_NATIVE_RECEIPT_SHA256:process.argv[6],OOX_NATIVE_INVENTORY_SHA256:process.argv[7]});
 function invoke(args){verify();const r=spawnSync('/bin/sh',[launcher,...args],{cwd:scratch,env,timeout:240000,maxBuffer:4194304});verify();assert.ifError(r.error);assert.equal(r.signal,null);return r;}
 function good(args){const r=invoke(args);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);checks++;return r.stdout;}
 const prefix=['--project-root',project],ir=good([...prefix,'bytecode',main]);assert.ok(ir.toString().startsWith('oox-bytecode 1\n'));
 const c=good([...prefix,'compile',main]);assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));
 const irPath=join(project,'saved.ooxbc');fs.writeFileSync(irPath,ir);assert.ok(good([...prefix,'lower',irPath]).equals(c));
 const literal='literal value;$(touch injected)';
 assert.equal(good([...prefix,'run',main,'--config','collector.depth','128','--','--config','value',literal]).toString(),'pipeline launcher\n'+literal+'\n');
 assert.equal(fs.existsSync(join(scratch,'injected')),false);
 const destination=join(scratch,'published program');good([...prefix,'build',main,destination]);
 const execution=spawnSync(join(destination,'program'),['--config','value',literal],{env:{},timeout:10000});
 assert.ifError(execution.error);assert.equal(execution.status,0);assert.equal(execution.stderr.length,0);assert.equal(execution.stdout.toString(),'pipeline launcher\n'+literal+'\n');checks++;
 const existing=invoke([...prefix,'build',main,destination]);assert.notEqual(existing.status,0);assert.equal(existing.stdout.length,0);checks++;
 const outside=invoke(['--project-root',join(project,'nested'),'compile',join(project,'library.oox')]);assert.notEqual(outside.status,0);assert.equal(outside.stdout.length,0);checks++;
 const semantic=join(project,'invalid.oox');fs.writeFileSync(semantic,'fn main() { if 1 {} }');
 const rejected=invoke([...prefix,'compile',semantic]);assert.notEqual(rejected.status,0);assert.equal(rejected.stdout.length,0);assert.equal(rejected.stderr.toString(),'compiler-error\ntype mismatch: expected `Bool`, got `Number`\n');checks++;
 const invalid = join(project, 'nested', 'broken.oox');
 const badBuild = join(scratch, 'unpublished');
 fs.writeFileSync(invalid, 'import "bad.oox"; fn main() {}');
 fs.writeFileSync(join(project, 'nested', 'bad.oox'), '// comment\r\n\tfn f() { println("雪🦀"); @ }');
 for (const args of [['bytecode', invalid], ['compile', invalid], ['build', invalid, badBuild],
   ['run', invalid], ['serve', invalid, '--', '--listen', '127.0.0.1:0', '1000']]) {
   const refusal = invoke([...prefix, ...args]);
   assert.equal(refusal.status, 1);
   assert.equal(refusal.stdout.length, 0);
   assert.equal(refusal.stderr.toString(), 'native-error: nested/bad.oox:2:26: unexpected character `@`\n');
   assert.ok(!fs.existsSync(badBuild));
   checks++;
 }
 // The parent exists and contains a valid library. No physical paths or
 // syntax details should escape the directory grant on a policy failure.
 fs.writeFileSync(invalid, 'import "../library.oox"; fn main() {}');
 const escape = invoke(['bytecode', invalid]);
 assert.equal(escape.status, 1);
 assert.equal(escape.stdout.length, 0);
 assert.equal(escape.stderr.toString(), 'native-error: broken.oox: import `../library.oox` is not declared in this package boundary\n');
 checks++;
 for (const [input, expected] of [
   ['import "missing/sub.oox"; fn bad() {}', 'missing import `missing/sub.oox`'],
   [Buffer.from([0x2f, 0x2f, 0xe2, 0x82, 0x41]), 'invalid utf-8 sequence of 2 bytes from index 2'],
   [Buffer.from([0x2f, 0x2f, 0xf0, 0x90]), 'incomplete utf-8 byte sequence from index 2'],
 ]) {
   fs.writeFileSync(invalid, 'import "bad.oox"; fn main() {}');
   fs.writeFileSync(join(project, 'nested', 'bad.oox'), input);
   const refusal = invoke([...prefix, 'build', invalid, badBuild]);
   assert.equal(refusal.status, 1);
   assert.equal(refusal.stdout.length, 0);
   assert.equal(refusal.stderr.toString(), 'native-error: nested/bad.oox: ' + expected + '\n');
   assert.ok(!fs.existsSync(badBuild));
   checks++;
 }
 fs.writeFileSync(invalid, `fn main() { println(${'9'.repeat(129)}); }`);
 const longInteger = invoke([...prefix, 'bytecode', invalid]);
 assert.equal(longInteger.status, 1);
 assert.equal(longInteger.stdout.length, 0);
 assert.equal(longInteger.stderr.toString(), 'native-error: nested/broken.oox:1:21: invalid integer literal\n');
 checks++;
 if(!selected){
  fs.renameSync(join(bin,'oox-body'),join(bin,'hidden-body'));
  const missing=invoke([...prefix,'compile',main]);assert.notEqual(missing.status,0);assert.equal(missing.stdout.length,0);assert.match(missing.stderr.toString(),/no fallback/);checks++;
  fs.renameSync(join(bin,'hidden-body'),join(bin,'oox-body'));
 }
 const serverSource=join(project,'server.oox');fs.writeFileSync(serverSource,'fn main() { println(Tcp.port()); let connection = Tcp.accept(); if Number.isPositive(connection) { Tcp.write(connection, "pipeline serve\\n"); Tcp.close(connection); } }');
 const child=spawn('/bin/sh',[launcher,...prefix,'serve',serverSource,'--','--listen','127.0.0.1:0','1000'],{cwd:scratch,env});
 let stdout='',stderr='',exited=false;
 child.stdout.on('data',b=>{stdout+=b;});child.stderr.on('data',b=>{stderr+=b;});
 const closed=new Promise((resolve,reject)=>{child.once('error',reject);child.once('close',(status,signal)=>{exited=true;resolve({status,signal});});});
 const timer=setTimeout(()=>child.kill('SIGTERM'),240000);
 try {
  const port=await new Promise((resolve,reject)=>{child.stdout.on('data',()=>{if(stdout.includes('\n')){const value=Number(stdout.split('\n')[0]);if(Number.isInteger(value)&&value>0&&value<65536)resolve(value);else reject(new Error('invalid listener output'));}});closed.then(()=>reject(new Error('server exited before listening: '+stderr)),reject);});
  const response=await new Promise((resolve,reject)=>{const socket=createConnection({host:'127.0.0.1',port});let data='';socket.setTimeout(5000,()=>socket.destroy(new Error('socket timeout')));socket.on('data',b=>{data+=b;});socket.once('end',()=>resolve(data));socket.once('error',reject);});
  assert.equal(response,'pipeline serve\n');const result=await closed;assert.equal(result.status,0,stderr);assert.equal(result.signal,null);assert.equal(stderr,'');checks++;
 }finally{clearTimeout(timer);if(!exited){child.kill('SIGTERM');await closed;}}
 verify();if(!selected){const again=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});assert.equal(again.compilerInventorySha256,saved.compilerInventorySha256);}
 assert.ok(fs.readFileSync(new URL('./native-pipeline-launcher.sh',import.meta.url)).equals(launcherBytes));
 console.log(JSON.stringify({kind:'native-pipeline-launcher-smoke',formatVersion:1,checks,commands:['bytecode','compile','lower','build','run','serve'],inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),receiptSha256:selected?process.argv[6]:saved.receiptSha256,compilerInventorySha256:selected?process.argv[7]:saved.compilerInventorySha256,launcherSha256:hash(launcherBytes),sourceRootExplicit:true,realStageExecutables:true,repositorySelected:selected,imageSnapshotsVerified:selected,privateFixtureOnly:true,actualImageVerified:false,publicCommandMigrated:false,productionAccepted:false,imageExported:false,installed:false,deployed:false,liveProviderCalls:false},null,2));
}finally{fs.rmSync(scratch,{recursive:true,force:true});}
