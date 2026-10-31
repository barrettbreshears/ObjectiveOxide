import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {isAbsolute,posix} from 'node:path';
import {parseUniqueJson} from './unique-json.mjs';

export const packageSourceByteLimit=33554432;
export const packageSourceCountLimit=1024;
export const hashPackageBytes=bytes=>createHash('sha256').update(bytes).digest('hex');

export function checkedPackagePlan(report){
 assert.ok(report&&report.valid===true,'native package declaration refused');
 const {sources,linkedSources}=report.graph??{};
 assert.ok(Array.isArray(sources)&&sources.length>0&&sources.length<=packageSourceCountLimit,'invalid package source inventory');
 assert.ok(Array.isArray(linkedSources),'invalid package linked-source inventory');
 const all=[...new Set([...sources,...linkedSources])];assert.ok(all.length<=packageSourceCountLimit,'package snapshot source count exceeded');
 for(const p of all)assert.ok(typeof p==='string'&&p.length>0&&p.length<=16384&&!isAbsolute(p)&&p!=='.'&&p!=='..'&&!p.endsWith('/')&&p===posix.normalize(p)&&!p.startsWith('../')&&!/[\\\x00-\x1f\x7f]/.test(p),'unsafe package source path');
 assert.equal(new Set(sources).size,sources.length,'duplicate package artifact entry');
 const names=sources.map(packageArtifactName);assert.equal(new Set(names).size,names.length,'package artifact path collision');
 return {sources:[...sources],snapshotSources:all};
}

export function packageArtifactName(path){return (path==='compiler/ooxc.oox'?'ooxc.oox':path.replaceAll('/','__'))+'.ooxbc';}

export function checkPackagePlanCoverage(plan,output){
 assert.ok(Buffer.isBuffer(output)&&output.length>1&&output[output.length-1]===10,'invalid compiler package-plan framing');
 const paths=new TextDecoder('utf-8',{fatal:true}).decode(output.subarray(0,-1)).split('\n');
 assert.deepEqual(plan.sources,paths,'native package plans disagree');
 return hashPackageBytes(output);
}

// The CLI uses println; remove exactly that one framing byte, never trim IR.
export function packageArtifactFromCli(result){
 assert.ifError(result.error);assert.equal(result.signal,null,'native package compiler signalled');
 assert.equal(result.status,0,'native package compiler refused');
 assert.ok(Buffer.isBuffer(result.stderr)&&result.stderr.length===0,'native package compiler diagnostics');
 const bytes=result.stdout;assert.ok(Buffer.isBuffer(bytes)&&bytes.length>1&&bytes.length<=8388609,'invalid native bytecode output size');
 assert.ok(bytes.subarray(0,15).equals(Buffer.from('oox-bytecode 1\n')),'invalid native bytecode envelope');
 assert.equal(bytes[bytes.length-1],10,'missing native bytecode framing');
 assert.equal(bytes.includes(13),false,'invalid native bytecode CR framing');
 return Buffer.from(bytes.subarray(0,-1));
}

export function verifyNativePackageReceipts(result,plan,references,manifestSha256,published=false,committed=false){
 assert.equal(typeof published,'boolean');
 assert.equal(typeof committed,'boolean');assert.ok(!committed||published);
 assert.ifError(result.error);assert.equal(result.signal,null);assert.equal(result.status,0,'native package coordinator refused');
 assert.ok(Buffer.isBuffer(result.stderr)&&result.stderr.length===0,'native package coordinator diagnostics');
 const output=result.stdout;assert.ok(Buffer.isBuffer(output)&&output.length>0&&output.length<=2097152&&output.at(-1)===10,'invalid native package receipt framing');
 const lines=new TextDecoder('utf-8',{fatal:true}).decode(output.subarray(0,-1)).split('\n');
 assert.equal(lines.length,plan.sources.length+1+(committed?1:0),'incomplete native package receipts');
 const records=lines.map(parseUniqueJson),complete=records.pop();
 const exact=(r,keys)=>assert.deepEqual(Object.keys(r).sort(),[...keys].sort(),'invalid native package receipt fields');
 const commit=committed?records.pop():null;
 if(committed){
  exact(commit,['kind','formatVersion','manifestSha256','compiledEntries','directoryIdentity']);
  assert.equal(commit.kind,'native-package-directory-commit');assert.equal(commit.formatVersion,1);
  assert.equal(commit.manifestSha256,manifestSha256);assert.equal(commit.compiledEntries,plan.sources.length);
  assert.match(commit.directoryIdentity,/^(0|[1-9][0-9]{0,19}):(0|[1-9][0-9]{0,19})$/);
 }
 let artifactBytes=0;
 for(let i=0;i<records.length;i++){
  const r=records[i],entry=plan.sources[i],expected=references.get(entry);assert.ok(expected);
  exact(r,['kind','formatVersion','entry','bytes','sha256']);assert.equal(r.kind,'native-package-artifact');assert.equal(r.formatVersion,1);assert.equal(r.entry,entry);
  assert.equal(r.bytes,expected.bytes,'coordinated artifact size mismatch');assert.equal(r.sha256,expected.sha256,'coordinated artifact digest mismatch');artifactBytes+=r.bytes;
 }
 exact(complete,['kind','formatVersion','manifestSha256','compiledEntries','nativeCoordinationExecuted','packageArtifactsPublished','linkedTypecheckExecuted','defaultRustHostRemoved','productionAccepted']);
 assert.equal(complete.kind,'native-package-compile-complete');assert.equal(complete.formatVersion,1);assert.equal(complete.manifestSha256,manifestSha256);assert.equal(complete.compiledEntries,plan.sources.length);assert.equal(complete.nativeCoordinationExecuted,true);
 assert.equal(complete.packageArtifactsPublished,published,'unexpected native package publication claim');
 for(const key of ['linkedTypecheckExecuted','defaultRustHostRemoved','productionAccepted'])assert.equal(complete[key],false,'unsupported native package completion claim');
 return {nativeCoordinationExecuted:true,compiledEntries:records.length,artifactBytes,...(committed?{directoryIdentity:commit.directoryIdentity}:{})};
}
