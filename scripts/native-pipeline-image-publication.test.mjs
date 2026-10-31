import test,{before,after} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {publishStagedCompilerImage} from './native-pipeline-image-publication.mjs';
import {pipelineSnapshotPaths} from './native-pipeline-snapshots.mjs';
import {pipelineCompilerInventorySha256} from './native-pipeline-image-payloads.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
const ok=()=>({status:0,signal:null,stdout:Buffer.from('\n'),stderr:Buffer.alloc(0)});
let scratch,tool;
before(()=>{scratch=fs.mkdtempSync(join(tmpdir(),'oxide-publication-kernel-'));tool=join(scratch,'writer');const r=spawnSync('/usr/bin/cc',['-std=c11','-O2','-Wall','-Wextra','-Werror',new URL('./native-image-directory-writer.c',import.meta.url).pathname,'-o',tool]);assert.ifError(r.error);assert.equal(r.status,0,r.stderr.toString());});
after(()=>fs.rmSync(scratch,{recursive:true,force:true}));
function fixture(t){
 const parent=fs.mkdtempSync(join(tmpdir(),'oxide-staged-publication-'));t.after(()=>fs.rmSync(parent,{recursive:true,force:true}));
 const payloads=new Map(pipelineSnapshotPaths.map(p=>[p,Buffer.from('fixture '+p)]));
 const document={formatVersion:4,kind:'objective-oxide-native-compiler',platform:process.platform,architecture:process.arch,entrypoint:'bin/oox-native',commandEntrypoint:'bin/oox',installedRustCommandReplaced:false,modes:['bytecode','lower','compile'],commands:['bytecode','compile','lower','build','run','serve'],files:[...payloads].map(([path,b])=>({path,bytes:b.length,sha256:hash(b)}))};
 const manifest=Buffer.from(JSON.stringify(document)),options={manifest,payloads,expectedManifestSha256:hash(manifest),expectedReceiptSha256:'a'.repeat(64),expectedCompilerInventorySha256:pipelineCompilerInventorySha256(new Map([...payloads].filter(([p])=>!['bin/oox','share/bootstrap-verification.json'].includes(p)))),verifyFile:ok,verifyEvidence:ok,publicationTool:tool,expectedPublicationToolSha256:hash(fs.readFileSync(tool))};
 return {parent,destination:join(parent,'image with spaces'),options,publish:()=>publishStagedCompilerImage(join(parent,'image with spaces'),options)};
}
test('publisher consumes detached snapshots, creates a private tree and publishes the manifest last',t=>{
 const f=fixture(t),original=new Map([...f.options.payloads].map(([p,b])=>[p,Buffer.from(b)]));let calls=0;
 f.options.verifyFile=()=>{if(++calls===1)for(const b of f.options.payloads.values())b.fill(0);return ok();};
 const r=f.publish();assert.equal(calls,64);assert.equal(r.imagePublished,true);assert.equal(r.exclusiveCreation,true);assert.equal(r.atomicDirectoryVisibility,false);assert.equal(r.imageSnapshotsVerified,true);
 for(const[p,b]of original)assert.ok(fs.readFileSync(join(f.destination,p)).equals(b));
 assert.ok(fs.readFileSync(join(f.destination,'manifest.json')).equals(f.options.manifest));assert.equal(fs.statSync(f.destination).mode&0o7777,0o700);
});
test('existing files, empty/populated directories and symlinks are never overwritten or deleted',t=>{
 for(const kind of ['file','empty','populated','symlink']){
  const f=fixture(t);if(kind==='file')fs.writeFileSync(f.destination,'keep');
  else if(kind==='symlink')fs.symlinkSync('missing',f.destination);
  else {fs.mkdirSync(f.destination);if(kind==='populated')fs.writeFileSync(join(f.destination,'keep'),'keep');}
  assert.throws(f.publish);assert.ok(fs.lstatSync(f.destination));
  if(kind==='file')assert.equal(fs.readFileSync(f.destination,'utf8'),'keep');
  if(kind==='symlink')assert.equal(fs.readlinkSync(f.destination),'missing');
  if(kind==='populated')assert.equal(fs.readFileSync(join(f.destination,'keep'),'utf8'),'keep');
  if(kind==='empty')assert.deepEqual(fs.readdirSync(f.destination),[]);
 }
});
test('invalid pins, changed data and native evidence failure refuse publication before creating a destination',t=>{
 for(const mutate of [f=>f.options.expectedPublicationToolSha256='0'.repeat(64),f=>f.options.expectedManifestSha256='0'.repeat(64),f=>f.options.expectedCompilerInventorySha256='0'.repeat(64),f=>f.options.payloads.get('bin/oox-body').fill(0),f=>f.options.verifyEvidence=()=>({...ok(),status:1})]){
  const f=fixture(t);mutate(f);assert.throws(f.publish);assert.equal(fs.existsSync(f.destination),false);
 }
});
test('failed file publication leaves a partial tree without a manifest or automatic cleanup',t=>{
 const f=fixture(t),wrapper=join(f.parent,'fault-tool');
 fs.writeFileSync(wrapper,`#!/bin/sh\nif [ "$1" = write ] && [ "$2" = body.c ]; then exit 70; fi\nexec '${tool}' "$@"\n`,{mode:0o700});
 f.options.publicationTool=wrapper;f.options.expectedPublicationToolSha256=hash(fs.readFileSync(wrapper));
 assert.throws(f.publish);assert.ok(fs.existsSync(join(f.destination,'bin/oox')));assert.equal(fs.existsSync(join(f.destination,'manifest.json')),false);
});
test('publication sets exact modes even when the caller has a restrictive umask',t=>{
 const f=fixture(t),old=process.umask(0o777);
 try {const r=f.publish();assert.equal(r.imagePermissionsVerified,true);assert.equal(fs.statSync(join(f.destination,'bin/oox')).mode&0o7777,0o755);assert.equal(fs.statSync(join(f.destination,'manifest.json')).mode&0o7777,0o600);}
 finally {process.umask(old);}
});
test('successful kernel operations with diagnostics still refuse publication',t=>{
 const f=fixture(t),wrapper=join(f.parent,'noisy-tool');
 fs.writeFileSync(wrapper,`#!/bin/sh\nprintf 'unexpected diagnostic\\n' >&2\nexec '${tool}' "$@"\n`,{mode:0o700});
 f.options.publicationTool=wrapper;f.options.expectedPublicationToolSha256=hash(fs.readFileSync(wrapper));
 assert.throws(f.publish,/native directory publication diagnostics/);
 assert.ok(fs.statSync(f.destination).isDirectory());
 assert.equal(fs.existsSync(join(f.destination,'manifest.json')),false);
});
test('kernel adapter rejects traversal, malformed lengths and replacement of existing entries',t=>{
 const f=fixture(t),fd=fs.openSync(f.parent,fs.constants.O_RDONLY|fs.constants.O_DIRECTORY);
 const run=(args,input=Buffer.alloc(0))=>spawnSync(tool,args,{env:{},input,stdio:['pipe','pipe','pipe',fd],timeout:3000});
 try {
  for(const args of [['write','../escape','file','1'],['write','x','file','01'],['write','x','file','8388609'],['write','x','other','1'],['mkdir','.']])assert.equal(run(args).status,64);
  fs.writeFileSync(join(f.parent,'keep'),'keep');assert.equal(run(['write','keep','file','1'],Buffer.from('x')).status,70);assert.equal(fs.readFileSync(join(f.parent,'keep'),'utf8'),'keep');
  const short=run(['write','partial','file','3'],Buffer.from('x'));assert.equal(short.status,70);assert.equal(short.stdout.length,0);assert.equal(fs.readFileSync(join(f.parent,'partial'),'utf8'),'x');
 }finally {fs.closeSync(fd);}
});
test('kernel writes use the held directory rather than a replaced pathname',t=>{
 const f=fixture(t),path=join(f.parent,'held'),moved=join(f.parent,'moved');fs.mkdirSync(path,{mode:0o700});
 const fd=fs.openSync(path,fs.constants.O_RDONLY|fs.constants.O_DIRECTORY);fs.renameSync(path,moved);fs.mkdirSync(path,{mode:0o700});
 try {const r=spawnSync(tool,['write','payload','file','1'],{env:{},input:Buffer.from('x'),stdio:['pipe','pipe','pipe',fd],timeout:3000});assert.equal(r.status,0);assert.equal(fs.existsSync(join(path,'payload')),false);assert.equal(fs.readFileSync(join(moved,'payload'),'utf8'),'x');}
 finally {fs.closeSync(fd);}
});
