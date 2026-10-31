import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,symlinkSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {createEntrySourceSnapshot} from './native-entry-source-snapshot.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
function fixture(run) {
  const root=mkdtempSync(join(tmpdir(),'oxide-source-snapshot-'));
  try {
    mkdirSync(join(root,'compiler'));
    const baseline=Buffer.from('baseline'),candidate=Buffer.from('candidate');
    const source=join(root,'compiler/ooxc.oox'),path=join(root,'candidate.oox');
    writeFileSync(source,baseline);writeFileSync(path,candidate);
    run({root,baseline,candidate,source,path});
  } finally {rmSync(root,{recursive:true,force:true});}
}
test('ordinary snapshots retain physical bytes and refuse changed inputs',()=>fixture(({root,baseline,source})=>{
  const s=createEntrySourceSnapshot(root);
  assert.deepEqual(s.capture('compiler/ooxc.oox'),baseline);
  assert.equal(s.experiment(),null);assert.deepEqual(s.inputSha256(),s.physicalInputSha256());s.verify();
  writeFileSync(source,'changed');assert.throws(()=>s.verify(),/input changed/);
}));
test('candidate bytes are used in both tool sources and package grants',()=>fixture(({root,baseline,candidate,path})=>{
  const s=createEntrySourceSnapshot(root,path,hash(candidate));
  assert.deepEqual(s.capture('compiler/ooxc.oox'),candidate);
  assert.deepEqual(s.capture('compiler/ooxc.oox'),candidate);
  assert.equal(s.inputSha256()['compiler/ooxc.oox'],hash(candidate));
  assert.equal(s.physicalInputSha256()['compiler/ooxc.oox'],hash(baseline));
  assert.equal(s.experiment().candidateSelfReproductionVerified,false);s.verify();
  writeFileSync(path,'changed');assert.throws(()=>s.verify(),/compiler source changed/);
}));
test('physical compiler remains pinned when a candidate replaces its effective bytes',()=>fixture(({root,candidate,path,source})=>{
  const s=createEntrySourceSnapshot(root,path,hash(candidate));s.capture('compiler/ooxc.oox');
  writeFileSync(source,'changed');assert.throws(()=>s.verify(),/input changed/);
}));
test('wrong digests, missing pins, links and oversized candidates are refused',()=>fixture(({root,path,candidate})=>{
  assert.throws(()=>createEntrySourceSnapshot(root,path,'0'.repeat(64)),/digest mismatch/);
  assert.throws(()=>createEntrySourceSnapshot(root,path),/invalid compiler source digest/);
  assert.throws(()=>createEntrySourceSnapshot(root,undefined,hash(candidate)),/missing compiler source/);
  const link=join(root,'link');symlinkSync(path,link);
  assert.throws(()=>createEntrySourceSnapshot(root,link,hash(candidate)),/invalid evidence file/);
  writeFileSync(path,Buffer.alloc(8388609));
  assert.throws(()=>createEntrySourceSnapshot(root,path,'0'.repeat(64)),/invalid evidence file/);
}));
