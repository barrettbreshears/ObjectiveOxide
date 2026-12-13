import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,chmodSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {spawn,spawnSync} from 'node:child_process';
import {createConnection} from 'node:net';
import {fileURLToPath} from 'node:url';
import {loadPipelineImagePayloads} from './native-pipeline-image-payloads.mjs';
import {readCheckedFile} from './checked-file-read.mjs';

assert.equal(process.argv.length,4,'usage: native-serve-secret-smoke.mjs pipeline-directory receipt-sha256');
const root=fileURLToPath(new URL('..',import.meta.url));
const {payloads}=loadPipelineImagePayloads(process.argv[2],process.argv[3],{sourceRoot:root});
const scratch=mkdtempSync(join(tmpdir(),'oxide-serve-secret-'));
try {
 const bin=join(scratch,'bin'),project=join(scratch,'project');mkdirSync(bin);mkdirSync(project);
 for(const name of ['oox-native','oox-capture','oox-body','oox-backend'])writeFileSync(join(bin,name),payloads.get('bin/'+name),{mode:0o700});
 writeFileSync(join(bin,'oox'),readCheckedFile(join(root,'scripts/native-pipeline-launcher.sh'),8388608),{mode:0o700});
 const source=join(project,'main.oox'),secret=join(scratch,'secret');
 writeFileSync(source,'fn main() { println(Tcp.port()); let value = Secret.require("fixture"); println("available"); }\n');
 writeFileSync(secret,'local-private-fixture',{mode:0o600});
 const run=path=>spawnSync('/bin/sh',[join(bin,'oox'),'serve',source,'--','--listen','127.0.0.1:0','100','--secret','fixture',path],{env:{PATH:'/usr/bin:/bin'},timeout:180000});
 const ok=run(secret);assert.ifError(ok.error);assert.equal(ok.status,0,ok.stderr.toString());assert.match(ok.stdout.toString(),/^\d+\navailable\n$/);assert.equal(ok.stderr.length,0);
 const missing=run('-');assert.ifError(missing.error);assert.equal(missing.status,1);assert.equal(missing.stderr.toString(),'native-error: secret binding is unavailable\n');assert.doesNotMatch(missing.stdout.toString(),/available|local-private-fixture/);
 chmodSync(secret,0o644);const unsafe=run(secret);assert.ifError(unsafe.error);assert.equal(unsafe.status,1);assert.match(unsafe.stderr.toString(),/secret binding requires owner-only regular file/);assert.doesNotMatch(unsafe.stdout.toString()+unsafe.stderr.toString(),/local-private-fixture/);
 chmodSync(secret,0o600);
 writeFileSync(source,'fn main() { println(Tcp.port()); let connection = Tcp.accept(); let remaining = 35; while Number.isPositive(remaining) { Tcp.readByte(connection); remaining = Number.subtract(remaining, 1); } let value = Secret.require("fixture"); if String.equals(value, "local-private-fixture") { Tcp.write(connection, "HTTP/1.1 200 OK\\r\\nContent-Length: 2\\r\\n\\r\\nok"); } Tcp.close(connection); }\n');
 const child=spawn('/bin/sh',[join(bin,'oox'),'serve',source,'--','--listen','127.0.0.1:0','5000','--secret','fixture',secret],{env:{PATH:'/usr/bin:/bin'},detached:true});
 let stdout='',stderr='',ended=false;child.stdout.on('data',chunk=>{stdout+=chunk;});child.stderr.on('data',chunk=>{stderr+=chunk;});
 const closed=new Promise((resolve,reject)=>{child.once('error',reject);child.once('close',(code,signal)=>{ended=true;resolve({code,signal});});});
 const stop=()=>{if(child.pid)try{process.kill(-child.pid,'SIGKILL');}catch(error){if(error.code!=='ESRCH')throw error;}};
 const timer=setTimeout(stop,30000);
 try {
  const deadline=Date.now()+20000;while(!stdout.includes('\n')&&!ended&&Date.now()<deadline)await new Promise(resolve=>setTimeout(resolve,20));
  assert.match(stdout,/^\d+\n/,stderr);const port=Number(stdout.split('\n')[0]);
  const response=await new Promise((resolve,reject)=>{const socket=createConnection({host:'127.0.0.1',port});let data='';socket.setTimeout(5000,()=>socket.destroy(new Error('request timeout')));socket.on('connect',()=>socket.write('GET / HTTP/1.1\r\nHost: localhost\r\n\r\n'));socket.on('data',chunk=>{data+=chunk;});socket.on('end',()=>resolve(data));socket.on('error',reject);});
  assert.equal(response,'HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok');const result=await closed;assert.equal(result.code,0,stderr);assert.doesNotMatch(stdout+stderr+response,/local-private-fixture/);
 } finally {clearTimeout(timer);stop();await closed;}
 console.log(JSON.stringify({kind:'native-serve-secret-smoke',granted:true,missingRefused:true,unsafePermissionsRefused:true,httpRequestTested:true,installed:false,deployed:false,productionAccepted:false}));
} finally {rmSync(scratch,{recursive:true,force:true});}
