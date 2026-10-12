import assert from 'node:assert/strict';
import { test } from 'node:test';
import { classifyEntryAttempt } from './native-package-entry-attempt.mjs';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
function report() {
  const inventory = {kind:'native-package-entry-check-inventory',formatVersion:1,entry:'a.oox'};
  return {kind:'native-package-entry-check',formatVersion:1,valid:true,error:'',inventory,
    inventorySha256:entryInventoryDigest(inventory),entryCompilerChecksExecuted:true,entryGraphAdmissionVerified:false,
    entryTypecheckExecuted:false,packageTypecheckExecuted:false,defaultRustHostRemoved:false};
}
const result = value => ({status:0,signal:null,stdout:Buffer.from(JSON.stringify(value)+'\n'),stderr:Buffer.alloc(0)});
test('classifies accepted output but leaves snapshot binding to the verifier', () => {
  const accepted = report(), attempt = classifyEntryAttempt('a.oox',result(accepted));
  assert.equal(attempt.status,'accepted'); assert.deepEqual(attempt.report,accepted);
});
test('classifies semantic rejection without accepted inventory', () => {
  const attempt = classifyEntryAttempt('a.oox',result({kind:'native-package-entry-check',formatVersion:1,valid:false,error:'unknown linked function missing'}));
  assert.equal(attempt.status,'compiler-rejected'); assert.equal(attempt.report,undefined);
});
for (const [name,change] of [
  ['wrong root',r => {r.inventory.entry='b.oox';}],
  ['wrong inventory kind',r => {r.inventory.kind='other';}],
  ['wrong version',r => {r.formatVersion=2;}],
  ['invalid digest',r => {r.inventorySha256='0'.repeat(64);}],
  ['overclaimed graph validation',r => {r.entryGraphAdmissionVerified=true;}],
  ['overclaimed typecheck',r => {r.entryTypecheckExecuted=true;}],
  ['Rust-removal claim',r => {r.defaultRustHostRemoved=true;}],
  ['missing inventory',r => {delete r.inventory;}],
  ['nonboolean validity',r => {r.valid='true';}],
]) test(`rejects ${name}`, () => {const r=report(); change(r); assert.equal(classifyEntryAttempt('a.oox',result(r)).status,'invalid-output');});
for (const [name,raw,status] of [
  ['nonzero exit',{status:1,stderr:Buffer.from('native-error: instruction budget exceeded')},'process-failed'],
  ['signal',{signal:'SIGABRT'},'process-failed'],
  ['timeout',{error:{code:'ETIMEDOUT',message:'deadline exceeded'}},'timeout'],
  ['spawn error',{error:{code:'ENOENT',message:'missing executable'}},'process-failed'],
  ['stderr warning',{stderr:Buffer.from('warning')},'invalid-output'],
  ['empty output',{stdout:Buffer.alloc(0)},'invalid-output'],
  ['malformed JSON',{stdout:Buffer.from('{')},'invalid-output'],
  ['multiple reports',{stdout:Buffer.from('{}\n{}\n')},'invalid-output'],
  ['invalid UTF-8',{stdout:Buffer.from([0xff])},'invalid-output'],
]) test(`classifies ${name} without treating it as success`, () => {
  assert.equal(classifyEntryAttempt('a.oox',{...result(report()),...raw}).status,status);
});
test('malformed semantic rejection is not a compiler diagnostic', () => {
  assert.equal(classifyEntryAttempt('a.oox',result({kind:'native-package-entry-check',formatVersion:1,valid:false,error:'',inventory:{}})).status,'invalid-output');
});
test('bounds native failure diagnostics', () => {
  assert.equal(classifyEntryAttempt('a.oox',{status:1,stderr:Buffer.from('x'.repeat(9999))}).diagnostic.length,2048);
});
