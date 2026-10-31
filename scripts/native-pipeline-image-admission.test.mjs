import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join,dirname} from 'node:path';
import {tmpdir} from 'node:os';
import {createHash} from 'node:crypto';
import {verifyStagedCompilerImage,verifyCompilerImage} from './native-compiler-image.mjs';
import {pipelineSnapshotPaths} from './native-pipeline-snapshots.mjs';
import {pipelineCompilerInventorySha256} from './native-pipeline-image-payloads.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
const ok=()=>({status:0,signal:null,stdout:Buffer.from('\n'),stderr:Buffer.alloc(0)});
function fixture(t){
 const scratch=fs.mkdtempSync(join(tmpdir(),'oxide-staged-admission-')),image=join(scratch,'image');
 fs.mkdirSync(image,{mode:0o700});
 t.after(()=>{for(const p of ['','bin','share','src','src/compiler','src/runtime']){const path=join(image,p);if(fs.existsSync(path)&&fs.lstatSync(path).isDirectory())fs.chmodSync(path,0o700);}fs.rmSync(scratch,{recursive:true,force:true});});
 const payloads=new Map(pipelineSnapshotPaths.map(p=>[p,p.startsWith('bin/')&&p!=='bin/oox'?Buffer.from([0,255,128,42]):Buffer.from('fixture '+p)]));
 for(const[path,bytes]of payloads){fs.mkdirSync(dirname(join(image,path)),{recursive:true,mode:0o700});fs.writeFileSync(join(image,path),bytes,{mode:path.startsWith('bin/')?0o700:0o600});}
 const document={formatVersion:4,kind:'objective-oxide-native-compiler',platform:process.platform,architecture:process.arch,entrypoint:'bin/oox-native',commandEntrypoint:'bin/oox',installedRustCommandReplaced:false,modes:['bytecode','lower','compile'],commands:['bytecode','compile','lower','build','run','serve'],files:[...payloads].map(([path,b])=>({path,bytes:b.length,sha256:hash(b)}))};
 const options={expectedManifestSha256:'',expectedReceiptSha256:'a'.repeat(64),expectedCompilerInventorySha256:pipelineCompilerInventorySha256(new Map([...payloads].filter(([p])=>!['bin/oox','share/bootstrap-verification.json'].includes(p)))),verifyFile:ok,verifyEvidence:ok};
 function save(){const b=Buffer.from(JSON.stringify(document));fs.writeFileSync(join(image,'manifest.json'),b,{mode:0o600});options.expectedManifestSha256=hash(b);}
 save();return {scratch,image,payloads,document,options,save,verify:()=>verifyStagedCompilerImage(image,options)};
}
test('explicit staged verifier returns detached native-checked snapshots; legacy default still rejects format four',async t=>{
 const f=fixture(t);let files=0,evidence=0;f.options.verifyFile=({bytes,manifest,expectedSha256})=>{files++;assert.equal(hash(manifest),expectedSha256);assert.ok(bytes.length>0);return ok();};
 f.options.verifyEvidence=({receipt,inventory})=>{evidence++;assert.equal(receipt,f.options.expectedReceiptSha256);assert.equal(inventory,f.options.expectedCompilerInventorySha256);return ok();};
 const r=await f.verify();assert.equal(files,32);assert.equal(evidence,1);assert.equal(r.imageSnapshotsVerified,true);assert.equal(r.imagePermissionsVerified,true);assert.equal(r.actualImageVerified,false);
 for(const[path,b]of f.payloads)assert.ok(r.payloads.get(path).equals(b));
 fs.writeFileSync(join(f.image,'bin/oox-native'),'changed later');assert.ok(r.payloads.get('bin/oox-native').equals(f.payloads.get('bin/oox-native')));
 assert.throws(()=>verifyCompilerImage(f.image),/unsupported compiler image format/);
});
test('private, public-read and read-only permission profiles are admitted without accepting writable groups or extra executable text',async t=>{
 for(const readonly of [false,true]){
  const f=fixture(t);for(const p of ['','bin','share','src','src/compiler','src/runtime'])fs.chmodSync(join(f.image,p),readonly?0o555:0o755);
  for(const p of ['manifest.json',...pipelineSnapshotPaths])fs.chmodSync(join(f.image,p),p.startsWith('bin/')?(readonly?0o555:0o755):(readonly?0o444:0o644));
  assert.equal((await f.verify()).imagePermissionsVerified,true);
 }
});
test('directory/file symlinks, hard links, extra entries and unsafe permissions fail before native verification',async t=>{
 for(const mutate of [
  f=>fs.chmodSync(join(f.image,'bin'),0o777),f=>fs.chmodSync(join(f.image,'bin/oox-body'),0o600),
  f=>fs.chmodSync(join(f.image,'share/body.c'),0o700),f=>fs.chmodSync(join(f.image,'manifest.json'),0o666),
  f=>fs.chmodSync(join(f.image,'bin/oox-backend'),0o4700),f=>fs.writeFileSync(join(f.image,'extra'),'x'),
  f=>{const p=join(f.image,'bin/oox-body');fs.unlinkSync(p);fs.symlinkSync(join(f.image,'bin/oox-native'),p);},
  f=>fs.linkSync(join(f.image,'bin/oox-body'),join(f.scratch,'hardlink')),
  f=>{fs.renameSync(join(f.image,'src/runtime'),join(f.scratch,'outside'));fs.symlinkSync(join(f.scratch,'outside'),join(f.image,'src/runtime'));},
 ]){const f=fixture(t);mutate(f);let calls=0;f.options.verifyFile=()=>{calls++;return ok();};await assert.rejects(f.verify);assert.equal(calls,0);}
});
test('manifest and independent compiler pins, complete inventory and pre-read aggregate bounds are required',async t=>{
 for(const mutate of [f=>f.options.expectedManifestSha256='0'.repeat(64),f=>f.options.expectedCompilerInventorySha256='0'.repeat(64),
  f=>{f.document.files.pop();f.save();},f=>{f.document.files[0]=f.document.files[1];f.save();},
  f=>{f.document.files[0].path='../escape';f.save();},f=>{for(const r of f.document.files)r.bytes=600000;f.save();},
  f=>{f.document.installedRustCommandReplaced=true;f.save();},f=>f.options.expectedReceiptSha256='invalid',
 ]){const f=fixture(t);mutate(f);let calls=0;f.options.verifyFile=()=>{calls++;return ok();};await assert.rejects(f.verify);assert.equal(calls,0);}
});
test('native evidence failure, malformed acknowledgements and mutated evidence never return an admission',async t=>{
 for(const callback of [()=>({...ok(),status:1}),()=>({...ok(),stdout:Buffer.from('\n\n')}),({bytes})=>{bytes.fill(0);return ok();}]){const f=fixture(t);f.options.verifyEvidence=callback;await assert.rejects(f.verify);}
});
test('changes to files, directories or layout during native callbacks are refused before snapshots are returned',async t=>{
 for(const mutate of [f=>fs.appendFileSync(join(f.image,'bin/oox-native'),'x'),f=>fs.chmodSync(join(f.image,'bin'),0o755),f=>fs.writeFileSync(join(f.image,'src','extra'),'x')]){
  const f=fixture(t);let once=false;f.options.verifyFile=()=>{if(!once){mutate(f);once=true;}return ok();};await assert.rejects(f.verify,/staged image/);
 }
});
