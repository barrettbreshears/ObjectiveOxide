import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
import {readCheckedFile} from './checked-file-read.mjs';

const limit=8388608;
const hash=b=>createHash('sha256').update(b).digest('hex');

// Physical inputs bind the producer/working tree. Effective inputs bind exactly
// what is compiled and admitted, including the candidate's own compiler source.
export function createEntrySourceSnapshot(root,compilerSource,compilerSha256,entrySource,entrySha256) {
  const physical=new Map();
  let candidate=null;
  let entryCandidate=null;
  if(entrySource!==undefined||entrySha256!==undefined) {
    assert.ok(typeof entrySource==='string'&&entrySource.length>0,'missing entry source');
    assert.match(entrySha256??'',/^[0-9a-f]{64}$/,'invalid entry source digest');
    const path=resolve(entrySource),bytes=readCheckedFile(path,limit);
    assert.equal(hash(bytes),entrySha256,'entry source digest mismatch');
    entryCandidate={path,bytes,sha256:entrySha256};
  }
  if(compilerSource!==undefined||compilerSha256!==undefined) {
    assert.ok(typeof compilerSource==='string'&&compilerSource.length>0,'missing compiler source');
    assert.match(compilerSha256??'',/^[0-9a-f]{64}$/,'invalid compiler source digest');
    const path=resolve(compilerSource),bytes=readCheckedFile(path,limit);
    assert.equal(hash(bytes),compilerSha256,'compiler source digest mismatch');
    candidate={path,bytes,sha256:compilerSha256};
  }
  const capture=p=>{
    if(!physical.has(p))physical.set(p,readCheckedFile(join(root,p),limit));
    return candidate&&p==='compiler/ooxc.oox'?candidate.bytes:entryCandidate&&p==='oox-package-entry-check.oox'?entryCandidate.bytes:physical.get(p);
  };
  const verify=()=>{
    for(const[p,b]of physical)assert.ok(readCheckedFile(join(root,p),Math.max(1,b.length)).equals(b),'input changed: '+p);
    if(candidate) {
      const current=readCheckedFile(candidate.path,limit);
      assert.equal(hash(current),candidate.sha256,'compiler source changed');
      assert.ok(current.equals(candidate.bytes),'compiler source snapshot changed');
    }
    if(entryCandidate) {
      const current=readCheckedFile(entryCandidate.path,limit);
      assert.ok(current.equals(entryCandidate.bytes),'entry source changed');
    }
  };
  return {
    capture,verify,
    inputSha256:()=>Object.fromEntries([...physical].map(([p,b])=>[p,hash(candidate&&p==='compiler/ooxc.oox'?candidate.bytes:entryCandidate&&p==='oox-package-entry-check.oox'?entryCandidate.bytes:b)])),
    physicalInputSha256:()=>Object.fromEntries([...physical].map(([p,b])=>[p,hash(b)])),
    experiment:()=>candidate||entryCandidate?{...(candidate?{compilerSourcePath:candidate.path,compilerSourceSha256:candidate.sha256}:{}),...(entryCandidate?{entrySourcePath:entryCandidate.path,entrySourceSha256:entryCandidate.sha256}:{}),candidateSelfReproductionVerified:false}:null,
  };
}
