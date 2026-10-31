import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {createHash} from 'node:crypto';
import {retainPipelineBuild,verifyPipelineBuild} from './native-pipeline-build-artifacts.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
function fixture(){
 const root=fs.mkdtempSync(join(tmpdir(),'oxide-local-build-test-'));fs.mkdirSync(join(root,'build'));
 const inputs=new Map([['fixture.oox',Buffer.from('fn main() {}\n')]]),units={};
 for(const name of ['capture','body','pipeline','backend'])units[name]={entry:name+'.oox',ir:Buffer.from('oox-bytecode 1\nmodule '+name+'\n'),c:Buffer.from('#define _POSIX_C_SOURCE 200809L\n'+name+'\n'),binary:Buffer.from('fixture executable '+name)};
 const report={kind:'native-compiler-pipeline-smoke',formatVersion:1,results:[false,true].map(sanitized=>({sanitized,checks:42,stageUnitsReproduced:4,completeBytecodeAndCParity:true,fullPipelineSelfReproduction:true,secondGenerationExecuted:true,unchangedResourceProfile:true,substitutionAndFramingRefusals:11,buildAndPublicationChecks:9})),inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),units:Object.fromEntries(Object.entries(units).map(([n,u])=>[n,{entry:u.entry,cSha256:hash(u.c),bytecodeSha256:hash(u.ir)}])),languageOwnedSequencing:true,receiptDigestBound:true,sourceDirectoryDescriptorForwarded:true,fullStagedCompilerSelfReproductionAccepted:true,generatedFixtureDriver:false,publicPipelineIntegrated:false,defaultCommandMigrated:false,imageFormatMigrated:false,productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false};
 return {root,inputs,units,report};
}
function withFixture(action){const f=fixture();try{action(f);}finally{fs.rmSync(f.root,{recursive:true,force:true});}}
function modifyReceipt(directory,change){const path=join(directory,'build-receipt.json'),value=JSON.parse(fs.readFileSync(path));change(value);const bytes=Buffer.from(JSON.stringify(value));fs.writeFileSync(path,bytes);return hash(bytes);}

function receiptProof(f){for(const r of f.report.results)Object.assign(r,{checks:56,receiptModeChecks:3,receiptStageRefusals:11,receiptModePublishesArtifacts:false});}

test('retention accepts the complete nonpublishing receipt-mode proof in both profiles',()=>withFixture(f=>{
 receiptProof(f);const r=retainPipelineBuild(f.root,f);verifyPipelineBuild(r.directory,r.receiptSha256);
}));

test('retention refuses partial, mixed or publication-claiming receipt-mode proofs',()=>{
 for(const mutation of [
  f=>{f.report.results[0].checks=42;},f=>{f.report.results[1].receiptModeChecks=2;},
  f=>{f.report.results[1].receiptStageRefusals=10;},f=>{f.report.results[0].receiptModePublishesArtifacts=true;},
  f=>{delete f.report.results[1].receiptModePublishesArtifacts;},
  f=>{delete f.report.results[0].receiptModeChecks;},f=>{f.report.results[0].unexpected=true;},
 ])withFixture(f=>{receiptProof(f);mutation(f);assert.throws(()=>retainPipelineBuild(f.root,f));assert.deepEqual(fs.readdirSync(join(f.root,'build')),[]);});
});

test('local retention preserves exact payloads and source-bound proof without image or installation layout',()=>withFixture(f=>{
 const result=retainPipelineBuild(f.root,f),checked=verifyPipelineBuild(result.directory,result.receiptSha256);
 assert.equal(result.stageExecutables,4);assert.equal(result.files,13);assert.equal(result.imageExported,false);assert.equal(result.installed,false);assert.equal(result.deployed,false);
 for(const[name,u]of Object.entries(f.units)){assert.ok(checked.payloads.get(name).equals(u.binary));assert.ok(checked.payloads.get(name+'.c').equals(u.c));assert.ok(checked.payloads.get(name+'.ooxbc').equals(u.ir));}
 assert.ok(checked.payloads.get('input-000').equals(f.inputs.get('fixture.oox')));assert.equal(fs.statSync(result.directory).mode&0o777,0o700);assert.ok(!fs.existsSync(join(result.directory,'manifest.json')));
 const another=retainPipelineBuild(f.root,f);assert.notEqual(another.directory,result.directory);verifyPipelineBuild(result.directory,result.receiptSha256);
}));

