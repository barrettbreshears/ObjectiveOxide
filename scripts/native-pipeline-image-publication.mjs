import assert from 'node:assert/strict';
import fs from 'node:fs';
import {dirname,basename,join,resolve} from 'node:path';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readCheckedFile} from './checked-file-read.mjs';
import {verifyPipelineSnapshots,assertNativeSnapshotAcknowledgement} from './native-pipeline-snapshots.mjs';
import {pipelineCompilerInventorySha256} from './native-pipeline-image-payloads.mjs';
import {verifyStagedCompilerImage} from './native-pipeline-image-admission.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
const identity=s=>`${s.dev}:${s.ino}`;

// Exclusive, manifest-last publication. This does not promise atomic directory
// visibility or roll back partial output. Never remove a destination on failure.
export function publishStagedCompilerImage(destination,{manifest,payloads,expectedManifestSha256,expectedReceiptSha256,expectedCompilerInventorySha256,verifyFile,verifyEvidence,publicationTool,expectedPublicationToolSha256}) {
  for(const pin of [expectedManifestSha256,expectedReceiptSha256,expectedCompilerInventorySha256,expectedPublicationToolSha256])assert.match(pin,/^[a-f0-9]{64}$/);
  assert.equal(typeof verifyEvidence,'function');
  const tool=readCheckedFile(publicationTool,8388608,s=>assert.ok((s.mode&0o100n)!==0n&&!(s.mode&0o022n)));
  assert.equal(hash(tool),expectedPublicationToolSha256,'publication tool digest mismatch');
  const checked=verifyPipelineSnapshots({manifest,expectedSha256:expectedManifestSha256,payloads,verifyFile});
  const compiler=new Map([...checked.payloads].filter(([p])=>!['bin/oox','share/bootstrap-verification.json'].includes(p)));
  assert.equal(pipelineCompilerInventorySha256(compiler),expectedCompilerInventorySha256,'publication compiler inventory mismatch');
  const evidence=checked.payloads.get('share/bootstrap-verification.json'),offered=Buffer.from(evidence);
  assertNativeSnapshotAcknowledgement(verifyEvidence({bytes:offered,receipt:expectedReceiptSha256,inventory:expectedCompilerInventorySha256,platform:process.platform,architecture:process.arch}));
  assert.ok(offered.equals(evidence),'publication adapter changed evidence');
  destination=resolve(destination);const parent=fs.realpathSync(dirname(destination)),name=basename(destination);
  const held=new Map(),directories=new Map(),files=new Map();
  const parentBefore=fs.lstatSync(parent,{bigint:true});
  assert.ok(parentBefore.isDirectory()&&(parentBefore.mode&0o7777n)===0o700n,'publication parent must be private');
  function openDirectory(path,expected){
    const fd=fs.openSync(path,fs.constants.O_RDONLY|fs.constants.O_DIRECTORY|fs.constants.O_NOFOLLOW);
    try {
      const s=fs.fstatSync(fd,{bigint:true});
      assert.ok(s.isDirectory()&&identity(s)===expected&&(s.mode&0o7777n)===0o700n,'publication directory identity changed');
      return fd;
    } catch(error) {fs.closeSync(fd);throw error;}
  }
  function invoke(args,fd,input=Buffer.alloc(0)){
    assert.ok(readCheckedFile(publicationTool,8388608).equals(tool),'publication tool changed');
    const r=spawnSync(publicationTool,args,{env:{},input,stdio:['pipe','pipe','pipe',fd],timeout:170000,maxBuffer:65536});
    assert.ifError(r.error);assert.equal(r.status,0,'native directory publication failed');assert.equal(r.signal,null);assert.equal(r.stderr.length,0,'native directory publication diagnostics');
    assert.ok(readCheckedFile(publicationTool,8388608).equals(tool),'publication tool changed');
    const match=/^(directory|file) ([0-9]+:[0-9]+)\n$/.exec(r.stdout.toString());assert.ok(match&&match[1]===(args[0]==='mkdir'?'directory':'file'),'invalid directory publication acknowledgement');return match[2];
  }
  const parentFd=openDirectory(parent,identity(parentBefore));held.set(null,parentFd);
  try {
    const rootIdentity=invoke(['mkdir',name],parentFd);
    held.set('',openDirectory(destination,rootIdentity));directories.set('',rootIdentity);
    for(const path of ['bin','share','src','src/compiler','src/runtime']){
      const p=dirname(path)==='.'?'':dirname(path),id=invoke(['mkdir',basename(path)],held.get(p));
      held.set(path,openDirectory(join(destination,path),id));directories.set(path,id);
    }
    for(const[path,bytes]of [...checked.payloads,['manifest.json',checked.manifest]]){
      const p=dirname(path)==='.'?'':dirname(path),id=invoke(['write',basename(path),path.startsWith('bin/')?'executable':'file',String(bytes.length)],held.get(p),bytes);
      const written=readCheckedFile(join(destination,path),bytes.length,s=>assert.equal(identity(s),id,'published file identity changed'));
      assert.ok(written.equals(bytes),'published bytes differ');files.set(path,id);
    }
    for(const[path,id]of directories)assert.equal(identity(fs.lstatSync(join(destination,path),{bigint:true})),id,'publication directory changed');
    const result=verifyStagedCompilerImage(destination,{expectedManifestSha256,expectedReceiptSha256,expectedCompilerInventorySha256,verifyFile,verifyEvidence});
    for(const[path,id]of files)assert.equal(identity(fs.lstatSync(join(destination,path),{bigint:true})),id,'publication file changed');
    const {imageExported,...verified}=result;
    return {...verified,destination,imagePublished:true,manifestPublishedLast:true,exclusiveCreation:true,atomicDirectoryVisibility:false,installed:false,deployed:false};
  } finally {for(const fd of [...held.values()].reverse())fs.closeSync(fd);}
}
