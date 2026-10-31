import test from 'node:test';
import assert from 'node:assert/strict';
import {checkedPackagePlan,packageArtifactFromCli,packageArtifactName,hashPackageBytes,packageSourceCountLimit,checkPackagePlanCoverage,verifyNativePackageReceipts} from './native-pipeline-package-artifacts.mjs';
const result=stdout=>({status:0,signal:null,stdout:Buffer.from(stdout),stderr:Buffer.alloc(0)});
test('package plan preserves declared order and includes linked-only snapshot sources',()=>{
 const report={valid:true,graph:{sources:['compiler/ooxc.oox','examples/a.oox'],linkedSources:['examples/a.oox','fixtures/shared.oox']}};
 const plan=checkedPackagePlan(report);assert.deepEqual(plan.sources,report.graph.sources);assert.deepEqual(plan.snapshotSources,['compiler/ooxc.oox','examples/a.oox','fixtures/shared.oox']);
 report.graph.sources[0]='changed';assert.equal(plan.sources[0],'compiler/ooxc.oox');assert.equal(packageArtifactName(plan.sources[0]),'ooxc.oox.ooxbc');
 assert.equal(packageArtifactName('runtime/a.oox'),'runtime__a.oox.ooxbc');
});
test('package plan refuses unsafe, duplicate and colliding artifact paths',()=>{
 for(const sources of [[],[''],['.'],['..'],['a/'],['../outside.oox'],['/absolute.oox'],['a/../b.oox'],['a\\b.oox'],['a\nb.oox'],['a.oox','a.oox'],['a/b.oox','a__b.oox'],Array.from({length:packageSourceCountLimit+1},(_,i)=>i+'.oox')])assert.throws(()=>checkedPackagePlan({valid:true,graph:{sources,linkedSources:[]}}));
 assert.throws(()=>checkedPackagePlan({valid:false}));assert.throws(()=>checkedPackagePlan({valid:true,graph:{sources:['a.oox']}}));
});
test('snapshot schema uses package-analysis count bounds rather than the old flat-grant count',()=>{
 const sources=Array.from({length:packageSourceCountLimit},(_,i)=>i+'.oox');
 assert.equal(checkedPackagePlan({valid:true,graph:{sources,linkedSources:[]}}).snapshotSources.length,packageSourceCountLimit);
 assert.throws(()=>checkedPackagePlan({valid:true,graph:{sources,linkedSources:['extra.oox']}}));
});
test('complete coverage must match the independent compiler plan, including declaration order',()=>{
 const plan={sources:['a.oox','b.oox']};assert.equal(checkPackagePlanCoverage(plan,Buffer.from('a.oox\nb.oox\n')),hashPackageBytes(Buffer.from('a.oox\nb.oox\n')));
 for(const text of ['a.oox\n','b.oox\na.oox\n','a.oox\nc.oox\n','a.oox\nb.oox','a.oox\nb.oox\n\n'])assert.throws(()=>checkPackagePlanCoverage(plan,Buffer.from(text)));
});
test('artifact framing removes one LF and preserves artifact trailing newlines exactly',()=>{
 for(const ir of ['oox-bytecode 1\nend','oox-bytecode 1\nend\n']){
  const artifact=packageArtifactFromCli(result(ir+'\n'));assert.equal(artifact.toString(),ir);assert.equal(hashPackageBytes(artifact),hashPackageBytes(Buffer.from(ir)));
 }
 for(const stdout of ['','compiler-error\nrefused\n','oox-bytecode 1\nend','oox-bytecode 1\nend\r\n'])assert.throws(()=>packageArtifactFromCli(result(stdout)));
});
test('unsuccessful, signalled or noisy compiler processes cannot produce package artifacts',()=>{
 for(const patch of [{status:1},{signal:'SIGKILL',status:null},{error:Error('timeout')},{stderr:Buffer.from('warning')}])assert.throws(()=>packageArtifactFromCli({...result('oox-bytecode 1\nend\n'),...patch}));
});
test('native coordination requires every ordered artifact receipt and an honest completion record',()=>{
 const plan={sources:['a.oox','b.oox']},references=new Map(plan.sources.map(entry=>[entry,{bytes:10,sha256:hashPackageBytes(Buffer.from(entry))}])),pin='a'.repeat(64);
 const records=plan.sources.map(entry=>({kind:'native-package-artifact',formatVersion:1,entry,...references.get(entry)}));
 const done={kind:'native-package-compile-complete',formatVersion:1,manifestSha256:pin,compiledEntries:2,nativeCoordinationExecuted:true,packageArtifactsPublished:false,linkedTypecheckExecuted:false,defaultRustHostRemoved:false,productionAccepted:false};
 const encode=items=>result(items.map(r=>JSON.stringify(r)).join('\n')+'\n');
 assert.equal(verifyNativePackageReceipts(encode([...records,done]),plan,references,pin).compiledEntries,2);
 assert.throws(()=>verifyNativePackageReceipts(encode([...records,{...done,packageArtifactsPublished:true}]),plan,references,pin));
 assert.equal(verifyNativePackageReceipts(encode([...records,{...done,packageArtifactsPublished:true}]),plan,references,pin,true).compiledEntries,2);
 assert.throws(()=>verifyNativePackageReceipts(encode([...records,done]),plan,references,pin,true));
 const published={...done,packageArtifactsPublished:true};
 const commit={kind:'native-package-directory-commit',formatVersion:1,manifestSha256:pin,compiledEntries:2,directoryIdentity:'1:2'};
 assert.equal(verifyNativePackageReceipts(encode([...records,commit,published]),plan,references,pin,true,true).directoryIdentity,'1:2');
 assert.throws(()=>verifyNativePackageReceipts(encode([...records,commit,published]),plan,references,pin,true));
 assert.throws(()=>verifyNativePackageReceipts(encode([...records,published]),plan,references,pin,true,true));
 for(const bad of [{...commit,directoryIdentity:'01:2'},{...commit,compiledEntries:1},{...commit,manifestSha256:'0'.repeat(64)},{...commit,extra:true}])assert.throws(()=>verifyNativePackageReceipts(encode([...records,bad,published]),plan,references,pin,true,true));
 for(const items of [[done],[...records],[records[1],records[0],done],[...records,{...done,compiledEntries:1}],[...records,{...done,productionAccepted:true}],[{...records[0],sha256:'0'.repeat(64)},records[1],done]])assert.throws(()=>verifyNativePackageReceipts(encode(items),plan,references,pin));
 const duplicate=encode([...records,done]);duplicate.stdout=Buffer.from(duplicate.stdout.toString().replace('"compiledEntries":2','"compiledEntries":2,"compiledEntries":2'));assert.throws(()=>verifyNativePackageReceipts(duplicate,plan,references,pin));
 assert.throws(()=>verifyNativePackageReceipts({...encode([...records,done]),status:1},plan,references,pin));
});
