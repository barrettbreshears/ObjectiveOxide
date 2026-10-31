import test,{before,after} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {spawn,spawnSync} from 'node:child_process';
import {pipelineSnapshotPaths} from './native-pipeline-snapshots.mjs';

let signalDirectory,signalTool;
before(()=>{
 signalDirectory=fs.mkdtempSync(join(tmpdir(),'oxide-verifier-signal-'));signalTool=join(signalDirectory,'signal-exec');
 const r=spawnSync('/usr/bin/cc',['-std=c11','-O2','-Wall','-Wextra','-Werror',new URL('./native-signal-exec.c',import.meta.url).pathname,'-o',signalTool]);assert.ifError(r.error);assert.equal(r.status,0,r.stderr.toString());
});
after(()=>fs.rmSync(signalDirectory,{recursive:true,force:true}));

function fixture(t,{ack='\n',diagnostic='',change=false}={}){
 const root=fs.mkdtempSync(join(tmpdir(),'oxide-staged-cli-'));t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
 const wrapper=join(root,'oox-staged-verify'),log=join(root,'calls'),snapshots=join(root,'snapshots');
 fs.copyFileSync(signalTool,join(root,'signal-exec'));fs.chmodSync(join(root,'signal-exec'),0o700);
 fs.copyFileSync(new URL('./native-staged-image-verifier.sh',import.meta.url),wrapper);fs.chmodSync(wrapper,0o700);
 fs.writeFileSync(join(root,'program'),`#!${process.execPath}\nconst fs=require('node:fs');fs.appendFileSync(${JSON.stringify(log)},JSON.stringify({args:process.argv.slice(2),env:process.env})+'\\n');process.stdout.write(${JSON.stringify(ack)});process.stderr.write(${JSON.stringify(diagnostic)});`,{mode:0o700});
 fs.writeFileSync(join(root,'tree-snapshot'),`#!${process.execPath}\nconst fs=require('node:fs');let n=fs.existsSync(${JSON.stringify(snapshots)})?Number(fs.readFileSync(${JSON.stringify(snapshots)})):0;fs.writeFileSync(${JSON.stringify(snapshots)},String(n+1));process.stdout.write(JSON.stringify({snapshot:${change?'n':'0'}}));`,{mode:0o700});
 const args=[join(root,'candidate with spaces'),'a'.repeat(64),'b'.repeat(64),'c'.repeat(64)];
 const run=(values=args)=>spawnSync('/bin/sh',[wrapper,...values],{env:{PATH:'/invalid',PRIVATE_CANARY:'never forwarded'},timeout:20000,maxBuffer:65536});
 return {root,wrapper,log,snapshots,args,run};
}
test('standalone adapter covers every fixed payload, independent pins and clears caller environment',t=>{
 const f=fixture(t),r=f.run();assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stdout.toString(),'native image snapshots verified\n');assert.equal(r.stderr.length,0);
 const calls=fs.readFileSync(f.log,'utf8').trim().split('\n').map(JSON.parse);assert.equal(calls.length,36);
 const files=calls.filter(c=>c.args.includes('verify-file-mode'));
 assert.deepEqual(files.map(c=>c.args[c.args.indexOf('selected')+1]).sort(),[...pipelineSnapshotPaths].sort());
 for(const {args,env}of calls){
  // macOS adds this value when starting the Node test double, even after env -i.
  const {__CF_USER_TEXT_ENCODING,...inherited}=env;assert.deepEqual(inherited,{});
  if(__CF_USER_TEXT_ENCODING!==undefined){assert.equal(process.platform,'darwin');assert.match(__CF_USER_TEXT_ENCODING,/^0x[0-9A-Fa-f]+:0x[0-9A-Fa-f]+:0x[0-9A-Fa-f]+$/);}
  assert.equal(args[0],'--resource-profile');assert.equal(args[1],'compiler');assert.equal(args.includes('--output'),false);assert.equal(args.includes('--execute'),false);
 }
 for(const {args}of files){assert.ok(args.includes('a'.repeat(64)));assert.ok(args.includes('c'.repeat(64)));}
 const evidence=calls.find(c=>c.args.includes('verify-evidence'));assert.ok(evidence.args.includes('b'.repeat(64)));assert.ok(evidence.args.includes('c'.repeat(64)));
 assert.equal(fs.readFileSync(f.snapshots,'utf8'),'2');
});
test('invalid or missing pins refuse before invoking either trusted tool',t=>{
 const f=fixture(t);
 for(const args of [[],f.args.slice(0,3),[...f.args,'extra'],[f.args[0],'A'.repeat(64),...f.args.slice(2)],[f.args[0],...f.args.slice(1,3),'invalid']]){const r=f.run(args);assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);}
 assert.equal(fs.existsSync(f.log),false);assert.equal(fs.existsSync(f.snapshots),false);
});
test('native diagnostics, malformed acknowledgements and changed metadata never yield success',t=>{
 for(const options of [{ack:'accepted\n'},{diagnostic:'warning\n'},{change:true}]){const f=fixture(t,options),r=f.run();assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);}
});
test('missing or symlinked trusted tools are refused',t=>{
 for(const kind of ['missing','symlink']){const f=fixture(t),path=join(f.root,'program');fs.unlinkSync(path);if(kind==='symlink')fs.symlinkSync(process.execPath,path);const r=f.run();assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);assert.equal(fs.existsSync(f.log),false);}
});
test('tree snapshot transport is bounded, stable, non-following and correctly escapes names',t=>{
 const f=fixture(t),tool=join(f.root,'snapshot-tool'),image=join(f.root,'image');fs.mkdirSync(image,{mode:0o700});
 const c=spawnSync('/usr/bin/cc',['-std=c11','-O2','-Wall','-Wextra','-Werror',new URL('./native-image-tree-snapshot.c',import.meta.url).pathname,'-o',tool]);assert.equal(c.status,0,c.stderr.toString());
 const name='quote" slash\\ newline\n';fs.writeFileSync(join(image,name),'x');fs.symlinkSync('/not/read',join(image,'link'));
 const run=p=>spawnSync(tool,[p],{env:{},timeout:3000});const first=run(image);assert.equal(first.status,0);assert.equal(first.stderr.length,0);assert.ok(first.stdout.equals(run(image).stdout));
 const entries=JSON.parse(first.stdout).entries;assert.equal(entries.find(e=>e.path===name).kind,'file');assert.equal(entries.find(e=>e.path==='link').kind,'other');
 fs.symlinkSync(image,join(f.root,'image-link'));assert.notEqual(run(join(f.root,'image-link')).status,0);
 for(let i=0;i<64;i++)fs.writeFileSync(join(image,'extra-'+i),'');const oversized=run(image);assert.notEqual(oversized.status,0);assert.equal(oversized.stdout.length,0);
});
test('builder refuses existing destinations before invoking its trusted compiler',t=>{
 const f=fixture(t),image=join(f.root,'compiler'),marker=join(f.root,'compiler-ran');fs.mkdirSync(join(image,'bin'),{recursive:true});
 fs.writeFileSync(join(image,'bin/oox'),`#!/bin/sh\n: > '${marker}'\nexit 99\n`,{mode:0o700});
 for(const kind of ['file','empty-directory','populated-directory','broken-link']){
  const destination=join(f.root,kind);
  if(kind==='file')fs.writeFileSync(destination,'keep');
  else if(kind==='broken-link')fs.symlinkSync('missing',destination);
  else{fs.mkdirSync(destination);if(kind==='populated-directory')fs.writeFileSync(join(destination,'keep'),'keep');}
  const result=spawnSync('/bin/sh',[new URL('./build-native-staged-image-verifier.sh',import.meta.url).pathname,image,destination],{env:{},timeout:3000});
  assert.notEqual(result.status,0);assert.ok(fs.lstatSync(destination));assert.equal(fs.existsSync(marker),false);
 }
});
test('termination reaps the active trusted verifier and emits no success',async t=>{
 const f=fixture(t),ready=join(f.root,'ready');
 fs.writeFileSync(join(f.root,'program'),`#!${process.execPath}\nrequire('node:fs').writeFileSync(${JSON.stringify(ready)},String(process.pid));process.on('SIGTERM',()=>process.exit(0));setInterval(()=>{},1000);`,{mode:0o700});
 const child=spawn('/bin/sh',[f.wrapper,...f.args],{env:{},stdio:['ignore','pipe','pipe']});let stdout='',pid;
 child.stdout.on('data',b=>stdout+=b);
 const closed=new Promise(resolve=>child.once('close',(code,signal)=>resolve({code,signal})));
 t.after(()=>{if(child.exitCode===null)child.kill('SIGKILL');if(pid){try{process.kill(pid,'SIGKILL');}catch{}}});
 const start=Date.now();while(!fs.existsSync(ready)){assert.ok(Date.now()-start<5000);await new Promise(r=>setTimeout(r,20));}
 pid=Number(fs.readFileSync(ready,'utf8'));child.kill('SIGTERM');
 let timer;const result=await Promise.race([closed,new Promise((_,reject)=>timer=setTimeout(()=>reject(Error('termination deadline')),5000))]);clearTimeout(timer);
 assert.equal(result.code,143);assert.equal(result.signal,null);assert.equal(stdout,'');assert.throws(()=>process.kill(pid,0),{code:'ESRCH'});pid=null;
});
test('idle and pre-PID-publication cancellation cannot emit the final acknowledgement',t=>{
 for(const point of ['idle','startup']){
  const f=fixture(t),pidFile=join(f.root,'child-pid');
  fs.writeFileSync(join(f.root,'program'),"#!/bin/sh\nprintf '\\n'\n",{mode:0o700});
  fs.writeFileSync(join(f.root,'tree-snapshot'),"#!/bin/sh\nprintf '%s\\n' '{\"snapshot\":0}'\n",{mode:0o700});
  let source=fs.readFileSync(f.wrapper,'utf8');
  if(point==='idle')source=source.replace("printf '%s\\n' 'native image snapshots verified'",()=>"kill -TERM $$\nprintf '%s\\n' 'native image snapshots verified'");
  else source=source.replace('    child=$!\n',()=>`    kill -TERM $$\n    child=$!\n    printf '%s' "$child" > '${pidFile}'\n`);
  assert.ok(source.includes('kill -TERM $$'));
  fs.writeFileSync(f.wrapper,source);const result=f.run();
  assert.equal(result.status,143);assert.equal(result.stdout.length,0);
  if(point==='startup'){const pid=Number(fs.readFileSync(pidFile,'utf8'));assert.throws(()=>process.kill(pid,0),{code:'ESRCH'});}
 }
});
