import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {readCheckedFile} from './checked-file-read.mjs';
import {systemCompiler} from './native-system-compiler.mjs';

assert.ok(process.argv.length===5&&process.argv[2]==='--local-build','usage: native-declaration-skip-smoke.mjs --local-build directory receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url));
const saved=loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});
const paths=['compiler/ooxc.oox','oox.pkg','scripts/native-declaration-skip-smoke.mjs','scripts/native-pipeline-launcher.sh','scripts/native-pipeline-image-payloads.mjs','scripts/native-pipeline-build-artifacts.mjs','scripts/native-pipeline-snapshots.mjs','scripts/checked-file-read.mjs','scripts/unique-json.mjs','scripts/native-system-compiler.mjs'];
const inputs=new Map(paths.map(p=>[p,readCheckedFile(join(root,p),8388608)])),hash=b=>createHash('sha256').update(b).digest('hex');
const cases=['','\n','\n\n','ident filler\n'.repeat(4096)+'rbrace\nident tail\n'];
for(const first of ['','lbrace','rbrace','brace','rbrace_suffix','ident rbrace','string { }','雪','\0','\r'])for(const rest of ['','rbrace','lbrace\nrbrace\nrbrace','lbrace\nident incomplete','\nrbrace\n'])for(const ending of ['','\n','\n\n','\r\n','\n雪\n','\n\0\n','\n\r'])cases.push(first+'\n'+rest+ending);
function expected(input){
 let cursor=input,depth=1;
 while(depth>0){
  if(!cursor.length){depth=0;break;}
  const end=cursor.indexOf('\n');let row=end<0?cursor:cursor.slice(0,end);
  if(end>=0&&row.endsWith('\r'))row=row.slice(0,-1);
  cursor=end<0?'':cursor.slice(end+1);
  if(row==='lbrace')depth++;
  if(row==='rbrace')depth--;
 }
 return {cursor,depth,error:'keep'};
}
const oracle=cases.map(expected),scratch=mkdtempSync(join(tmpdir(),'oxide-native-declaration-'));
function verify(){for(const[p,b]of inputs)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'input changed: '+p);loadPipelineImagePayloads(process.argv[3],process.argv[4],{sourceRoot:root});}
function run(command,args,env={}){verify();const r=spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:8388608});verify();assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);return r.stdout;}
try{
 const project=join(scratch,'project'),bin=join(scratch,'bin');mkdirSync(project,{mode:0o700});mkdirSync(join(project,'compiler'),{mode:0o700});mkdirSync(bin,{mode:0o700});
 writeFileSync(join(project,'compiler/ooxc.oox'),inputs.get('compiler/ooxc.oox'),{mode:0o600});
 for(const p of ['bin/oox-native','bin/oox-capture','bin/oox-body','bin/oox-backend'])writeFileSync(join(bin,p.slice(4)),saved.payloads.get(p),{mode:0o700});
 writeFileSync(join(bin,'oox'),inputs.get('scripts/native-pipeline-launcher.sh'),{mode:0o700});
 const entry=join(project,'driver.oox');
 writeFileSync(entry,'import "compiler/ooxc.oox"; fn main() { let compiler = OxCompiler target: "oox-ir"; let rows = Json.parse(File.read("fixture.cases")); let index = 0; while Number.isPositive(Number.subtract('+cases.length+', index)) { compiler.cursor = [rows string: Number.toString(index)]; compiler.skipDepth = 77; compiler.unknownType = "keep"; [compiler skipBlock]; let result = Json.object(); [result setString: "cursor" value: compiler.cursor]; [result setNumber: "depth" value: compiler.skipDepth]; [result setString: "error" value: compiler.unknownType]; println([result encode]); index = Number.add(index, 1); } }\n',{mode:0o600});
 const fixture=join(scratch,'cases.json'),bytes=Buffer.from(JSON.stringify(Object.fromEntries(cases.map((text,index)=>[index,text]))));writeFileSync(fixture,bytes,{mode:0o600});
 const c=run('/bin/sh',[join(bin,'oox'),'--project-root',project,'compile',entry]),source=join(scratch,'driver.c');assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'));writeFileSync(source,c);
 const profiles=[];
 for(const sanitized of [false,true]){
  const executable=join(scratch,'driver');run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),source,'-o',executable,...(process.platform==='linux'&&c.includes('#define OOX_LINK_CRYPTO 1\n')?['-lcrypto']:[])]);
  const output=run(executable,['--resource-profile','compiler','--source','fixture.cases',fixture],{ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'}).toString();
  assert.deepEqual(output.trimEnd().split('\n').map(row=>JSON.parse(row)),oracle);
  profiles.push({sanitized,cases:cases.length,compilerObjectReused:true,rawSuffixPreserved:true});
 }
 verify();console.log(JSON.stringify({kind:'native-declaration-skip-smoke',formatVersion:1,profiles,languageCompilerExecuted:true,nativeBackendExecuted:true,ordinaryInstructionBudget:true,fixtureSha256:hash(bytes),driverCSha256:hash(c),receiptSha256:saved.receiptSha256,inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),productionAccepted:false,installed:false,deployed:false,imageExported:false,externalProviderNetworkRequests:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