test('retention refuses incomplete proof, changed inputs and empty executables before writing',()=>{
 for(const mutation of [f=>{f.report.results[1].secondGenerationExecuted=false;},f=>{f.report.imageExported=true;},f=>{f.report.results.pop();},f=>{f.inputs.set('fixture.oox',Buffer.from('changed'));},f=>{f.units.body.binary=Buffer.alloc(0);},f=>{f.units.body.c=Buffer.from('changed');}])withFixture(f=>{mutation(f);assert.throws(()=>retainPipelineBuild(f.root,f));assert.deepEqual(fs.readdirSync(join(f.root,'build')),[]);});
});

test('retention rejects a symlink output parent without writing through it',()=>withFixture(f=>{
 const target=join(f.root,'outside');fs.mkdirSync(target);fs.rmdirSync(join(f.root,'build'));fs.symlinkSync(target,join(f.root,'build'));assert.throws(()=>retainPipelineBuild(f.root,f),/invalid local build parent/);assert.deepEqual(fs.readdirSync(target),[]);
}));

test('retained receipt requires a pinned lowercase digest and exact bytes',()=>withFixture(f=>{
 const r=retainPipelineBuild(f.root,f);for(const digest of ['bad','A'.repeat(64),'0'.repeat(64)])assert.throws(()=>verifyPipelineBuild(r.directory,digest));
 const path=join(r.directory,'build-receipt.json');fs.appendFileSync(path,'\n');assert.throws(()=>verifyPipelineBuild(r.directory,r.receiptSha256),/receipt digest mismatch/);
}));

test('retained payload verification rejects substitution, unsafe file kinds and permission changes',()=>{
 for(const mutation of [
  (d,p)=>fs.writeFileSync(p,Buffer.from('substituted executable')),
  (d,p)=>fs.chmodSync(p,0o600),
  (d,p)=>{fs.unlinkSync(p);fs.symlinkSync(join(d,'body'),p);},
  (d,p)=>fs.linkSync(p,join(d,'hardlink')),
  (d,p)=>fs.chmodSync(p,0o4700),
  d=>fs.writeFileSync(join(d,'unexpected'),''),
 ])withFixture(f=>{const r=retainPipelineBuild(f.root,f);mutation(r.directory,join(r.directory,'pipeline'));assert.throws(()=>verifyPipelineBuild(r.directory,r.receiptSha256));});
});

test('recomputed receipt hashes cannot bypass fixed inventory or proof-to-artifact binding',()=>{
 for(const mutation of [
  r=>{r.files[0].path='../outside';},r=>{r.files[1]=r.files[0];},r=>{r.files.pop();},r=>{r.sources[0].artifact='pipeline';},r=>{r.sources[0].path='unknown';},r=>{r.proof.productionAccepted=true;},r=>{r.proof.units.capture.cSha256='0'.repeat(64);},r=>{r.proof.inputSha256['fixture.oox']='0'.repeat(64);},
 ])withFixture(f=>{const r=retainPipelineBuild(f.root,f),digest=modifyReceipt(r.directory,mutation);assert.throws(()=>verifyPipelineBuild(r.directory,digest));});
});

test('duplicate receipt keys and a replaced directory are refused',()=>withFixture(f=>{
 const r=retainPipelineBuild(f.root,f),path=join(r.directory,'build-receipt.json');const bytes=Buffer.from(fs.readFileSync(path,'utf8').replace('"formatVersion": 1','"formatVersion": 1,"formatVersion":1'));fs.writeFileSync(path,bytes);assert.throws(()=>verifyPipelineBuild(r.directory,hash(bytes)),/duplicate/);
 fs.renameSync(r.directory,r.directory+'-moved');fs.symlinkSync(r.directory+'-moved',r.directory);assert.throws(()=>verifyPipelineBuild(r.directory,r.receiptSha256),/invalid local build directory/);
}));

test('retention sets exact private modes even under a restrictive umask',()=>withFixture(f=>{
 const old=process.umask(0o777);let r;try{r=retainPipelineBuild(f.root,f);}finally{process.umask(old);}verifyPipelineBuild(r.directory,r.receiptSha256);assert.equal(fs.statSync(join(r.directory,'capture')).mode&0o777,0o700);
}));
