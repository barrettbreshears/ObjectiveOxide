import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join,resolve} from 'node:path';
import {createHash} from 'node:crypto';
import {readCheckedFile} from './checked-file-read.mjs';
import {parseUniqueJson} from './unique-json.mjs';
import {pipelineSnapshotPaths,pipelineRetainedByteLimit,verifyPipelineSnapshots,assertNativeSnapshotAcknowledgement} from './native-pipeline-snapshots.mjs';
import {pipelineCompilerInventorySha256} from './native-pipeline-image-payloads.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
const exact=(v,keys)=>{assert.ok(v&&typeof v==='object'&&!Array.isArray(v),'invalid staged image object');assert.deepEqual(Object.keys(v).sort(),[...keys].sort(),'invalid staged image keys');};
const same=(a,b)=>['dev','ino','mode','nlink','uid','gid','size','mtimeNs','ctimeNs'].every(k=>a[k]===b[k]);
const executablePaths=new Set(pipelineSnapshotPaths.filter(p=>p.startsWith('bin/')));

// This admits detached snapshots, not a lease on mutable filesystem paths.
// Both process adapters and all three pins must come from the trusted caller.
export function verifyStagedCompilerImage(directory,{expectedManifestSha256,expectedReceiptSha256,expectedCompilerInventorySha256,verifyFile,verifyEvidence}) {
  for(const pin of [expectedManifestSha256,expectedReceiptSha256,expectedCompilerInventorySha256])assert.match(pin,/^[a-f0-9]{64}$/,'invalid staged image pin');
  assert.equal(typeof verifyFile,'function');assert.equal(typeof verifyEvidence,'function');
  assert.ok(['darwin','linux'].includes(process.platform),'unsupported staged image host');
  directory=resolve(directory);
  const layout=new Map([['',new Set()]]);
  for(const path of ['manifest.json',...pipelineSnapshotPaths]){
    const parts=path.split('/');let parent='';
    for(let i=0;i<parts.length;i++){
      layout.get(parent).add(parts[i]);
      if(i<parts.length-1){parent=parent?parent+'/'+parts[i]:parts[i];if(!layout.has(parent))layout.set(parent,new Set());}
    }
  }
  const directories=new Map(),files=new Map();
  function inspectDirectory(path,names){
    const absolute=join(directory,path),stat=fs.lstatSync(absolute,{bigint:true});
    assert.ok(stat.isDirectory()&&[0o700n,0o755n,0o500n,0o555n].includes(stat.mode&0o7777n),'invalid staged image directory permissions');
    const handle=fs.opendirSync(absolute);const seen=new Set();
    try {for(;;){const entry=handle.readSync();if(!entry)break;assert.ok(names.has(entry.name)&&!seen.has(entry.name),'unexpected staged image directory entry');seen.add(entry.name);}}
    finally {handle.closeSync();}
    assert.equal(seen.size,names.size,'incomplete staged image directory');
    const after=fs.lstatSync(absolute,{bigint:true});assert.ok(same(stat,after),'staged image directory changed');
    return stat;
  }
  for(const[path,names]of layout)directories.set(path,inspectDirectory(path,names));
  function read(path,limit){
    return readCheckedFile(join(directory,path),limit,stat=>{
      const allowed=executablePaths.has(path)?[0o700n,0o755n,0o500n,0o555n]:[0o600n,0o644n,0o400n,0o444n];
      assert.ok(allowed.includes(stat.mode&0o7777n),'invalid staged image file permissions');files.set(path,stat);
    });
  }
  const manifest=read('manifest.json',65536);assert.equal(hash(manifest),expectedManifestSha256,'staged manifest digest mismatch');
  const text=new TextDecoder('utf-8',{fatal:true}).decode(manifest);assert.ok([...text].length<=16384,'staged manifest character limit exceeded');
  const document=parseUniqueJson(text);
  exact(document,['formatVersion','kind','platform','architecture','entrypoint','commandEntrypoint','installedRustCommandReplaced','modes','commands','files']);
  assert.equal(document.formatVersion,4);assert.equal(document.kind,'objective-oxide-native-compiler');
  assert.equal(document.platform,process.platform);assert.equal(document.architecture,process.arch);
  assert.equal(document.entrypoint,'bin/oox-native');assert.equal(document.commandEntrypoint,'bin/oox');assert.equal(document.installedRustCommandReplaced,false);
  assert.deepEqual(document.modes,['bytecode','lower','compile']);assert.deepEqual(document.commands,['bytecode','compile','lower','build','run','serve']);
  assert.ok(Array.isArray(document.files)&&document.files.length===32,'incomplete staged image inventory');
  const records=new Map();let total=manifest.length;
  for(const record of document.files){
    exact(record,['path','bytes','sha256']);assert.ok(pipelineSnapshotPaths.includes(record.path)&&!records.has(record.path),'invalid staged image path');
    assert.ok(Number.isSafeInteger(record.bytes)&&record.bytes>0&&record.bytes<=8388608-manifest.length,'staged snapshot exceeds native batch budget');
    assert.match(record.sha256,/^[a-f0-9]{64}$/);total+=record.bytes;assert.ok(total<=pipelineRetainedByteLimit,'staged retained snapshot byte limit exceeded');records.set(record.path,record);
  }
  const payloads=new Map();
  for(const[path,record]of records){const bytes=read(path,record.bytes);assert.equal(bytes.length,record.bytes,'staged snapshot size mismatch');assert.equal(hash(bytes),record.sha256,'staged snapshot digest mismatch');if(!executablePaths.has(path)||path==='bin/oox')new TextDecoder('utf-8',{fatal:true}).decode(bytes);payloads.set(path,bytes);}
  const compiler=new Map([...payloads].filter(([p])=>!['bin/oox','share/bootstrap-verification.json'].includes(p)));
  assert.equal(pipelineCompilerInventorySha256(compiler),expectedCompilerInventorySha256,'staged compiler inventory pin mismatch');
  const checked=verifyPipelineSnapshots({manifest,expectedSha256:expectedManifestSha256,payloads,verifyFile});
  const evidence=checked.payloads.get('share/bootstrap-verification.json'),offered=Buffer.from(evidence);
  assertNativeSnapshotAcknowledgement(verifyEvidence({bytes:offered,receipt:expectedReceiptSha256,inventory:expectedCompilerInventorySha256,platform:document.platform,architecture:document.architecture}));
  assert.ok(offered.equals(evidence),'native adapter changed staged evidence');
  for(const[path,before]of files)assert.ok(same(before,fs.lstatSync(join(directory,path),{bigint:true})),'staged image file changed');
  for(const[path,names]of layout)assert.ok(same(directories.get(path),inspectDirectory(path,names)),'staged image directory changed');
  return {...checked,manifestDocument:document,imageSnapshotsVerified:true,imagePermissionsVerified:true,bootstrapEvidenceSemanticsVerified:true,
    expectedReceiptSha256,compilerInventorySha256:expectedCompilerInventorySha256,producerAuthenticated:false,publicCommandMigrated:false};
}
