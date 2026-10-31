import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {createHash} from 'node:crypto';
import {retainPipelineBuild} from './native-pipeline-build-artifacts.mjs';
import {loadPipelineImagePayloads,pipelineCompilerInventorySha256} from './native-pipeline-image-payloads.mjs';
import {pipelineSnapshotPaths} from './native-pipeline-snapshots.mjs';

const hash=b=>createHash('sha256').update(b).digest('hex');
function fixture(action) {
  const root=fs.mkdtempSync(join(tmpdir(),'oxide-image-payloads-'));fs.mkdirSync(join(root,'build'));
  const inputs=new Map(pipelineSnapshotPaths.filter(p=>p.startsWith('src/')).map(p=>[p.slice(4),Buffer.from('fn main() {}\n')]));
  const entries={capture:'oox-compiler-capture.oox',body:'oox-compiler-body.oox',pipeline:'oox-compiler-pipeline.oox',backend:'runtime/native-staged-backend.oox'};
  const units=Object.fromEntries(Object.entries(entries).map(([n,entry])=>[n,{entry,binary:Buffer.from(n),c:Buffer.from('#define _POSIX_C_SOURCE 200809L\n'+n),ir:Buffer.from('oox-bytecode 1\n'+n)}]));
  const report={kind:'native-compiler-pipeline-smoke',formatVersion:1,results:[false,true].map(sanitized=>({sanitized,checks:42,stageUnitsReproduced:4,completeBytecodeAndCParity:true,fullPipelineSelfReproduction:true,secondGenerationExecuted:true,unchangedResourceProfile:true,substitutionAndFramingRefusals:11,buildAndPublicationChecks:9})),inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,hash(b)])),units:Object.fromEntries(Object.entries(units).map(([n,u])=>[n,{entry:u.entry,cSha256:hash(u.c),bytecodeSha256:hash(u.ir)}])),languageOwnedSequencing:true,receiptDigestBound:true,sourceDirectoryDescriptorForwarded:true,fullStagedCompilerSelfReproductionAccepted:true,generatedFixtureDriver:false,publicPipelineIntegrated:false,defaultCommandMigrated:false,imageFormatMigrated:false,productionAccepted:false,installed:false,deployed:false,imageExported:false,liveProviderCalls:false};
  try {action({root,inputs,units,report,save:()=>retainPipelineBuild(root,{inputs,units,report})});}
  finally {fs.rmSync(root,{recursive:true,force:true});}
}
test('maps all thirty pinned compiler payloads without substituting a launcher or evidence',()=>fixture(f=>{
  const r=f.save(),mapped=loadPipelineImagePayloads(r.directory,r.receiptSha256);
  assert.equal(mapped.payloads.size,30);assert.equal(mapped.localStagePermissionsVerified,true);
  assert.equal(mapped.payloads.get('bin/oox-native').toString(),'pipeline');
  assert.equal(mapped.launcherIncluded,false);assert.equal(mapped.bootstrapEvidenceIncluded,false);assert.equal(mapped.actualImageVerified,false);
}));
test('refuses altered stage identities, incomplete source closure and malformed C/IR even with a newly pinned receipt',()=>{
  for(const change of [
    f=>{f.units.body.entry='wrong.oox';f.report.units.body.entry='wrong.oox';},
    f=>{f.inputs.delete('runtime/source-path.oox');delete f.report.inputSha256['runtime/source-path.oox'];},
    f=>{f.inputs.set('extra.oox',Buffer.from('x'));f.report.inputSha256['extra.oox']=hash(Buffer.from('x'));},
    f=>{f.units.body.c=Buffer.from('wrong C');f.report.units.body.cSha256=hash(f.units.body.c);},
    f=>{f.units.body.ir=Buffer.from('wrong IR');f.report.units.body.bytecodeSha256=hash(f.units.body.ir);},
  ])fixture(f=>{change(f);const r=f.save();assert.throws(()=>loadPipelineImagePayloads(r.directory,r.receiptSha256));});
});
test('requires the pinned receipt and unchanged executable permissions',()=>fixture(f=>{
  const r=f.save();assert.throws(()=>loadPipelineImagePayloads(r.directory,'0'.repeat(64)));
  fs.chmodSync(join(r.directory,'backend'),0o600);assert.throws(()=>loadPipelineImagePayloads(r.directory,r.receiptSha256));
}));
test('checks current source bytes only when explicitly requested and refuses later source drift',()=>fixture(f=>{
  const r=f.save();for(const[p,b]of f.inputs){fs.mkdirSync(join(f.root,p,'..'),{recursive:true});fs.writeFileSync(join(f.root,p),b);}
  assert.equal(loadPipelineImagePayloads(r.directory,r.receiptSha256,{sourceRoot:f.root}).currentCompilerSourcesVerified,true);
  fs.appendFileSync(join(f.root,'runtime/source-path.oox'),'changed');
  assert.throws(()=>loadPipelineImagePayloads(r.directory,r.receiptSha256,{sourceRoot:f.root}),/differs from current source/);
}));

test('derived evidence binds the pinned receipt and complete ordered compiler inventory without acceptance claims',()=>fixture(f=>{
  const r=f.save(),mapped=loadPipelineImagePayloads(r.directory,r.receiptSha256),e=JSON.parse(mapped.bootstrapEvidence);
  assert.equal(e.buildReceiptSha256,r.receiptSha256);assert.equal(e.compilerInventorySha256,pipelineCompilerInventorySha256(mapped.payloads));
  assert.equal(e.compilerInventorySha256,pipelineCompilerInventorySha256(new Map([...mapped.payloads].reverse())));
  assert.equal(e.stages,4);assert.equal(e.checks,84);assert.equal(e.secondGenerationExecuted,true);assert.equal(e.exactReproduction,true);
  for(const k of ['physicalResourceAcceptance','producerAuthenticated','installed','deployed','imageExported','productionAccepted'])assert.equal(e[k],false);
  mapped.payloads.get('bin/oox-native').fill(0);
  assert.notEqual(pipelineCompilerInventorySha256(mapped.payloads),e.compilerInventorySha256);
  mapped.payloads.delete('bin/oox-native');assert.throws(()=>pipelineCompilerInventorySha256(mapped.payloads));
}));
