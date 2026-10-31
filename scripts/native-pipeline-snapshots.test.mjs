import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {pipelineSnapshotPaths,verifyPipelineSnapshots} from './native-pipeline-snapshots.mjs';

const hash = b => createHash('sha256').update(b).digest('hex');
const ok = () => ({status:0, signal:null, stdout:Buffer.from('\n'), stderr:Buffer.alloc(0)});
function fixture() {
  const payloads = new Map(pipelineSnapshotPaths.map(p => [p,Buffer.from('fixture '+p)]));
  const files = [...payloads].reverse().map(([path,b]) => ({path,bytes:b.length,sha256:hash(b)}));
  const manifest = Buffer.from(JSON.stringify({formatVersion:4,files}));
  return {manifest,expectedSha256:hash(manifest),payloads,verifyFile:ok};
}
function change(f, edit) {const d=JSON.parse(f.manifest);edit(d);f.manifest=Buffer.from(JSON.stringify(d));f.expectedSha256=hash(f.manifest);}

test('coordinator covers each fixed path once with one pinned manifest and detached retained bytes', () => {
  const f=fixture(), seen=[];
  f.verifyFile=({path,bytes,manifest,expectedSha256}) => {
    seen.push(path);assert.equal(hash(manifest),expectedSha256);
    assert.ok(bytes.equals(Buffer.from('fixture '+path)));
    if (seen.length===1) for (const b of f.payloads.values()) b.fill(0);
    return ok();
  };
  const result=verifyPipelineSnapshots(f);
  assert.deepEqual(seen,pipelineSnapshotPaths);assert.equal(result.verifiedFiles,32);
  for(const [path,b] of result.payloads) assert.equal(b.toString(),'fixture '+path);
  assert.equal(result.actualImageVerified,false);assert.equal(result.imageExported,false);
});

test('coordinator refuses incomplete, duplicate, unknown and extra payload inventory before invoking native code', () => {
  for(const edit of [
    f=>change(f,d=>d.files.pop()),f=>change(f,d=>d.files[0]=d.files[1]),
    f=>change(f,d=>d.files[0].path='../escape'),f=>f.payloads.delete(pipelineSnapshotPaths[0]),
    f=>f.payloads.set('extra',Buffer.from('x')),
  ]){const f=fixture();edit(f);let calls=0;f.verifyFile=()=>{calls++;return ok();};assert.throws(()=>verifyPipelineSnapshots(f));assert.equal(calls,0);}
});

test('coordinator refuses manifest substitution, duplicate keys, invalid UTF-8 and changed payloads', () => {
  for(const edit of [f=>{f.expectedSha256='0'.repeat(64);},
    f=>{f.manifest=Buffer.from('{"formatVersion":4,"formatVersion":4}');f.expectedSha256=hash(f.manifest);},
    f=>{f.manifest=Buffer.from([255]);f.expectedSha256=hash(f.manifest);},
    f=>f.payloads.get(pipelineSnapshotPaths[0]).fill(0),
  ]){const f=fixture();edit(f);assert.throws(()=>verifyPipelineSnapshots(f));}
});

test('every native failure or malformed acknowledgement aborts without a success result', () => {
  for(const edit of [r=>r.status=1,r=>r.signal='SIGTERM',r=>r.error=new Error('private'),
    r=>r.timedOut=true,r=>r.cancelled=true,r=>r.stdout=Buffer.alloc(0),
    r=>r.stdout=Buffer.from('\n\n'),r=>r.stderr=Buffer.from('private'),
  ]){const f=fixture();let calls=0;f.verifyFile=()=>{calls++;const r=ok();if(calls===17)edit(r);return r;};assert.throws(()=>verifyPipelineSnapshots(f));assert.equal(calls,17);}
});

test('native adapters cannot mutate checked manifest or retained payload through borrowed buffers', () => {
  for(const key of ['manifest','bytes']){const f=fixture();f.verifyFile=v=>{v[key].fill(0);return ok();};assert.throws(()=>verifyPipelineSnapshots(f),/changed offered snapshot/);}
});

test('per-process and aggregate bounds are enforced before copying or invoking native code', () => {
  for(const bytes of [0,-1,1.5,8388608,'100']){const f=fixture();change(f,d=>d.files[0].bytes=bytes);assert.throws(()=>verifyPipelineSnapshots(f));}
  const f=fixture();const b=Buffer.alloc(600000);f.payloads=new Map(pipelineSnapshotPaths.map(p=>[p,b]));
  change(f,d=>{for(const r of d.files){r.bytes=b.length;r.sha256=hash(b);}});
  assert.throws(()=>verifyPipelineSnapshots(f),/retained snapshot byte limit/);
});
